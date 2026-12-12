#!/usr/bin/env python3
"""Strict J/no-commit edits on an owned real IBus engine, never the desktop.

The outer runner creates a private HOME/XDG/Compose tree and dbus-run-session.
Only synthetic Factory.CreateEngine peers receive FocusIn; no ProcessKeyEvent,
desktop input context, global engine change, model or installed binary is used.
The host path must be supplied explicitly. This is protocol/engine acceptance,
not physical keyboard, desktop focus, or the Rust asynchronous Lese queue gate.
--preflight-only validates dependencies and isolation without starting IBus/host.
"""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import uuid

sys.dont_write_bytecode = True
from fixtures.compose_fixture import require_private_compose
from fixtures.native_probe_cleanup import preserve_primary_failure, report_native_diagnostic

MAX_RESPONSE = 65536
PRIVATE_PREFIX = "suzaku-lese-native."


def executable(value):
    path = Path(value)
    if not path.is_absolute() or not path.is_file() or not os.access(path, os.X_OK):
        raise argparse.ArgumentTypeError("requires an existing absolute executable path")
    return path.resolve(strict=True)


def load_fixture():
    # Import only reusable class definitions. The existing module has a guarded
    # main and does not read environment/configuration or start services here.
    source = Path(__file__).with_name("test-custom-shortcuts-ibus.py")
    spec = importlib.util.spec_from_file_location("suzaku_owned_ibus_fixture", source)
    if spec is None or spec.loader is None:
        raise RuntimeError("private native fixture could not be loaded")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def require_private(environment):
    runtime = Path(environment.get("XDG_RUNTIME_DIR", ""))
    if (environment.get("SUZAKU_LESE_NATIVE_QA") != "1"
            or runtime.parent != Path("/tmp") or not runtime.name.startswith(PRIVATE_PREFIX)
            or not runtime.is_dir() or runtime.is_symlink()
            or runtime.stat().st_uid != os.getuid()
            or stat.S_IMODE(runtime.stat().st_mode) & 0o077):
        raise ValueError("J QA requires its owned private /tmp/suzaku-lese-native.* directory")
    if environment.get("DISPLAY") or environment.get("WAYLAND_DISPLAY"):
        raise ValueError("J QA must not address a desktop display")
    if not environment.get("DBUS_SESSION_BUS_ADDRESS"):
        raise ValueError("J QA requires its fresh dbus-run-session")
    exact_paths = {
        "HOME": "home", "XDG_CONFIG_HOME": "config", "XDG_DATA_HOME": "data",
        "XDG_CACHE_HOME": "cache", "TMPDIR": "tmp",
    }
    for variable, directory in exact_paths.items():
        path = runtime / directory
        if (environment.get(variable) != str(path) or not path.is_dir() or path.is_symlink()
                or path.stat().st_uid != os.getuid()
                or stat.S_IMODE(path.stat().st_mode) & 0o077):
            raise ValueError("J QA requires private " + variable)
    if (environment.get("IBUS_ADDRESS") != f"unix:path={runtime}/ibus.sock"
            or environment.get("SUZAKU_LINUX_IME_SOCKET") != str(runtime / "suzaku-ime/host.sock")
            or environment.get("SUZAKU_IME_CONFIG") != str(runtime / "ime.json")):
        raise ValueError("J QA requires only its private IBus, config and host socket")
    if (environment.get("GSETTINGS_BACKEND") != "memory"
            or environment.get("GIO_USE_VFS") != "local"
            or environment.get("LD_PRELOAD") or environment.get("SUZAKU_LEXICON_DIR")
            or environment.get("SUZAKU_IBUS_INLINE_PREEDIT")):
        raise ValueError("J QA requires memory GSettings, local GIO and the unmodified fallback host")
    require_private_compose(runtime, environment)
    for name in ("ibus.sock", "suzaku-ime", "ime.json"):
        path = runtime / name
        if path.exists() or path.is_symlink():
            raise ValueError("J QA requires fresh runtime paths")
    return runtime


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate snapshot field")
        result[key] = value
    return result


def canonical_uuid(value):
    return isinstance(value, str) and str(uuid.UUID(value)) == value


def u64(value):
    return type(value) is int and 0 <= value <= (1 << 64) - 1


def acknowledged(payload, before):
    # Never borrow a subscription frame to turn a bare '1' into an edit receipt.
    assert 1 < len(payload) <= MAX_RESPONSE, "missing or oversized same-connection J receipt"
    assert payload[:1] == b"1", "J operation was not acknowledged"
    body = payload[1:]
    assert body.endswith(b"\n") and body.count(b"\n") == 1, "J receipt needs exactly one frame and EOF"
    try:
        frame = json.loads(body.decode("utf-8"), object_pairs_hook=unique_object)
        valid_host = isinstance(frame, dict) and canonical_uuid(frame.get("host"))
    except (ValueError, UnicodeError, TypeError, AttributeError):
        raise AssertionError("J receipt is not one strict UTF-8 snapshot") from None
    assert valid_host and type(frame.get("version")) is int and frame["version"] == 1, \
        "J receipt has invalid identity"
    assert (frame["host"] == before["host"] and u64(frame.get("context"))
            and frame["context"] == before["context"] and u64(frame.get("revision"))
            and frame["revision"] > before["revision"]), "J receipt does not bind the original target"
    assert frame.get("focused") is True and frame.get("private") is False, "J receipt lost public focus"
    assert "committed_text" not in frame and "surrounding_text" not in frame, "receipt exposed unrelated text"
    assert isinstance(frame.get("seed"), str) and frame.get("language") in ("en", "zh-Hans", "ja"), \
        "J receipt has invalid composition"
    rows, selected = frame.get("candidates"), frame.get("selected")
    assert isinstance(rows, list) and len(rows) <= 64 and type(selected) is int and selected >= 0, \
        "J receipt has invalid candidate shape"
    assert (not rows and selected == 0) or selected < len(rows), "J receipt has invalid selection"
    assert all(isinstance(row, dict) and isinstance(row.get("text"), str) for row in rows), \
        "J receipt has invalid candidates"
    return frame


def request(frame, action, *, host=None, context=None, revision=None):
    header = (f'J{frame["host"] if host is None else host} '
              f'{frame["context"] if context is None else context} '
              f'{frame["revision"] if revision is None else revision} ')
    return header.encode("ascii") + (action.encode("utf-8") if isinstance(action, str) else action)


def edit(fixture, peer, action):
    before, commits = fixture.fresh(), peer.commits.copy()
    frame = acknowledged(fixture.command(request(before, action)), before)
    fixture.pump()
    assert fixture.fresh() == frame, "J same-connection receipt differs from authoritative state"
    assert peer.commits == commits, "J no-commit edit emitted CommitText"
    return frame


def rejected(fixture, peer, action, **identity):
    before, commits = fixture.fresh(), peer.commits.copy()
    assert fixture.command(request(before, action, **identity)) == b"0", "invalid J edit was not rejected"
    fixture.pump()
    assert fixture.fresh() == before, "rejected J edit changed native state"
    assert peer.commits == commits, "rejected J edit emitted CommitText"


def public(fixture, peer):
    peer.content(fixture.IBus.InputPurpose.FREE_FORM, 0)
    fixture.wait(lambda: (frame := fixture.fresh())["focused"] and not frame["private"],
                 "owned engine public context")


def check_semantic_no_commit(fixture, peer):
    frame = edit(fixture, peer, "Thel")
    assert frame["seed"] == "hel", "literal replace did not preserve seed"
    index = next(index for index, row in enumerate(frame["candidates"]) if row["text"] == "hello")
    frame = edit(fixture, peer, "N" + str(index))
    assert frame["seed"] == "hel" and frame["selected"] == index, "N adopted or selected the wrong row"
    frame = edit(fixture, peer, "D" + str(index))
    assert frame["seed"] == "hello", "D did not adopt an editable candidate"
    assert edit(fixture, peer, "B")["seed"] == "hel", "semantic B lost exact adoption undo"
    frame = edit(fixture, peer, "D" + str(index))
    assert frame["seed"] == "hello"
    assert edit(fixture, peer, "S")["seed"] == "hello ", "S committed or lost literal continuation"
    frame = edit(fixture, peer, "X")
    assert not frame["seed"] and not frame["candidates"], "X failed to clear draft"
    assert not edit(fixture, peer, "B")["seed"], "empty B was not a no-op edit receipt"
    assert edit(fixture, peer, "S")["seed"] == " ", "empty S lost literal space"


def candidate_index(frame, text):
    return next(i for i, row in enumerate(frame["candidates"]) if row["text"] == text)


def check_undo_adoption(fixture, peer):
    edit(fixture, peer, "X")
    rejected(fixture, peer, "U")
    start = edit(fixture, peer, "Thel")
    rejected(fixture, peer, "U")
    adopted = edit(fixture, peer, f'D{candidate_index(start, "hello")}')
    assert adopted["seed"] == "hello"
    rejected(fixture, peer, "U", revision=start["revision"])
    rejected(fixture, peer, "U", context=adopted["context"] + 1)
    rejected(fixture, peer, "U", host=str(uuid.uuid4()))
    for invalid in ("U0", "U ", "Uhello", "U\0"):
        rejected(fixture, peer, invalid)
    for legacy in ("A", "E"):
        assert fixture.command(f'{legacy}{adopted["host"]} {adopted["revision"]} U') == b"0"
        assert fixture.fresh() == adopted, "legacy action consumed an owned undo"

    # Re-adopting a literal must preserve the last meaningful undo.
    assert edit(fixture, peer, f'D{candidate_index(adopted, "hello")}')["seed"] == "hello"
    assert edit(fixture, peer, "U")["seed"] == "hel"
    rejected(fixture, peer, "U")
    assert edit(fixture, peer, "B")["seed"] == "he", "undo fell through to deletion"

    # Continuing without adoption invalidates undo. Space with an explicit
    # replacement owns one undo that also removes its added separator.
    start = edit(fixture, peer, "Thel")
    edit(fixture, peer, f'D{candidate_index(start, "hello")}')
    assert edit(fixture, peer, "S")["seed"] == "hello "
    rejected(fixture, peer, "U")
    start = edit(fixture, peer, "Thel")
    edit(fixture, peer, f'N{candidate_index(start, "hello")}')
    assert edit(fixture, peer, "S")["seed"] == "hello "
    assert edit(fixture, peer, "U")["seed"] == "hel"
    rejected(fixture, peer, "U")


def check_undo_budget(fixture, peer):
    # A long spelling can convert to a short enough seed. Only the hidden
    # undo differs across the 256-scalar boundary. Use the legacy panel to
    # stage the long source without injecting any keyboard events.
    edit(fixture, peer, "X")
    fixture.control("Lzh-Hans")
    fixture.wait(lambda: fixture.fresh()["language"] == "zh-Hans", "Chinese undo fixture")
    for length in (256, 257):
        prefix = "你" * (length - 5)
        original, completion = prefix + "nihao", prefix + "你好"
        assert len(original) == length and len(completion) < 256
        frame = fixture.fresh()
        assert fixture.command(f'A{frame["host"]} {frame["revision"]} T{original}') == b"1"
        frame = fixture.fresh()
        index = candidate_index(frame, completion)
        frame = edit(fixture, peer, f"D{index}")
        assert frame["seed"] == completion
        if length == 256:
            assert edit(fixture, peer, "U")["seed"] == original
        else:
            rejected(fixture, peer, "U")
            rejected(fixture, peer, "B")
            # Both rejected J requests must leave ordinary panel undo intact.
            payload = fixture.command(f'E{frame["host"]} {frame["revision"]} B')
            assert acknowledged(payload, frame)["seed"] == original
        assert fixture.fresh()["seed"] == original
        assert not peer.commits, "undo emitted CommitText"
    edit(fixture, peer, "X")
    fixture.control("Len")
    fixture.wait(lambda: fixture.fresh()["language"] == "en", "English undo fixture restored")


def check_literal_unicode(fixture, peer):
    literal = 'suzaku.draft.clear(revision: 0) 日本😀'
    assert edit(fixture, peer, "T" + literal)["seed"] == literal, "literal text was interpreted as a program"
    assert edit(fixture, peer, "B")["seed"] == literal[:-1], "B split the final Unicode scalar"
    assert edit(fixture, peer, "Te\u0301")["seed"] == "e\u0301"
    assert edit(fixture, peer, "B")["seed"] == "e", "B removed a grapheme instead of one scalar"


def check_text_limits(fixture, peer):
    maximum = "😀" * 256
    assert edit(fixture, peer, "T" + maximum)["seed"] == maximum, "maximum Unicode draft was truncated"
    rejected(fixture, peer, "S")
    assert edit(fixture, peer, "T" + "x" * 255)["seed"] == "x" * 255
    assert edit(fixture, peer, "S")["seed"] == "x" * 255 + " ", "bounded continuation lost its separator"
    for action in ("T" + "😀" * 257, "T" + "x" * 257, "T" + "x" * 1025,
                   "Tsynthetic\nline", "Tsynthetic\rline", "Tsynthetic\tline",
                   "Tsynthetic\0tail", b"T\xff"):
        rejected(fixture, peer, action)


def check_identity_and_forbidden_actions(fixture, peer):
    frame = edit(fixture, peer, "Thel")
    rejected(fixture, peer, "Tsynthetic", host=str(uuid.uuid4()))
    uppercase = frame["host"].upper()
    rejected(fixture, peer, "Tsynthetic", host=(uppercase if uppercase != frame["host"]
                                               else "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA"))
    rejected(fixture, peer, "Tsynthetic", context="0" + str(frame["context"]))
    rejected(fixture, peer, "Tsynthetic", revision="0" + str(frame["revision"]))
    rejected(fixture, peer, "Tsynthetic", revision=frame["revision"] - 1)
    for action in ("K0", "C", "", "N00", "D00", "N-1", "Xsynthetic", "Bsynthetic", "Ssynthetic"):
        rejected(fixture, peer, action)


def check_context_boundary(fixture, peer):
    old = edit(fixture, peer, "Thel")
    peer.event("Reset")
    fixture.wait(lambda: fixture.fresh()["context"] > old["context"], "reset retired context")
    assert not fixture.fresh()["seed"], "reset left a stale draft"
    rejected(fixture, peer, "Tsynthetic", context=old["context"])
    assert edit(fixture, peer, "Thel")["seed"] == "hel", "new context did not recover normal editing"


def check_private_and_bypass(fixture, peer):
    old = edit(fixture, peer, "Thel")
    peer.content(fixture.IBus.InputPurpose.FREE_FORM, 1 << 11)
    fixture.wait(lambda: fixture.fresh()["private"], "private hint acknowledgement")
    for action in ("N0", "D0", "Tsynthetic", "X", "B", "S", "U"):
        rejected(fixture, peer, action)
    rejected(fixture, peer, "Tsynthetic", context=old["context"])
    public(fixture, peer)
    for purpose in (fixture.IBus.InputPurpose.PASSWORD, fixture.IBus.InputPurpose.PIN,
                    fixture.IBus.InputPurpose.DIGITS, fixture.IBus.InputPurpose.NUMBER,
                    fixture.IBus.InputPurpose.PHONE):
        edit(fixture, peer, "Thel")
        peer.content(purpose, 0)
        fixture.wait(lambda: fixture.fresh()["private"], "bypass metadata acknowledgement")
        for action in ("Tsynthetic", "X", "B", "S", "U"):
            rejected(fixture, peer, action)
        public(fixture, peer)
        assert not fixture.fresh()["seed"], "bypass transition restored a stale draft"


def check_ack_validation(fixture, peer):
    before = fixture.fresh()
    payload = fixture.command(request(before, "Thel"))
    receipt = acknowledged(payload, before)
    broken = [b"1", b"1\n", b"1\xff\n", payload + b"1", payload + payload[1:],
              b'1{"version":1,' + json.dumps(receipt).encode()[1:] + b"\n"]
    for patch in ({"context": before["context"] + 1}, {"revision": before["revision"]},
                  {"private": True}, {"focused": False}, {"host": str(uuid.uuid4())}):
        broken.append(b"1" + json.dumps(dict(receipt, **patch)).encode() + b"\n")
    for invalid in broken:
        try:
            acknowledged(invalid, before)
        except AssertionError:
            continue
        raise AssertionError("bare, stale or unrelated receipt passed strict acknowledgement checks")
    fixture.pump()
    assert fixture.fresh() == receipt, "receipt parser checks mutated the host"
    assert not peer.commits, "receipt checks committed fixture text"


CHECKS = (check_semantic_no_commit, check_undo_adoption, check_undo_budget,
          check_literal_unicode, check_text_limits,
          check_identity_and_forbidden_actions, check_context_boundary,
          check_private_and_bypass, check_ack_validation)


def inside(arguments):
    runtime = require_private(os.environ)
    fixture_module = load_fixture()
    import gi
    gi.require_version("IBus", "1.0")
    from gi.repository import IBus, GLib, Gio
    if arguments.preflight_only:
        print("PASS: private J fixture preflight; IBus and host were not started", flush=True)
        return 0
    fixture = fixture_module.Fixture(runtime, runtime / "ime.json", arguments.host, IBus, GLib, Gio)
    try:
        fixture.start()
        watch = fixture_module.Watch(fixture)
        peer = fixture_module.EnginePeer(fixture)
        peer.event("FocusIn")
        fixture.wait(lambda: watch.latest is not None and watch.latest["focused"], "owned IBus engine focus")
        for check in CHECKS:
            fixture.phase = check.__name__
            check(fixture, peer)
            print("PASS: " + check.__name__, flush=True)
        assert not peer.commits, "J protocol emitted committed application text"
        print(f"PASS: {len(CHECKS)} real private IBus J/no-commit protocol groups; no physical keys or desktop context", flush=True)
        return 0
    finally:
        failure = sys.exc_info()[1]
        if failure is not None:
            report_native_diagnostic("failure-before-teardown", phase=fixture.phase, started=fixture.started,
                                     bus=fixture.bus, daemon=fixture.daemon, processes=fixture.processes,
                                     error_type=type(failure).__name__, error="private J fixture assertion")
        with preserve_primary_failure("owned private J fixture teardown"):
            fixture.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", required=True, type=executable,
                        help="absolute path to the newly built linux_ime_host")
    parser.add_argument("--preflight-only", action="store_true")
    parser.add_argument("--inside", action="store_true", help=argparse.SUPPRESS)
    arguments = parser.parse_args()
    if sys.platform != "linux":
        parser.error("private native J acceptance requires Linux")
    if arguments.inside:
        return inside(arguments)
    if not Path("/usr/bin/dbus-run-session").is_file() or shutil.which("ibus-daemon") is None:
        parser.error("dbus-run-session and IBus must already be installed")
    with tempfile.TemporaryDirectory(prefix=PRIVATE_PREFIX, dir="/tmp") as directory:
        runtime = Path(directory)
        for name in ("home", "config", "data", "cache", "tmp"):
            (runtime / name).mkdir(mode=0o700)
        shutil.copyfile(Path(__file__).parent / "fixtures/compose.XCompose", runtime / "compose.XCompose")
        (runtime / "compose.XCompose").chmod(0o600)
        environment = {
            "PATH": os.defpath, "LANG": "C.UTF-8", "HOME": str(runtime / "home"),
            "XDG_RUNTIME_DIR": str(runtime), "XDG_CONFIG_HOME": str(runtime / "config"),
            "XDG_DATA_HOME": str(runtime / "data"), "XDG_CACHE_HOME": str(runtime / "cache"),
            "TMPDIR": str(runtime / "tmp"), "TMP": str(runtime / "tmp"), "TEMP": str(runtime / "tmp"),
            "XCOMPOSEFILE": str(runtime / "compose.XCompose"), "XLOCALEDIR": "/usr/share/X11/locale",
            "GSETTINGS_BACKEND": "memory", "GIO_USE_VFS": "local", "SUZAKU_LESE_NATIVE_QA": "1",
            "SUZAKU_IME_CONFIG": str(runtime / "ime.json"),
            "SUZAKU_LINUX_IME_SOCKET": str(runtime / "suzaku-ime/host.sock"),
            "IBUS_ADDRESS": f"unix:path={runtime}/ibus.sock",
        }
        command = ["/usr/bin/dbus-run-session", "--", "/usr/bin/python3", "-B", "-u",
                   str(Path(__file__).resolve()), "--inside", "--host", str(arguments.host)]
        if arguments.preflight_only:
            command.append("--preflight-only")
        process = subprocess.Popen(command, env=environment, stdin=subprocess.DEVNULL,
                                   cwd=runtime, start_new_session=True)
        try:
            return process.wait(timeout=90)
        except subprocess.TimeoutExpired:
            print("FAIL: private J fixture exceeded its fixed 90-second deadline", file=sys.stderr)
            return 1
        finally:
            # The new session contains only this owned bus/fixture/host. Retire
            # its whole process group before deleting the private runtime tree.
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait(timeout=3)


if __name__ == "__main__":
    raise SystemExit(main())
