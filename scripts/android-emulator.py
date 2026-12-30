#!/usr/bin/env python3
"""Run the debug IME suite on a new, disk-backed Linux emulator. Never target a phone."""
import argparse
from contextlib import contextmanager, nullcontext
import os
from pathlib import Path
import re
import signal
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
import threading
import time
from zipfile import ZipFile, BadZipFile


ROOT = Path(__file__).resolve().parents[1]
APK = ROOT / "android/app/build/outputs/apk"
APP = APK / "debug/app-debug.apk"
TEST = APK / "androidTest/debug/app-debug-androidTest.apk"
PACKAGE = "dev.suzaku.android.ime"
IME = f"{PACKAGE}/.SuzakuInputMethodService"
RUNNER = f"{PACKAGE}.test/androidx.test.runner.AndroidJUnitRunner"
TEST_SOURCES = ROOT / "android/app/src/androidTest/java" / PACKAGE.replace(".", "/")
THEME_CASE = "SuzakuImeTest#systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor"
# API, image tag, width, height, density, console port. No serial override.
PROFILES = {
    29: ("google_apis", 320, 640, 160, 5586),
    35: ("google_apis_playstore", 1080, 2400, 420, 5584),
}


SHORT_HEIGHT = {29: 520, 35: 1260}


def prepare(root, api, *, short_window=False):
    tag, width, height, density, _ = PROFILES[api]
    if short_window:
        # Keep the standard image, width and dpi. Exercise the short
        # layout without enough width for a separate assistant pane.
        height = SHORT_HEIGHT[api]
    name = root.name
    data = root / "avd" / (name + ".avd")
    data.mkdir(parents=True)
    (data.parent / (name + ".ini")).write_text(
        f"avd.ini.encoding=UTF-8\npath={data}\ntarget=android-{api}\n", encoding="utf-8")
    config = {
        "AvdId": name, "avd.ini.displayname": name, "abi.type": "x86_64",
        "image.sysdir.1": f"system-images/android-{api}/{tag}/x86_64/",
        "tag.id": tag, "PlayStore.enabled": "yes" if api == 35 else "no",
        "hw.cpu.arch": "x86_64", "hw.lcd.width": width, "hw.lcd.height": height,
        "hw.lcd.density": density, "hw.keyboard": "yes" if api == 35 else "no",
        "hw.mainKeys": "no" if api == 35 else "yes", "hw.sdCard": "no",
        "disk.dataPartition.size": 6442450944, "userdata.useQcow2": "yes",
    }
    (data / "config.ini").write_text(
        "".join(f"{k}={v}\n" for k, v in config.items()), encoding="utf-8")
    return data


def verify_guest(name, api, avd, qemu, hardware, sdk):
    if (avd.splitlines()[:1] != [name] or qemu != "1" or hardware not in {"ranchu", "goldfish"}
            or sdk != str(api)):
        raise RuntimeError("Unexpected emulator identity, refusing to change the guest")


def scenario_files(directory):
    """The name of each Ime…Cases.kt file is also its local test group."""
    return {p.stem.removeprefix("Ime").removesuffix("Cases").lower(): p
            for p in sorted(directory.glob("Ime*Cases.kt"))}


def select_cases(terms, directory=TEST_SOURCES, groups=()):
    """Use the checked-in JUnit entry points. Never pass a user filter to the guest shell."""
    catalog = set()
    for path in sorted(directory.glob("*Test.kt")):
        source = path.read_text(encoding="utf-8")
        methods = re.findall(r"^\s*@Test\s+fun ([A-Za-z]\w*)\s*\(\s*\)", source, re.M)
        if (not re.fullmatch(r"[A-Za-z]\w*Test", path.stem) or
                not re.search(rf"^class {path.stem}\b", source, re.M) or
                len(set(methods)) != source.count("@Test")):
            raise RuntimeError(f"Cannot identify all JUnit cases in {path.name}")
        if path.stem == "SuzakuImeTest":
            calls = re.findall(r"^\s*@Test\s+fun (\w+)\(\)\s*=\s*ime\.(\w+)\(\)", source, re.M)
            if calls != [(method, method) for method in methods]:
                raise RuntimeError("Each SuzakuImeTest entry must call its own scenario")
        catalog.update(f"{path.stem}#{method}" for method in methods)
    if not catalog:
        raise RuntimeError("No Android test sources found")
    selected = set()
    scenarios = set()
    files = scenario_files(directory)
    unknown = set(groups) - files.keys()
    if unknown:
        raise RuntimeError(f"Unknown scenario groups: {sorted(unknown)}")
    for group, path in files.items():
        methods = re.findall(r"^internal fun ImeTestSession\.(\w+)\(\)", path.read_text(encoding="utf-8"), re.M)
        members = {f"SuzakuImeTest#{name}" for name in methods}
        if not members or len(members) != len(methods) or members & scenarios:
            raise RuntimeError(f"Missing or duplicated IME scenarios in {path.name}")
        scenarios.update(members)
        if group in groups:
            selected.update(members)
    expected = {name for name in catalog if name.startswith("SuzakuImeTest#")}
    if scenarios != expected:
        raise RuntimeError(f"IME scenarios and JUnit entries disagree: {sorted(scenarios ^ expected)}")
    for term in terms:
        matches = {case for case in catalog if term and term.casefold() in case.casefold()}
        if not matches:
            raise RuntimeError(f"No Android tests match {term!r}. Use --list to see the available cases.")
        selected.update(matches)
    return sorted(selected or catalog)


def first_failure_location(raw):
    # The instrumentation event may carry only an @After failure. JUnit
    # lists the original failure first. Add its location, never the message.
    package = re.escape(PACKAGE)
    header = re.search(rf"^1\) (\w+)\({package}\.(\w+)\)$", raw, re.M)
    if not header:
        return ""
    first = raw[header.end():].split("\n2) ", 1)[0]
    frame = re.search(rf"^\s*at {package}\.[\w.$]+\((\w+\.(?:kt|java):\d+)\)$", first, re.M)
    return f"First JUnit failure: {header[2]}#{header[1]}" + (f" ({frame[1]})" if frame else "") + "\n"


def status_events(raw):
    events = re.split(r"^INSTRUMENTATION_STATUS_CODE: (-?\d+)\s*$", raw, flags=re.M)
    for block, code in zip(events[::2], events[1::2]):
        entries = re.findall(r"^INSTRUMENTATION_STATUS: (class|test|current|numtests)=(.*)$", block, re.M)
        yield block, code, entries


def run_pass(checked, args, expected):
    try:
        return checked(*args, RUNNER, timeout=1200)
    except (subprocess.TimeoutExpired, subprocess.CalledProcessError) as exc:
        if exc.cmd[-1] != RUNNER:
            raise  # A separate device identity check failed.
        # A stalled guest may never produce a JUnit summary. Preserve only
        # known case names from complete events, even if adb cut off mid-byte.
        raw = exc.output or ""
        if isinstance(raw, bytes):
            raw = raw.decode("utf-8", errors="replace")
        known = {f"{PACKAGE}.{name}": name for name in expected}
        failed = active = None
        for _, code, entries in status_events(raw.replace("\r\n", "\n")):
            fields = dict(entries)
            name = known.get(f"{fields.get('class')}#{fields.get('test')}")
            if not name or len(fields) != len(entries):
                continue
            if code == "1":
                active = name
            elif active == name:
                active = None
            if code in ("-1", "-2") and not failed:
                failed = name
        reason = (f"timeout after {exc.timeout}s" if isinstance(exc, subprocess.TimeoutExpired)
                  else f"exit {exc.returncode}")
        details = [f"Instrumentation interrupted ({reason})"]
        if failed:
            details.append(f"first failure {failed}")
        if active:
            details.append(f"unfinished {active}")
        raise RuntimeError(", ".join(details)) from None


def results(raw, expected=None, allow_theme_skip=False):
    # A startup timing or rebind note can also send status 0. Count named
    # test events only, and require a complete runner receipt even on adb exit 0.
    started, finished, indices = {}, {}, set()
    for block, code, entries in status_events(raw):
        if code not in {"1", "0", "-3", "-4"}:
            # A late suite summary can push the first assertion out of the tail.
            raise RuntimeError(f"Instrumentation failed (status {code})\n{first_failure_location(raw)}{block[:3000]}")
        fields = dict(entries)
        if "test" not in fields:
            continue
        # A run with a known selection needs one complete identity on each
        # named event. A later value must never mask a conflicting field.
        if expected is not None and (len(entries) != len(fields) or not fields.get("current")
                                     or fields.get("numtests") != str(len(expected))):
            raise RuntimeError(f"Incomplete or repeated case metadata for {fields['test']}")
        case = fields.get("class", ""), fields["test"]
        index = fields.get("current")
        if case in finished or (code == "1" and case in started):
            raise RuntimeError(f"Repeated instrumentation case: {case}")
        if code == "1":
            started[case] = index
            continue
        # A skipped test can be reported without a start. A pass cannot.
        if case in started:
            if started.pop(case) != index:
                raise RuntimeError(f"Instrumentation index changed for {case}")
        elif code == "0":
            raise RuntimeError(f"Missing instrumentation start for {case}")
        finished[case] = code
        if index is not None:
            indices.add(index)
    codes = list(finished.values())
    declared = set(re.findall(r"^INSTRUMENTATION_STATUS: numtests=(\d+)\s*$", raw, re.M))
    total = re.search(r"^OK \((\d+) tests?\)\s*$", raw, re.M)
    # JUnit's run count includes assumption failures (-4) but excludes @Ignore (-3).
    passed, skipped = codes.count("0"), codes.count("-3") + codes.count("-4")
    if (not passed or started or (indices and indices != {str(i + 1) for i in range(len(codes))})
            or declared != {str(passed + skipped)} or not total
            or int(total[1]) != passed + codes.count("-4") or "FAILURES!!!" in raw
            or not raw.strip().endswith("INSTRUMENTATION_CODE: -1")):
        raise RuntimeError("Incomplete or failed instrumentation\n" + raw[-3000:])
    if expected is not None:
        requested = {f"{PACKAGE}.{case}" for case in expected}
        actual = {f"{owner}#{method}" for owner, method in finished}
        exceptions = {f"{owner}#{method}" for (owner, method), code in finished.items()
                      if code != "0" and not (allow_theme_skip and code == "-4" and
                                               f"{owner}#{method}" == f"{PACKAGE}.{THEME_CASE}")}
        if actual != requested or exceptions:
            raise RuntimeError(f"Run mismatch. Missing {sorted(requested - actual)}, "
                               f"unexpected {sorted(actual - requested)}, skipped {sorted(exceptions)}")
    return passed, skipped


def save_keyboard_frames(folder, receipt, checked, font_scale=None):
    """Collect only the debug keyboard's own drawings announced by this pass."""
    reports = re.findall(r"^INSTRUMENTATION_STATUS: imeFrame=(.*)$", receipt, re.M)
    if not 1 <= len(reports) <= 128:
        raise RuntimeError(f"Expected 1 to 128 keyboard frames, reported {len(reports)}")
    scenes = {}
    for entry in reports:
        match = re.fullmatch(r"([a-z][a-z0-9-]{0,62}) ([1-9][0-9]{0,3})x([1-9][0-9]{0,3}) "
                             r"fontScale=([0-9]+\.[0-9]+)", entry)
        if not match:
            raise RuntimeError("Invalid keyboard frame report")
        if match[1] in scenes:
            raise RuntimeError(f"Repeated keyboard frame name: {match[1]}")
        if font_scale and float(match[4]) != float(font_scale):
            raise RuntimeError(f"Keyboard frame {match[1]} has font scale {match[4]}, expected {font_scale}")
        scenes[match[1]] = int(match[2]), int(match[3])
    folder.mkdir(mode=0o700)
    limit = 16 * 1024 * 1024
    for name, size in scenes.items():
        # Read one bounded file from this debug package. ADB never captures
        # the screen, enumerates the sandbox or selects another device.
        png = checked("exec-out", "run-as", PACKAGE, "head", "-c", str(limit + 1),
                      f"files/{name}.png", timeout=15, binary=True)
        if (not 45 <= len(png) <= limit or not png.startswith(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
                or not png.endswith(b"\0\0\0\0IEND\xaeB\x60\x82") or struct.unpack(">II", png[16:24]) != size):
            raise RuntimeError(f"Missing or inconsistent keyboard PNG for {name}")
        (folder / f"{name}.png").write_bytes(png)
    (folder / "frames.txt").write_text("\n".join(reports) + "\n", encoding="utf-8")
    return len(scenes)


def instrument(adb, api, name, process, night, font_scale=None, cases=None, repeat=1, *,
               frame_dir=None, app_locale=None):
    expected = cases or select_cases(())

    def inspect(*args, starting=False):
        if process.poll() is not None:
            raise RuntimeError(f"Temporary emulator exited with status {process.returncode}")
        return subprocess.check_output([*adb, *args], encoding="utf-8", timeout=15,
                                       stderr=subprocess.PIPE if starting else None).strip()

    deadline = time.monotonic() + 180
    print(f"Booting temporary Android API {api} emulator", flush=True)
    while time.monotonic() < deadline:
        try:
            if inspect("shell", "getprop", "sys.boot_completed", starting=True) == "1":
                break
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            pass  # adb may see the new transport before Android is ready.
        time.sleep(2)
    else:
        raise RuntimeError("Temporary emulator did not boot")

    def checked(*args, timeout=90, binary=False):
        # Check the fresh AVD name before each mutating command. Never fall
        # back to another serial, even if the emulator exits during setup.
        verify_guest(name, api, inspect("emu", "avd", "name"),
                     *(inspect("shell", "getprop", prop) for prop in
                       ("ro.kernel.qemu", "ro.hardware", "ro.build.version.sdk")))
        if binary:
            return subprocess.check_output([*adb, *args], timeout=timeout)
        return subprocess.check_output([*adb, *args], encoding="utf-8", timeout=timeout).strip()

    checked("shell", "input", "keyevent", "KEYCODE_WAKEUP")
    checked("shell", "wm", "dismiss-keyguard")
    checked("shell", "input", "keyevent", "KEYCODE_HOME")
    if font_scale:
        checked("shell", "settings", "put", "system", "font_scale", font_scale)
        actual = checked("shell", "settings", "get", "system", "font_scale")
        if actual != font_scale:
            raise RuntimeError(f"Expected font scale {font_scale}, got {actual}")
        print(f"Guest font scale: {actual}", flush=True)
    for apk in (APP, TEST):
        if "Success" not in checked("install", "-t", str(apk)).splitlines():
            raise RuntimeError(f"Could not install {apk.name}")
    if app_locale:
        checked("shell", "cmd", "locale", "set-app-locales", PACKAGE, "--user", "0", "--locales", app_locale)
        actual = checked("shell", "cmd", "locale", "get-app-locales", PACKAGE, "--user", "0")
        if f"[{app_locale}]" not in actual:
            raise RuntimeError(f"Expected app locale {app_locale}, got {actual}")
        print(f"Debug app locale: {app_locale}", flush=True)
    for _ in range(20):
        if IME in inspect("shell", "ime", "list", "-a", "-s").splitlines():
            break
        time.sleep(1)
    else:
        raise RuntimeError("Test IME was not registered")
    checked("shell", "settings", "put", "secure", "show_ime_with_hard_keyboard", "1")
    checked("shell", "ime", "enable", IME)
    checked("shell", "ime", "set", IME)
    if inspect("shell", "settings", "get", "secure", "default_input_method") != IME:
        raise RuntimeError("Test IME was not selected")
    args = ["shell", "am", "instrument", "-w", "-r"]
    if frame_dir is not None:
        args.extend(["-e", "capture", "1"])
    if cases:
        args.extend(["-e", "class", ",".join(f"{PACKAGE}.{case}" for case in cases)])
        print(f"Focused run only ({len(cases)} selected)", flush=True)
    if night:
        initial = inspect("shell", "cmd", "uimode", "night")
        checked("shell", "settings", "put", "secure", "sysui_qs_tiles", "dark,wifi,bt,cell,flashlight,rotation")
        args.extend(["-e", "toggleNightMode", "1"])
    print(f"Running Android {api} instrumentation on {name}", flush=True)
    for attempt in range(1, repeat + 1):
        if repeat > 1:
            print(f"Focused pass {attempt}/{repeat}", flush=True)
        if attempt > 1:
            # A fresh instrumentation process, on the same disposable guest.
            # A failure ends the run. No retry or combined green result.
            checked("shell", "input", "keyevent", "KEYCODE_HOME")
            if inspect("shell", "settings", "get", "secure", "default_input_method") != IME:
                raise RuntimeError("Test IME is no longer selected")
        receipt = run_pass(checked, args, expected)
        passed, skipped = results(receipt, expected, not night and not cases)
        if night and (skipped or initial != inspect("shell", "cmd", "uimode", "night")):
            raise RuntimeError("Night-mode run skipped tests or did not restore its starting mode")
        if frame_dir is not None:
            count = save_keyboard_frames(frame_dir / f"pass-{attempt}", receipt, checked, font_scale)
            print(f"Verified {count} keyboard drawings", flush=True)
        print(f"Android API {api}: {passed} passed, {skipped} skipped", flush=True)


def reap_guest(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def adb_lists(adb, serial, timeout=15):
    devices = subprocess.check_output([adb, "devices"], encoding="utf-8", timeout=timeout)
    return any(line.split()[:1] == [serial] for line in devices.splitlines())


def wait_for_removal(adb, serial):
    # ADB may still list an offline transport after its emulator has exited.
    # Observe only. Never disconnect a device or retry a busy launch.
    deadline = time.monotonic() + 2
    while (remaining := deadline - time.monotonic()) > 0:
        if not adb_lists(adb, serial, remaining):
            return
        time.sleep(min(0.05, remaining))
    raise RuntimeError(f"ADB still lists {serial} after emulator shutdown")


@contextmanager
def guest_session(cmd, env, log, adb, serial):
    """Own the process from launch until ADB drops its transport."""
    process = subprocess.Popen(cmd, env=env, stdout=log, stderr=subprocess.STDOUT)
    completed = False
    try:
        yield process
        completed = True
    finally:
        reap_guest(process)
        try:
            wait_for_removal(adb, serial)
        except (OSError, subprocess.SubprocessError, RuntimeError) as error:
            # A cleanup failure must not hide a failed test or cancellation.
            if completed:
                raise
            print(f"Could not confirm ADB cleanup: {error}", file=sys.stderr)


@contextmanager
def cleanup_on_termination():
    """Interrupt tests immediately, but let launch and cleanup finish atomically."""
    if (threading.current_thread() is not threading.main_thread() or
            signal.getsignal(signal.SIGTERM) != signal.SIG_DFL):
        yield nullcontext  # Embedded callers own their cancellation policy.
        return

    interruptible = False
    exit_code = None

    def stop(signum, _frame):
        nonlocal exit_code
        if exit_code is None:
            exit_code = 128 + signum
            if interruptible:
                raise SystemExit(exit_code)

    @contextmanager
    def cancellable():
        nonlocal interruptible
        try:
            interruptible = True
            if exit_code is not None:
                raise SystemExit(exit_code)
            yield
        finally:
            interruptible = False

    previous = signal.signal(signal.SIGTERM, stop)
    try:
        yield cancellable
    finally:
        signal.signal(signal.SIGTERM, previous)
    if exit_code is not None:
        raise SystemExit(exit_code)


def run(sdk, api, night, font_scale=None, cases=None, repeat=1, *, save_frames=False, app_locale=None,
        short_window=False):
    if short_window and not cases:
        raise ValueError("Short windows are an additional focused check")
    tag, _, _, _, port = PROFILES[api]
    emulator = sdk / "emulator/emulator"
    adb = sdk / "platform-tools/adb"
    image = sdk / "system-images" / f"android-{api}" / tag / "x86_64/system.img"
    for path in (emulator, adb, image, APP, TEST):
        if not path.is_file():
            raise RuntimeError(f"Missing {path}")
    with ZipFile(APP) as apk:
        if "lib/x86_64/libsuzaku_map.so" not in apk.namelist():
            raise RuntimeError("Build the debug APK with SUZAKU_ANDROID_ABIS=x86_64")
    serial = f"emulator-{port}"
    if adb_lists(adb, serial):
        raise RuntimeError(f"{serial} already exists. Leave that device untouched and free the test port.")
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    # A read-only clone can allocate a large qcow2 overlay under /tmp even
    # with TMPDIR set. Use an empty data image in our own temporary AVD.
    with cleanup_on_termination() as cancellable, TemporaryDirectory(dir=target, prefix=f"Suzaku{api}_") as scratch:
        root = Path(scratch)
        frames = root / "frames" if save_frames else None
        if frames is not None:
            frames.mkdir(mode=0o700)
        with cancellable():
            data = prepare(root, api, short_window=short_window)
            if short_window:
                print(f"Short window (supplemental check): {PROFILES[api][1]} x {SHORT_HEIGHT[api]} px", flush=True)
        env = dict(os.environ, TMPDIR=scratch, ANDROID_EMULATOR_HOME=scratch,
                   ANDROID_AVD_HOME=str(data.parent), ANDROID_HOME=str(sdk))
        cmd = [emulator, "-avd", root.name, "-port", str(port), "-datadir", data,
               "-no-snapshot", "-no-window", "-no-boot-anim", "-no-audio", "-no-metrics",
               "-camera-front", "none", "-camera-back", "none", "-cores", "3", "-memory",
               "2048", "-accel", "on", "-gpu", "swiftshader_indirect"]
        with (root / "emulator.log").open("xb") as log:
            # Popen can already own a child before returning its handle.
            # Accept cancellation only once the cleanup scope owns it too.
            with guest_session(cmd, env, log, adb, serial) as process, cancellable():
                instrument([adb, "-s", serial], api, root.name, process, night, font_scale, cases,
                           repeat, frame_dir=frames, app_locale=app_locale)
        if frames is not None:
            with cancellable():
                destination = target / f"keyboard-frames-{root.name}"
                if destination.exists():
                    raise RuntimeError(f"Frame output already exists: {destination}")
                frames.rename(destination)
                print(f"Keyboard frames: {destination}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--api", choices=sorted(PROFILES), type=int)
    parser.add_argument("--list", action="store_true", help="list matching JUnit cases without an SDK or adb")
    parser.add_argument("--focus", action="append", default=[], metavar="TEXT",
                        help="run cases containing TEXT in Class#method (case-insensitive, repeat for a union)")
    parser.add_argument("--group", action="append", default=[], choices=sorted(scenario_files(TEST_SOURCES)),
                        help="select a keyboard scenario file, combined with any other requested cases")
    parser.add_argument("--repeat", type=int, default=1, metavar="N",
                        help="run a focused selection N times on one guest, stopping at the first failure")
    parser.add_argument("--night-mode", action="store_true", help="include the system theme tile on API 29")
    parser.add_argument("--font-scale", choices=("1.3", "1.5", "2.0"),
                        help="run the same suite with larger text on the temporary guest")
    parser.add_argument("--short-window", action="store_true",
                        help="run a focused check at reduced height on the temporary guest")
    parser.add_argument("--app-locale", choices=("en", "zh-CN"),
                        help="set only the debug app's interface language on API 35")
    parser.add_argument("--save-frames", action="store_true",
                        help="save instrumented keyboard drawings under target/ after a successful run")
    args = parser.parse_args()
    try:
        cases = select_cases(args.focus, groups=args.group) if args.list or args.focus or args.group else None
    except (OSError, RuntimeError) as exc:
        parser.error(str(exc))
    if args.list:
        print("\n".join(cases))
        return
    if not args.api:
        parser.error("--api is required to start a guest")
    if args.repeat < 1 or (args.repeat > 1 and not cases):
        parser.error("--repeat requires a positive count and a focused selection")
    if args.short_window and not cases:
        parser.error("--short-window requires a focused selection")
    if args.night_mode and args.api != 29:
        parser.error("--night-mode requires --api 29")
    if args.app_locale and args.api != 35:
        parser.error("--app-locale requires --api 35")
    if cases and args.night_mode != (THEME_CASE in cases):
        parser.error("the system theme case and --night-mode must be selected together in focused runs")
    home = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or Path.home() / "Android/Sdk"
    try:
        run(Path(home).resolve(), args.api, args.night_mode, args.font_scale, cases, args.repeat,
            save_frames=args.save_frames, app_locale=args.app_locale, short_window=args.short_window)
    except (RuntimeError, OSError, subprocess.SubprocessError, BadZipFile) as exc:
        sys.exit(str(exc))


if __name__ == "__main__":
    main()
