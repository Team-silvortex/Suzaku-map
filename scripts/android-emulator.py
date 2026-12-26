#!/usr/bin/env python3
"""Run the debug IME suite on a new, disk-backed Linux emulator. Never target a phone."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import time
from zipfile import ZipFile, BadZipFile


ROOT = Path(__file__).resolve().parents[1]
APK = ROOT / "android/app/build/outputs/apk"
APP = APK / "debug/app-debug.apk"
TEST = APK / "androidTest/debug/app-debug-androidTest.apk"
PACKAGE = "dev.suzaku.android.ime"
IME = f"{PACKAGE}/.SuzakuInputMethodService"
RUNNER = f"{PACKAGE}.test/androidx.test.runner.AndroidJUnitRunner"
# API, image tag, width, height, density, console port. No serial override.
PROFILES = {
    29: ("google_apis", 320, 640, 160, 5586),
    35: ("google_apis_playstore", 1080, 2400, 420, 5584),
}


def prepare(root, api):
    tag, width, height, density, _ = PROFILES[api]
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


def results(raw):
    # A startup timing or rebind note can also send status 0. Count named
    # test events only, and require a complete runner receipt even on adb exit 0.
    events = re.split(r"^INSTRUMENTATION_STATUS_CODE: (-?\d+)\s*$", raw, flags=re.M)
    codes = []
    for block, code in zip(events[::2], events[1::2]):
        if code not in {"1", "0", "-3", "-4"}:
            # A late suite summary can push the first assertion out of the tail.
            raise RuntimeError(f"Instrumentation failed (status {code})\n{block[:3000]}")
        if re.search(r"^INSTRUMENTATION_STATUS: test=\S", block, re.M):
            codes.append(code)
    declared = set(re.findall(r"^INSTRUMENTATION_STATUS: numtests=(\d+)\s*$", raw, re.M))
    total = re.search(r"^OK \((\d+) tests?\)\s*$", raw, re.M)
    # JUnit's run count includes assumption failures (-4) but excludes @Ignore (-3).
    passed, skipped = codes.count("0"), codes.count("-3") + codes.count("-4")
    if (not passed or declared != {str(passed + skipped)} or not total
            or int(total[1]) != passed + codes.count("-4") or "FAILURES!!!" in raw
            or not raw.strip().endswith("INSTRUMENTATION_CODE: -1")):
        raise RuntimeError("Incomplete or failed instrumentation\n" + raw[-3000:])
    return passed, skipped


def instrument(adb, api, name, process, night):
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

    def checked(*args, timeout=90):
        # Check the fresh AVD name before each mutating command. Never fall
        # back to another serial, even if the emulator exits during setup.
        verify_guest(name, api, inspect("emu", "avd", "name"),
                     *(inspect("shell", "getprop", prop) for prop in
                       ("ro.kernel.qemu", "ro.hardware", "ro.build.version.sdk")))
        return subprocess.check_output([*adb, *args], encoding="utf-8", timeout=timeout).strip()

    checked("shell", "input", "keyevent", "KEYCODE_WAKEUP")
    checked("shell", "wm", "dismiss-keyguard")
    checked("shell", "input", "keyevent", "KEYCODE_HOME")
    for apk in (APP, TEST):
        if "Success" not in checked("install", "-t", str(apk)).splitlines():
            raise RuntimeError(f"Could not install {apk.name}")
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
    if night:
        initial = inspect("shell", "cmd", "uimode", "night")
        checked("shell", "settings", "put", "secure", "sysui_qs_tiles", "dark,wifi,bt,cell,flashlight,rotation")
        args.extend(["-e", "toggleNightMode", "1"])
    print(f"Running Android {api} instrumentation on {name}", flush=True)
    passed, skipped = results(checked(*args, RUNNER, timeout=1200))
    if night and (skipped or initial != inspect("shell", "cmd", "uimode", "night")):
        raise RuntimeError("Night-mode run skipped tests or did not restore its starting mode")
    print(f"Android API {api}: {passed} passed, {skipped} skipped")


def run(sdk, api, night):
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
    devices = subprocess.check_output([adb, "devices"], encoding="utf-8", timeout=15)
    if any(line.split()[:1] == [serial] for line in devices.splitlines()):
        raise RuntimeError(f"{serial} already exists. Leave that device untouched and free the test port.")
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    # A read-only clone can allocate a large qcow2 overlay under /tmp even
    # with TMPDIR set. Use an empty data image in our own temporary AVD.
    with TemporaryDirectory(dir=target, prefix=f"Suzaku{api}_") as scratch:
        root = Path(scratch)
        data = prepare(root, api)
        env = dict(os.environ, TMPDIR=scratch, ANDROID_EMULATOR_HOME=scratch,
                   ANDROID_AVD_HOME=str(data.parent), ANDROID_HOME=str(sdk))
        cmd = [emulator, "-avd", root.name, "-port", str(port), "-datadir", data,
               "-no-snapshot", "-no-window", "-no-boot-anim", "-no-audio", "-no-metrics",
               "-camera-front", "none", "-camera-back", "none", "-cores", "3", "-memory",
               "2048", "-accel", "on", "-gpu", "swiftshader_indirect"]
        with (root / "emulator.log").open("xb") as log:
            process = subprocess.Popen(cmd, env=env, stdout=log, stderr=subprocess.STDOUT)
            try:
                instrument([adb, "-s", serial], api, root.name, process, night)
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=20)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--api", choices=sorted(PROFILES), type=int, required=True)
    parser.add_argument("--night-mode", action="store_true", help="include the system theme tile on API 29")
    args = parser.parse_args()
    if args.night_mode and args.api != 29:
        parser.error("--night-mode requires --api 29")
    home = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or Path.home() / "Android/Sdk"
    try:
        run(Path(home).resolve(), args.api, args.night_mode)
    except (RuntimeError, OSError, subprocess.SubprocessError, BadZipFile) as exc:
        sys.exit(str(exc))


if __name__ == "__main__":
    main()
