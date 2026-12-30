#!/usr/bin/env python3
"""Print first-pass Android checks for edited files. Never run a build or select a device."""
import argparse
from pathlib import Path
import runpy
import shlex
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SRC = ROOT / "android/app/src"
# Use the same validators as the two standalone commands, including on a
# machine with no SDK. Neither module runs its main function on import.
TENSOR = runpy.run_path(str(HERE / "functional-tensor.py"))
EMULATOR = runpy.run_path(str(HERE / "android-emulator.py"))


def source_path(argument, directory=SRC):
    """Allow a short filename only when it is unique in the actual sources."""
    path = Path(argument)
    if path.name == argument:
        choices = [p for p in directory.rglob("*") if p.is_file() and p.name == argument]
        if len(choices) != 1:
            raise ValueError(f"{argument!r} has {len(choices)} matches. Pass an exact source path.")
        path = choices[0]
    resolved = path.resolve()
    if not resolved.is_relative_to(directory) or not resolved.is_file():
        raise ValueError(f"Expected a file under android/app/src, got {argument!r}")
    return resolved


def changed_sources():
    """Take both sides of the index into account, including new untracked files."""
    scope = SRC.relative_to(ROOT).as_posix()
    # Keep the deletion half of renames visible. A subset based only on
    # surviving files could miss the old owner's checks.
    raw = subprocess.check_output([
        "git", "--no-optional-locks", "status", "--porcelain=v1", "-z",
        "--no-renames", "--untracked-files=all", "--", scope,
    ], cwd=ROOT, timeout=15)
    if not raw:
        raise ValueError(f"No Git changes under {scope}. Pass a filename to plan a specific edit.")
    if not raw.endswith(b"\0"):
        raise ValueError("Incomplete Git status.")
    paths = []
    for entry in raw[:-1].decode("utf-8").split("\0"):
        status, name = entry[:2], entry[3:]
        if status not in {" A", "A ", " M", "M ", "MM", "AM", "??"} or entry[2:3] != " ":
            raise ValueError(f"Cannot narrow checks for {entry!r}. Review the change and run both full profiles.")
        path = source_path(ROOT / name)
        if path.relative_to(ROOT).as_posix() != name:
            raise ValueError(f"Expected a direct Android source path, got {name!r}")
        paths.append(name)
    return paths


def owners(report):
    """Use specialized declarations per path. Shared-only edits need the full suite."""
    found = {}
    for source in report["query"]:
        matches = [item for item in report["implementations"]
                   if source in item["source_hits"] or source in item["test_hits"]]
        if not matches:
            raise ValueError(f"No implementation declares {source}")
        for item in [m for m in matches if m["id"] != "android"] or matches:
            found[item["id"]] = item
    return list(found.values())


def device_filters(selected):
    files = EMULATOR["scenario_files"](EMULATOR["TEST_SOURCES"])
    group_names = {p.name: name for name, p in files.items()}
    groups, classes = set(), set()
    full = False
    for item in selected:
        device = {Path(t).name for t in item["tests"] if t.startswith("android/app/src/androidTest/")}
        cases = {group_names[name] for name in device if name in group_names}
        # A facade without a more precise scope still means all its cases.
        if item["id"] == "android" or ("SuzakuImeTest.kt" in device and not cases):
            full = True
            continue  # The inventory itself does not request large text.
        groups.update(cases)
        classes.update(Path(name).stem + "#" for name in device - {"SuzakuImeTest.kt"} if name.endswith("Test.kt"))
    return full, sorted(groups), sorted(classes)


def emulator_commands(full, groups, classes, checks, check_width):
    run = ["python3", "-B", "../scripts/android-emulator.py", "--api"]

    def group_args(names):
        return [arg for group in sorted(names) for arg in ("--group", group)]

    # Both width and writeback need a narrow display at double size.
    writes = {"writeback", "writing"}.intersection(groups) if "writeback" in groups else set()
    width = {"candidate", "overlap"}.intersection(groups) if check_width else set()
    narrow = writes | width
    if full:
        yield shlex.join([*run, "29", "--night-mode"])
        yield shlex.join([*run, "35"])
        # Shared edits still need the focused checks at a different scale.
        if narrow:
            yield shlex.join([*run, "29", "--font-scale", "2.0", *group_args(narrow)])
        return

    filters = group_args(groups)
    filters.extend(arg for name in classes for arg in ("--focus", name))
    # The theme check only runs on API 29. A restarted editor supplies
    # initial text for checking the spelling only from API 30 onwards.
    theme = EMULATOR["THEME_CASE"] in checks
    restart = {"restart"}.intersection(groups)
    if theme or narrow or restart:
        night = ["--night-mode"] if theme else []
        large = ["--font-scale", "2.0"] if narrow else []
        focus = filters if theme else group_args(narrow | restart)
        yield shlex.join([*run, "29", *night, *large, *focus])
    if not theme or writes or restart:
        focus = filters if not theme else group_args(writes | restart)
        yield shlex.join([*run, "35", *focus])


def plan(selected):
    unit = {Path(t).stem for item in selected for t in item["tests"]
            if t.startswith("android/app/src/test/") and t.endswith("Test.kt")}
    full, groups, classes = device_filters(selected)
    checks = []
    if full:
        checks = EMULATOR["select_cases"]([])
    elif groups or classes:
        checks = EMULATOR["select_cases"](classes, groups=groups)
    if not checks and not unit:
        raise ValueError("No Android checks declared for this selection")
    build = ["./gradlew"]
    if unit or full:
        build.append(":app:testDebugUnitTest")
        if not full:
            for name in sorted(unit):
                build.extend(["--tests", f"{EMULATOR['PACKAGE']}.{name}"])
    if checks:
        build.extend([":app:assembleDebug", ":app:assembleDebugAndroidTest"])
    commands = ["SUZAKU_ANDROID_ABIS=x86_64 " + shlex.join(build)]
    if checks:
        check_width = any(item["id"] == "android_choice" for item in selected)
        commands.extend(emulator_commands(full, groups, classes, checks, check_width))
    return commands, len(checks)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--changed", action="store_true",
                        help="use staged, unstaged and non-ignored new files under android/app/src")
    parser.add_argument("files", nargs="*", help="source paths or unique Android filenames")
    args = parser.parse_args(argv)
    if args.changed == bool(args.files):
        parser.error("Choose either --changed or one or more Android files.")
    try:
        paths = changed_sources() if args.changed else [
            source_path(item).relative_to(ROOT).as_posix() for item in args.files]
        data = TENSOR["load_tensor"](ROOT / "docs/functional-tensor.json")
        report, digest = TENSOR["impact_report"](data, ROOT, paths)
        selected = owners(report)
        commands, count = plan(selected)
        if args.changed:
            print(f"Git · {len(report['query'])} changed paths under android/app/src")
        else:
            print("Files", *report["query"])
        print("First-pass owners", *(item["id"] for item in selected))
        print("Direct contracts", *([edge["id"] for edge in report["contracts"]] or ["–"]))
        print("Downstream review", *(report["dependent_ids"] or ["–"]))
        print(f"From android/ · {count} device cases · full acceptance still required")
        print(*commands, sep="\n", flush=True)
        TENSOR["require_digest"](data["snapshot"], digest)
        return 0
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as exc:
        print(f"android-checks: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
