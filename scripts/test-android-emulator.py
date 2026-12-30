#!/usr/bin/env python3
"""Exercise the disposable test runner with fake SDK files. No adb or emulator."""
from contextlib import redirect_stderr, redirect_stdout
import importlib.util
from io import StringIO
from pathlib import Path
import shlex
import signal
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, call, patch
from zipfile import ZipFile


SPEC = importlib.util.spec_from_file_location("emulator", Path(__file__).with_name("android-emulator.py"))
EMU = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(EMU)

PLAN_SPEC = importlib.util.spec_from_file_location("checks", Path(__file__).with_name("android-checks.py"))
CHECKS = importlib.util.module_from_spec(PLAN_SPEC)
PLAN_SPEC.loader.exec_module(CHECKS)


class PlanTests(unittest.TestCase):
    def test_only_unique_filenames_or_exact_sources(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            for folder in ("one", "two"):
                (root / folder).mkdir()
                (root / folder / "strings.xml").touch()
            target = root / "one" / "strings.xml"
            self.assertEqual(CHECKS.source_path(str(target), root), target.resolve())
            for name in ("strings.xml", "missing.kt", "*.xml", str(root), __file__):
                with self.subTest(name=name), self.assertRaises(ValueError):
                    CHECKS.source_path(name, root)

    def test_shared_path_cannot_be_hidden_by_another_files_narrower_owners(self):
        broad = dict(id="android", source_hits=["a", "b"], test_hits=[], tests=[])
        narrow = dict(id="write", source_hits=[], test_hits=["a"], tests=[])
        report = dict(implementations=[broad, narrow], query=["a"])
        self.assertEqual(CHECKS.owners(report), [narrow])
        report["query"].append("b")
        commands, size = CHECKS.plan(CHECKS.owners(report))
        self.assertEqual(size, len(EMU.select_cases([])))
        self.assertTrue(commands[1].endswith("--api 29 --night-mode"))
        self.assertTrue(commands[2].endswith("--api 35"))
        self.assertNotIn("--tests", commands[0])
        report["query"].append("unmapped")
        with self.assertRaisesRegex(ValueError, "No implementation"):
            CHECKS.owners(report)

    def test_planner_reuses_the_runner_and_reserves_the_system_theme_for_api_29(self):
        path = EMU.TEST_SOURCES.relative_to(EMU.ROOT)
        files = [str(path / name) for name in ("SuzakuImeTest.kt", "ImeAppearanceCases.kt", "ImeWritingCases.kt")]
        selected = [dict(id="changes", tests=files)]
        commands, count = CHECKS.plan(selected + selected)
        self.assertEqual(len(commands), 2)
        self.assertEqual(count, len(EMU.select_cases([], groups=["appearance", "writing"])))
        self.assertEqual(shlex.split(commands[1])[3:], [
            "--api", "29", "--night-mode", "--group", "appearance", "--group", "writing"])
        # A shared facade on its own cannot justify a subset.
        self.assertEqual(len(CHECKS.plan([dict(id="shared", tests=files[:1])])[0]), 3)
        with self.assertRaisesRegex(ValueError, "No Android checks"):
            CHECKS.plan([dict(id="other", tests=["tests/example.rs"])])

    def test_changed_combines_staged_worktree_and_untracked_edits(self):
        main = EMU.ROOT / "android/app/src/main/java" / EMU.PACKAGE.replace(".", "/")
        paths = [(main / name).relative_to(EMU.ROOT).as_posix() for name in
                 ["WritingReturn.kt", "WritingDraft.kt", "SuzakuViewUpdates.kt"]]
        status = "".join(f"{code} {path}\0" for code, path in zip(["M ", " M", "??"], paths)).encode()
        with (patch.object(CHECKS.subprocess, "check_output", return_value=status) as git,
              redirect_stdout(StringIO()) as output):
            self.assertEqual(CHECKS.main(["--changed"]), 0)
            git.assert_called_once()
            self.assertEqual(git.call_args.kwargs["cwd"], EMU.ROOT)
            self.assertEqual(git.call_args.args[0], [
                "git", "--no-optional-locks", "status", "--porcelain=v1", "-z",
                "--no-renames", "--untracked-files=all", "--", "android/app/src"])
        with redirect_stdout(StringIO()) as explicit:
            self.assertEqual(CHECKS.main([str(EMU.ROOT / path) for path in paths]), 0)
        self.assertEqual(output.getvalue().splitlines()[1:], explicit.getvalue().splitlines()[1:])
        self.assertIn("--api 29 --night-mode", output.getvalue())
        self.assertIn("--api 35", output.getvalue())

    def test_changed_never_prints_a_partial_plan_after_git_or_path_errors(self):
        path = "android/app/src/main/java/" + EMU.PACKAGE.replace(".", "/") + "/WritingReturn.kt"
        valid = f"MM {path}\0".encode()
        for status in (b"", valid + b" D android/app/src/retired.kt\0",
                       valid + b"UU android/app/src/conflict.kt\0", valid + b"?? untracked outside.kt\0",
                       valid[:-1], subprocess.CalledProcessError(128, "git")):
            with (self.subTest(status=status),
                  patch.object(CHECKS.subprocess, "check_output", side_effect=[status]),
                  redirect_stdout(StringIO()) as commands, redirect_stderr(StringIO()) as error):
                self.assertEqual(CHECKS.main(["--changed"]), 1)
                self.assertFalse(commands.getvalue())
                self.assertIn("android-checks", error.getvalue())
        with patch.object(CHECKS.subprocess, "check_output") as git, redirect_stderr(StringIO()):
            for args in ([], ["--changed", "WritingReturn.kt"]):
                with self.assertRaises(SystemExit) as failure:
                    CHECKS.main(args)
                self.assertEqual(failure.exception.code, 2)
            git.assert_not_called()

    def parsed_profiles(self, commands):
        """Let the runner validate each command, stopping before device access."""
        profiles = []
        for command in commands:
            with (patch("sys.argv", shlex.split(command)[2:]), patch.object(EMU, "run") as launch,
                  patch("subprocess.Popen", side_effect=AssertionError("parsing ran a process"))):
                EMU.main()
                launch.assert_called_once()
                profiles.append(launch.call_args.args[1:5])  # API, night mode, font scale, cases
        return profiles

    def test_restart_checks_both_apis_without_repeating_unrelated_cases(self):
        root = EMU.TEST_SOURCES.relative_to(EMU.ROOT)
        for extra in ([], ["Appearance"], ["WriteBack"], ["Appearance", "WriteBack"]):
            with self.subTest(extra=extra):
                names = ["Restart", "Writing", *extra]
                files = [str(root / f"Ime{name}Cases.kt") for name in names]
                files.append(str(root / "AssistantBridgeTest.kt"))
                commands, count = CHECKS.plan([dict(id="mixed", tests=files)])
                theme, writes = "Appearance" in extra, "WriteBack" in extra
                primary = EMU.select_cases(["AssistantBridgeTest#"], groups=[name.lower() for name in names])
                repeated = EMU.select_cases([], groups=["restart", "writeback", "writing"] if writes else ["restart"])
                self.assertEqual(count, len(primary))
                self.assertEqual(self.parsed_profiles(commands[1:]), [
                    (29, theme, "2.0" if writes else None, primary if theme else repeated),
                    (35, False, None, repeated if theme else primary),
                ])

    def test_writing_target_requires_selection_reports_and_both_mobile_layouts(self):
        output = StringIO()
        with patch("subprocess.Popen", side_effect=AssertionError("planning ran a process")), \
                redirect_stdout(output):
            self.assertEqual(CHECKS.main(["WritingTarget.kt"]), 0)
        plan = output.getvalue()
        self.assertIn("android_write", plan)
        self.assertIn("R27", plan)
        self.assertIn("R40", plan)
        self.assertIn("--tests dev.suzaku.android.ime.SuzakuNextWordTest", plan)
        narrow, wide = (line for line in plan.splitlines() if "--api " in line)
        self.assertNotIn("--night-mode", narrow)
        self.assertEqual(shlex.split(narrow)[3:], [
            "--api", "29", "--font-scale", "2.0", "--group", "writeback", "--group", "writing"])
        self.assertEqual(self.parsed_profiles([narrow, wide]), [
            (29, False, "2.0", EMU.select_cases([], groups=["writeback", "writing"])),
            (35, False, None, EMU.select_cases(["AssistantBridgeTest#"], groups=["language", "writeback", "writing"])),
        ])
        cases = EMU.select_cases([], groups=["writeback"])
        self.assertIn("SuzakuImeTest#writingReportKeepsTheNextEditAfterReplacingAReversedSelection", cases)
        self.assertIn("SuzakuImeTest#writingReportCannotAbsorbAChangedPositionInTheSpelling", cases)

    def test_mixed_writeback_plan_keeps_android_10_theme_off_android_15(self):
        names = ["ImeWriteBackCases.kt", "ImeAppearanceCases.kt", "ImeWritingCases.kt"]
        files = [str(EMU.TEST_SOURCES.relative_to(EMU.ROOT) / n) for n in names]
        commands, count = CHECKS.plan([dict(id="mixed", tests=files)])
        self.assertEqual(count, len(EMU.select_cases([], groups=["writeback", "appearance", "writing"])))
        self.assertEqual(len(commands), 3)
        self.assertTrue(commands[1].endswith(
            "--api 29 --night-mode --font-scale 2.0 --group appearance --group writeback --group writing"))
        self.assertTrue(commands[2].endswith("--api 35 --group writeback --group writing"))

    def test_candidate_width_uses_both_narrow_groups_without_a_theme_change(self):
        data = CHECKS.TENSOR["load_tensor"](CHECKS.ROOT / "docs/functional-tensor.json")
        source = CHECKS.source_path("SmartChoiceLayout.kt").relative_to(CHECKS.ROOT).as_posix()
        owners = CHECKS.owners(CHECKS.TENSOR["impact"](data, [source]))
        commands, count = CHECKS.plan(owners)
        small, large = self.parsed_profiles(commands[1:])
        self.assertEqual(small, (29, False, "2.0",
                                 EMU.select_cases([], groups=["candidate", "overlap", "writeback"])))
        self.assertEqual(large[:3], (35, False, None))
        self.assertEqual(len(large[3]), count)
        self.assertTrue(set(small[3]).issubset(large[3]))

    def test_shared_edit_keeps_the_large_text_checks_for_writing_and_candidate_width(self):
        data = CHECKS.TENSOR["load_tensor"](CHECKS.ROOT / "docs/functional-tensor.json")

        def planned(*names):
            paths = [CHECKS.source_path(name).relative_to(CHECKS.ROOT).as_posix() for name in names]
            return CHECKS.plan(CHECKS.owners(CHECKS.TENSOR["impact"](data, paths)))

        shared = "SuzakuViewUpdates.kt"
        standard, count = planned(shared)
        self.assertEqual(count, len(EMU.select_cases([])))
        self.assertNotIn("--tests", standard[0])
        self.assertEqual(self.parsed_profiles(standard[1:]), [(29, True, None, None), (35, False, None, None)])
        self.assertEqual(planned(shared, "ImeRestartCases.kt"), (standard, count))
        for names, groups in [
            ((shared, "WritingTarget.kt"), ["writeback", "writing"]),
            (("WritingTarget.kt", "ImeRestartCases.kt", shared), ["writeback", "writing"]),
            ((shared, "CandidateSizing.kt"), ["candidate", "overlap", "writeback"]),
            (("SuzakuCandidateRow.kt", shared), ["candidate", "overlap", "writeback", "writing"]),
        ]:
            with self.subTest(names=names):
                commands, actual = planned(*names)
                self.assertEqual(actual, count)
                self.assertEqual(commands[:-1], standard)
                self.assertEqual(self.parsed_profiles(commands[-1:]), [
                    (29, False, "2.0", EMU.select_cases([], groups=groups)),
                ])

    def test_source_to_first_pass_no_sdk_and_no_stale_success(self):
        source = "WritingReturn.kt"
        with patch("subprocess.Popen", side_effect=AssertionError("planning ran a process")):
            output = StringIO()
            with redirect_stdout(output):
                self.assertEqual(CHECKS.main([source]), 0)
            commands = output.getvalue()
            self.assertIn("android_write", commands)
            self.assertIn("Direct contracts R27", commands)
            self.assertIn("--tests dev.suzaku.android.ime.WritingDraftTest", commands)
            self.assertIn("--api 35", commands)
            self.assertIn("--group writing", commands)
            self.assertIn("AssistantBridgeTest#", commands)
            changed = CHECKS.TENSOR["load_tensor"](EMU.ROOT / "docs/functional-tensor.json")
            changed["snapshot"]["source_sha256"] = "0" * 64
            output, error = StringIO(), StringIO()
            with patch.dict(CHECKS.TENSOR, load_tensor=lambda _: changed), \
                    redirect_stdout(output), redirect_stderr(error):
                self.assertEqual(CHECKS.main([source]), 1)
            self.assertIn("--group writing", output.getvalue())
            self.assertIn("digest drift", error.getvalue())


class RunnerTests(unittest.TestCase):
    def test_catalog_matches_only_junit_entry_points_and_validates_every_filter(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            source = root / "TinyTest.kt"
            source.write_text("class TinyTest {\n    @Test\n    fun first() {}\n"
                              "    @Test fun second() {}\n    fun helper() {}\n}\n")
            self.assertEqual(EMU.select_cases([], root), ["TinyTest#first", "TinyTest#second"])
            self.assertEqual(EMU.select_cases(["#sec", "SECOND"], root), ["TinyTest#second"])
            for query in ("helper", "missing", "", ".*", "first; echo"):
                with self.subTest(query=query), self.assertRaisesRegex(RuntimeError, "No Android tests"):
                    EMU.select_cases(["first", query], root)
            source.write_text(source.read_text().replace("second()", "first()"))
            with self.assertRaisesRegex(RuntimeError, "Cannot identify"):
                EMU.select_cases([], root)

    def test_list_and_unsatisfied_focus_never_start_a_guest(self):
        with patch.object(EMU, "run") as launch:
            with (patch("sys.argv", ["runner", "--list", "--focus", "collapsedBubbleDrag"]),
                  patch("sys.stdout", new_callable=StringIO) as output):
                EMU.main()
                self.assertEqual(output.getvalue().splitlines(),
                                 ["SuzakuImeTest#collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft"])
            for flags in ([], ["--api", "35", "--repeat", "2"],
                          ["--api", "29", "--short-window"],
                          ["--api", "29", "--app-locale", "zh-CN"],
                          ["--api", "35", "--app-locale", "missing"],
                          ["--api", "35", "--focus", "clipboard", "--repeat", "0"],
                          ["--api", "35", "--focus", "systemLightDarkTransitions"],
                          ["--api", "29", "--night-mode", "--focus", "clipboard"],
                          ["--api", "29", "--focus", "unmatched-test-name"]):
                with (self.subTest(flags=flags), patch("sys.argv", ["runner", *flags]),
                      patch("sys.stderr", new_callable=StringIO), self.assertRaises(SystemExit) as exit_code):
                    EMU.main()
                self.assertEqual(exit_code.exception.code, 2)
            launch.assert_not_called()

    def test_scenarios_keep_their_public_case_names_and_group_membership(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            suite = root / "SuzakuImeTest.kt"
            source = ("class SuzakuImeTest {\n    @Test fun quick() = ime.quick()\n"
                      "    @Test fun longDraft() =\n        ime.longDraft()\n}\n")
            suite.write_text(source)
            (root / "ImeTypingCases.kt").write_text("internal fun ImeTestSession.quick() {}\n")
            writing = root / "ImeWritingCases.kt"
            writing.write_text("internal fun ImeTestSession.longDraft() {}\n")
            self.assertEqual(EMU.select_cases([], root, ["writing"]), ["SuzakuImeTest#longDraft"])
            self.assertEqual(EMU.select_cases(["long"], root, ["typing", "writing"]),
                             ["SuzakuImeTest#longDraft", "SuzakuImeTest#quick"])
            with self.assertRaisesRegex(RuntimeError, "Unknown scenario"):
                EMU.select_cases(["long"], root, ["typing", "typo"])
            suite.write_text(source.replace("ime.longDraft()", "ime.quick()"))
            with self.assertRaisesRegex(RuntimeError, "own scenario"):
                EMU.select_cases([], root)
            suite.write_text(source)
            writing.write_text("internal fun ImeTestSession.other() {}\n")
            with self.assertRaisesRegex(RuntimeError, "disagree"):
                EMU.select_cases([], root)
            writing.write_text("internal fun ImeTestSession.quick() {}\n")
            with self.assertRaisesRegex(RuntimeError, "duplicated"):
                EMU.select_cases([], root)

    def test_focused_run_requires_every_requested_class_and_method_to_pass(self):
        def case(name, index, end="0"):
            fields = (f"INSTRUMENTATION_STATUS: class={EMU.PACKAGE}.TinyTest\n"
                      f"INSTRUMENTATION_STATUS: current={index}\nINSTRUMENTATION_STATUS: numtests=2\n"
                      f"INSTRUMENTATION_STATUS: test={name}\n")
            return fields + "INSTRUMENTATION_STATUS_CODE: 1\n" + fields + f"INSTRUMENTATION_STATUS_CODE: {end}\n"

        ending = "OK (2 tests)\nINSTRUMENTATION_CODE: -1\n"
        receipt = case("first", 1) + case("second", 2) + ending
        expected = ["TinyTest#second", "TinyTest#first"]
        self.assertEqual(EMU.results(receipt, expected), (2, 0))
        position = "INSTRUMENTATION_STATUS: current="
        total = "INSTRUMENTATION_STATUS: numtests=2\n"
        for error, invalid in {
            "every position missing": receipt.replace(position, "unused="),
            "two positions on one event": receipt.replace(position, position + "2\n" + position, 1),
            "one count missing": receipt.replace(total, "", 1),
        }.items():
            with self.subTest(error=error), self.assertRaisesRegex(RuntimeError, "case metadata"):
                EMU.results(invalid, expected)
        for invalid in (receipt.replace("second", "other"), receipt.replace("TinyTest", "OtherTest"),
                        case("first", 1) + case("second", 2, "-4") + ending):
            with self.assertRaisesRegex(RuntimeError, "Run mismatch"):
                EMU.results(invalid, expected)
        skipped = case("first", 1) + case("second", 2, "-4") + ending
        with self.assertRaisesRegex(RuntimeError, "Run mismatch"):
            EMU.results(skipped, expected, allow_theme_skip=True)
        theme = skipped.replace("TinyTest", "SuzakuImeTest").replace("second", EMU.THEME_CASE.split("#")[1])
        names = ["SuzakuImeTest#first", EMU.THEME_CASE]
        with self.assertRaisesRegex(RuntimeError, "Run mismatch"):
            EMU.results(theme, names)
        self.assertEqual(EMU.results(theme, names, allow_theme_skip=True), (1, 1))

    def test_focused_repetition_stops_on_the_first_failure_and_keeps_the_device_guard(self):
        process = Mock()
        process.poll.return_value = None
        serial = ["adb", "-s", "emulator-5586"]
        assignment = f"{EMU.PACKAGE}.TinyTest#first"
        executions = []

        def respond(cmd, **_):
            self.assertEqual(cmd[:3], serial)
            if "instrument" in cmd:
                self.assertEqual(cmd[-4:], ["-e", "class", assignment, EMU.RUNNER])
                executions.append(cmd)
                return "report"
            if "install" in cmd:
                return "Success"
            return {"sys.boot_completed": "1", "ro.kernel.qemu": "1", "ro.hardware": "ranchu",
                    "ro.build.version.sdk": "29", "name": "Suzaku29_trial\nOK", "-s": EMU.IME,
                    "default_input_method": EMU.IME}.get(cmd[-1], "")

        with (patch.object(EMU.subprocess, "check_output", side_effect=respond),
              patch.object(EMU, "results", side_effect=[(1, 0), RuntimeError("case failed")]),
              patch("sys.stdout", new_callable=StringIO) as output, self.assertRaisesRegex(RuntimeError, "case failed")):
            EMU.instrument(serial, 29, "Suzaku29_trial", process, False, cases=["TinyTest#first"], repeat=3)
        self.assertEqual(len(executions), 2)
        self.assertEqual(output.getvalue().count("1 passed"), 1)

    def test_new_profile_uses_only_its_own_data(self):
        for api, (tag, width, height, density, _) in EMU.PROFILES.items():
            with self.subTest(api=api), TemporaryDirectory() as folder:
                root = Path(folder)
                data = EMU.prepare(root, api)
                self.assertTrue(data.is_relative_to(root))
                config = dict(line.split("=", 1) for line in (data / "config.ini").read_text().splitlines())
                self.assertEqual(config["image.sysdir.1"], f"system-images/android-{api}/{tag}/x86_64/")
                self.assertEqual([int(config[f"hw.lcd.{p}"]) for p in ("width", "height", "density")],
                                 [width, height, density])
                self.assertEqual(config["AvdId"], root.name)

    def test_short_window_only_changes_the_focused_guest_height(self):
        with (patch.object(EMU, "run") as launch,
              patch("sys.argv", ["runner", "--api", "29", "--short-window", "--focus", "commandStripRetires"])):
            EMU.main()
            self.assertTrue(launch.call_args.kwargs["short_window"])
        for api, short in [(29, 520), (35, 1260)]:
            with self.subTest(api=api), TemporaryDirectory() as folder:
                def config(name, reduced):
                    root = Path(folder) / name
                    root.mkdir()
                    profile = EMU.prepare(root, api, short_window=reduced)
                    lines = (profile / "config.ini").read_text().splitlines()
                    return dict(line.split("=", 1) for line in lines if line.startswith("hw.lcd."))

                small = config("short", True)
                normal = config("standard", False)
                self.assertEqual(int(normal["hw.lcd.height"]), EMU.PROFILES[api][2])
                self.assertEqual(small, {**normal, "hw.lcd.height": str(short)})
        with self.assertRaisesRegex(ValueError, "focused check"):
            EMU.run(Path("unused"), 29, False, short_window=True)

    def test_keyboard_drawings_require_a_reported_name_and_matching_png_bounds(self):
        report = "INSTRUMENTATION_STATUS: imeFrame=voice-first 1x1 fontScale=2.0\n"
        pixel = bytes.fromhex("89504e470d0a1a0a0000000d4948445200000001000000010804000000b51c0c02"
                              "0000000b4944415478da6364f80f00010501012718e3660000000049454e44ae426082")
        read = Mock(return_value=pixel)
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            with self.assertRaisesRegex(RuntimeError, "Repeated keyboard frame name: voice-first"):
                EMU.save_keyboard_frames(root / "duplicate", report * 2, read)
            for broken in ("", report.replace("voice-first", "../host"),
                           report.replace("voice-first", "x;exit"), report.replace("1x1", "0x1")):
                with self.subTest(report=broken), self.assertRaises(RuntimeError):
                    EMU.save_keyboard_frames(root / "bad", broken, read)
            with self.assertRaisesRegex(RuntimeError, "font scale"):
                EMU.save_keyboard_frames(root / "bad", report, read, "1.5")
            read.assert_not_called()
            for i, broken in enumerate((b"", pixel[:-1], b"error" + pixel, pixel.replace(b"IHDR", b"XXXX"))):
                with self.subTest(case=i), self.assertRaisesRegex(RuntimeError, "PNG"):
                    EMU.save_keyboard_frames(root / f"broken{i}", report, Mock(return_value=broken))
            with self.assertRaisesRegex(RuntimeError, "PNG"):
                EMU.save_keyboard_frames(root / "resized", report.replace("1x1", "1x2"), read)
            folder = root / "good"
            self.assertEqual(EMU.save_keyboard_frames(folder, "unrelated\n" + report, read, "2.0"), 1)
            self.assertEqual((folder / "voice-first.png").read_bytes(), pixel)
            self.assertEqual((folder / "frames.txt").read_text(), "voice-first 1x1 fontScale=2.0\n")
            self.assertEqual(read.call_args.args, ("exec-out", "run-as", EMU.PACKAGE, "head", "-c",
                                                    str(16 * 1024 * 1024 + 1), "files/voice-first.png"))
            self.assertTrue(read.call_args.kwargs["binary"])
            with self.assertRaises(FileExistsError):
                EMU.save_keyboard_frames(folder, report, read)

    def test_frame_collection_waits_for_success_and_rechecks_the_guest(self):
        process = Mock()
        process.poll.return_value = None
        serial = ["adb", "-s", "emulator-5584"]
        name = "Suzaku35_trial"
        frames = "INSTRUMENTATION_STATUS: imeFrame=letters 4x2 fontScale=1.5\n"
        actions = []

        def respond(cmd, **_):
            self.assertEqual(cmd[:3], serial)
            actions.append(cmd[3:])
            if "instrument" in cmd:
                self.assertIn("capture", cmd)
                return frames
            if "install" in cmd:
                return "Success"
            if "get-app-locales" in cmd:
                return f"Locales for {EMU.PACKAGE} are [zh-CN]"
            if "name" in cmd and any("instrument" in action for action in actions):
                return "different\nOK"
            return {"sys.boot_completed": "1", "ro.kernel.qemu": "1", "ro.hardware": "ranchu",
                    "ro.build.version.sdk": "35", "name": name + "\nOK", "-s": EMU.IME,
                    "default_input_method": EMU.IME}.get(cmd[-1], "")

        with (TemporaryDirectory() as tmp, patch("sys.stdout", new_callable=StringIO),
              patch.object(EMU.subprocess, "check_output", side_effect=respond),
              patch.object(EMU, "results", side_effect=[RuntimeError("incomplete"), (1, 0)])):
            for message in ("incomplete", "Unexpected emulator"):
                actions.clear()
                with self.assertRaisesRegex(RuntimeError, message):
                    EMU.instrument(serial, 35, name, process, False, cases=["TinyTest#first"],
                                   frame_dir=Path(tmp), app_locale="zh-CN")
                self.assertIn(["shell", "cmd", "locale", "set-app-locales", EMU.PACKAGE,
                               "--user", "0", "--locales", "zh-CN"], actions)
                self.assertFalse(any("exec-out" in action for action in actions))
                self.assertFalse(list(Path(tmp).rglob("*.png")))
                if message == "incomplete":
                    self.assertEqual(list(Path(tmp).iterdir()), [])

    def fake_sdk(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        for name in ("emulator/emulator", "platform-tools/adb",
                     "system-images/android-29/google_apis/x86_64/system.img", "test.apk"):
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        with ZipFile(root / "debug.apk", "w") as apk:
            apk.writestr("lib/x86_64/libsuzaku_map.so", b"fixture")
        for attr, value in (("ROOT", root), ("APP", root / "debug.apk"), ("TEST", root / "test.apk")):
            change = patch.object(EMU, attr, value)
            change.start()
            self.addCleanup(change.stop)
        return root

    def test_a_busy_port_even_offline_does_not_start_a_guest(self):
        root = self.fake_sdk()
        with (patch.object(EMU.subprocess, "check_output", return_value="emulator-5586\toffline\n") as adb,
              patch.object(EMU.subprocess, "Popen") as launch):
            with self.assertRaisesRegex(RuntimeError, "already exists"):
                EMU.run(root, 29, False)
            self.assertEqual(adb.call_count, 1)
            self.assertEqual(adb.call_args.args[0][-1], "devices")
            launch.assert_not_called()

    def test_return_waits_for_own_adb_entry_to_disappear_even_after_cancellation(self):
        root = self.fake_sdk()
        other = "emulator-55860\tdevice\n"
        for cancelled in (False, True):
            with (self.subTest(cancelled=cancelled),
                  patch.object(EMU.subprocess, "check_output") as listing,
                  patch.object(EMU.subprocess, "Popen") as launch,
                  patch.object(EMU, "instrument") as instrument,
                  patch.object(EMU.time, "sleep") as wait):
                process = launch.return_value
                process.poll.return_value = None
                replies = iter([other, other + "emulator-5586\toffline\n", other])

                def devices(command, **kwargs):
                    self.assertEqual(command, [root / "platform-tools/adb", "devices"])
                    if listing.call_count > 1:
                        process.wait.assert_called_once_with(timeout=20)
                        self.assertTrue(0 < kwargs["timeout"] <= 2)
                    return next(replies)

                listing.side_effect = devices
                if cancelled:
                    instrument.side_effect = SystemExit(143)
                    with self.assertRaises(SystemExit) as stopped:
                        EMU.run(root, 29, False)
                    self.assertEqual(stopped.exception.code, 143)
                else:
                    EMU.run(root, 29, False)
                self.assertEqual(listing.call_count, 3)
                instrument.assert_called_once()
                wait.assert_called_once()
                self.assertEqual(list((root / "target").iterdir()), [])

    def test_adb_shutdown_timeout_blocks_drawings_and_preserves_a_test_failure(self):
        root = self.fake_sdk()
        for failed in (False, True):
            with (self.subTest(failed=failed),
                  patch.object(EMU.subprocess, "check_output", side_effect=["", "emulator-5586\toffline\n"]),
                  patch.object(EMU.subprocess, "Popen"),
                  patch.object(EMU, "instrument") as instrument,
                  patch.object(EMU.time, "monotonic", side_effect=[0, 0, 3]),
                  patch.object(EMU.time, "sleep"),
                  redirect_stderr(StringIO()) as warnings):
                if failed:
                    instrument.side_effect = RuntimeError("test failed")
                with self.assertRaisesRegex(RuntimeError, "test failed" if failed else "still lists emulator-5586"):
                    EMU.run(root, 29, False, save_frames=True)
                if failed:
                    self.assertIn("still lists emulator-5586", warnings.getvalue())
                self.assertEqual(list((root / "target").iterdir()), [])

    def test_termination_reaps_only_the_owned_guest_without_publishing_partial_drawings(self):
        root = self.fake_sdk()
        other = root / "target/Suzaku29_other"
        other.mkdir(parents=True)

        def interrupt(*args, frame_dir, **kwargs):
            (frame_dir / "incomplete.png").touch()
            # Exercise the installed callback without signalling any real process.
            self.assertEqual(install.call_count, 1)
            signum, handler = install.call_args.args
            self.assertEqual(signum, signal.SIGTERM)
            self.assertTrue(callable(handler))
            handler(signal.SIGTERM, None)

        with (patch.object(EMU.subprocess, "check_output", return_value=""),
              patch.object(EMU.subprocess, "Popen") as launch,
              patch.object(signal, "getsignal", return_value=signal.SIG_DFL),
              patch.object(signal, "signal", return_value=signal.SIG_DFL) as install,
              patch.object(EMU, "instrument", side_effect=interrupt)):
            process = launch.return_value
            process.poll.return_value = None
            with self.assertRaises(SystemExit) as stopped:
                EMU.run(root, 29, False, save_frames=True)
            self.assertEqual(stopped.exception.code, 128 + signal.SIGTERM)
            process.terminate.assert_called_once_with()
            process.wait.assert_called_once_with(timeout=20)
            process.kill.assert_not_called()
            self.assertEqual(install.call_count, 2)
            self.assertEqual(install.call_args.args, (signal.SIGTERM, signal.SIG_DFL))
            self.assertEqual(list((root / "target").iterdir()), [other])

    def test_termination_before_launch_returns_cannot_orphan_the_child(self):
        root = self.fake_sdk()
        child = Mock()
        child.poll.return_value = None
        with (patch.object(EMU.subprocess, "check_output", return_value="") as devices,
              patch.object(EMU.subprocess, "Popen") as launch,
              patch.object(signal, "getsignal", return_value=signal.SIG_DFL),
              patch.object(signal, "signal", return_value=signal.SIG_DFL) as install,
              patch.object(EMU, "instrument") as instrument):
            def started(*args, **kwargs):
                # The OS has started a child, but Popen has not returned its handle.
                install.call_args.args[1](signal.SIGTERM, None)
                return child

            launch.side_effect = started
            child.wait.side_effect = lambda **_: self.assertTrue(any((root / "target").glob("Suzaku29_*")))
            with self.assertRaises(SystemExit) as stopped:
                EMU.run(root, 29, False, save_frames=True)
            self.assertEqual(stopped.exception.code, 143)
            instrument.assert_not_called()
            child.terminate.assert_called_once_with()
            child.wait.assert_called_once_with(timeout=20)
            self.assertEqual(devices.call_count, 2)
            self.assertEqual(list((root / "target").iterdir()), [])

    def test_termination_during_shutdown_waits_for_the_guest_before_removing_its_disk(self):
        root = self.fake_sdk()
        for already_cancelled in (False, True):
            with (self.subTest(already_cancelled=already_cancelled),
                  patch.object(EMU.subprocess, "check_output", return_value=""),
                  patch.object(EMU.subprocess, "Popen") as launch,
                  patch.object(signal, "getsignal", return_value=signal.SIG_DFL),
                  patch.object(signal, "signal", return_value=signal.SIG_DFL) as install,
                  patch.object(EMU, "instrument") as instrument):
                def cancel(*args, **kwargs):
                    install.call_args.args[1](signal.SIGTERM, None)

                if already_cancelled:
                    instrument.side_effect = cancel
                process = launch.return_value
                process.poll.return_value = None
                process.terminate.side_effect = cancel
                process.wait.side_effect = lambda **_: self.assertTrue(any((root / "target").glob("Suzaku29_*")))
                with self.assertRaises(SystemExit) as stopped:
                    EMU.run(root, 29, False, save_frames=True)
                self.assertEqual(stopped.exception.code, 143)
                process.terminate.assert_called_once_with()
                process.wait.assert_called_once_with(timeout=20)
                process.kill.assert_not_called()
                self.assertEqual(list((root / "target").iterdir()), [])

    def test_guest_cleanup_respects_existing_signal_handlers(self):
        root = self.fake_sdk()
        with (patch.object(signal, "getsignal", return_value=Mock()),
              patch.object(signal, "signal") as install,
              patch.object(EMU.subprocess, "check_output", return_value=""),
              patch.object(EMU.subprocess, "Popen") as launch,
              patch.object(EMU, "instrument") as instrument):
            child = launch.return_value
            child.poll.return_value = None
            EMU.run(root, 29, False)
            install.assert_not_called()
            instrument.assert_called_once()
            child.terminate.assert_called_once_with()
            child.wait.assert_called_once_with(timeout=20)
            self.assertEqual(list((root / "target").iterdir()), [])

    def test_only_a_guest_that_exceeds_the_shutdown_deadline_is_killed(self):
        process = Mock()
        process.poll.return_value = 0
        EMU.reap_guest(process)
        self.assertEqual(process.method_calls, [call.poll()])

        process.reset_mock()
        process.poll.return_value = None
        process.wait.side_effect = [subprocess.TimeoutExpired("emulator", 20), -9]
        EMU.reap_guest(process)
        self.assertEqual(process.method_calls, [
            call.poll(), call.terminate(), call.wait(timeout=20), call.kill(), call.wait()])

    def test_no_fallback_to_another_device(self):
        good = ["Suzaku29_trial\nOK", "1", "ranchu", "29"]
        EMU.verify_guest("Suzaku29_trial", 29, *good)
        for index, value in enumerate(("another\nOK", "0", "unknown", "35")):
            with self.subTest(index=index), self.assertRaises(RuntimeError):
                bad = good.copy()
                bad[index] = value
                EMU.verify_guest("Suzaku29_trial", 29, *bad)

    def test_guest_is_rechecked_between_commands(self):
        process = Mock()
        process.poll.return_value = None
        boot = ["1", "Suzaku29_trial\nOK", "1", "ranchu", "29"]
        replaced = ["another\nOK", "1", "ranchu", "29"]
        with patch.object(EMU.subprocess, "check_output", side_effect=[*boot, "", *replaced]) as adb:
            with self.assertRaisesRegex(RuntimeError, "Unexpected emulator"):
                EMU.instrument(["adb", "-s", "emulator-5586"], 29, "Suzaku29_trial", process, False)
            commands = [call.args[0][3:] for call in adb.call_args_list]
            self.assertIn(["shell", "input", "keyevent", "KEYCODE_WAKEUP"], commands)
            self.assertNotIn(["shell", "wm", "dismiss-keyguard"], commands)

    def test_instrumentation_separates_metrics_and_skips_from_passes(self):
        report = ("INSTRUMENTATION_STATUS: numtests=2\n"
                  "INSTRUMENTATION_STATUS: test=first\nINSTRUMENTATION_STATUS_CODE: 1\n"
                  "INSTRUMENTATION_STATUS: stream=timing\nINSTRUMENTATION_STATUS_CODE: 0\n"
                  "INSTRUMENTATION_STATUS: test=first\nINSTRUMENTATION_STATUS_CODE: 0\n"
                  "INSTRUMENTATION_STATUS: test=night\nINSTRUMENTATION_STATUS_CODE: -4\n"
                  "INSTRUMENTATION_RESULT: stream=\nOK (2 tests)\nINSTRUMENTATION_CODE: -1\n")
        self.assertEqual(EMU.results(report), (1, 1))
        ignored = report.replace("-4", "-3").replace("2 tests", "1 test")
        self.assertEqual(EMU.results(ignored), (1, 1))
        for invalid in (report.replace("2 tests", "3 tests"), report.replace("numtests=2", "numtests=3"),
                        report.replace("-4", "-2"),
                        report.replace("test=first", "stream=note"), report.split("INSTRUMENTATION_CODE:")[0],
                        "OK (0 tests)\nINSTRUMENTATION_CODE: -1\n"):
            with self.assertRaises(RuntimeError):
                EMU.results(invalid)

    def test_a_long_run_keeps_the_first_failure_in_the_diagnostic(self):
        report = ("INSTRUMENTATION_STATUS: test=broken\nINSTRUMENTATION_STATUS: stack=first cause\n"
                  "INSTRUMENTATION_STATUS_CODE: -2\n" + "." * 4000 + "\nFAILURES!!!\n"
                  "INSTRUMENTATION_CODE: -1\n")
        with self.assertRaisesRegex(RuntimeError, "first cause"):
            EMU.results(report)

    def test_interrupted_pass_reports_only_known_cases_and_never_replays(self):
        def event(method, code):
            return (f"INSTRUMENTATION_STATUS: class={EMU.PACKAGE}.TinyTest\r\n"
                    "INSTRUMENTATION_STATUS: stream=private test data\r\n"
                    f"INSTRUMENTATION_STATUS: test={method}\r\n"
                    f"INSTRUMENTATION_STATUS_CODE: {code}\r\n")

        expected = ["TinyTest#first", "TinyTest#next"]
        raw = (event("first", 1) + event("first", -2) + event("unknown", -2) +
               event("next", 1) + "INSTRUMENTATION_STATUS: stream=truncated")
        args = ["shell", "am", "instrument"]
        cmd = ["adb", *args, EMU.RUNNER]
        for fault in (subprocess.TimeoutExpired(cmd, 1200, raw.encode() + b"\xe4"),
                      subprocess.CalledProcessError(1, cmd, raw)):
            checked = Mock(side_effect=fault)
            with self.subTest(fault=fault), self.assertRaises(RuntimeError) as failure:
                EMU.run_pass(checked, args, expected)
            checked.assert_called_once_with(*args, EMU.RUNNER, timeout=1200)
            message = str(failure.exception)
            self.assertIn("first failure TinyTest#first", message)
            self.assertIn("unfinished TinyTest#next", message)
            self.assertNotIn("private", message)
            self.assertNotIn("unknown", message)

    def test_exit_errors_are_fatal_even_after_a_complete_pass_or_during_identity_checks(self):
        output = "OK (1 test)\nINSTRUMENTATION_CODE: -1\n"
        failure = subprocess.CalledProcessError(9, ["adb", EMU.RUNNER], output)
        with self.assertRaisesRegex(RuntimeError, "exit 9"):
            EMU.run_pass(Mock(side_effect=failure), [], [])
        fault = subprocess.TimeoutExpired(["adb", "getprop"], 15)
        with self.assertRaises(subprocess.TimeoutExpired):
            EMU.run_pass(Mock(side_effect=fault), [], [])

    def test_teardown_does_not_hide_the_original_junit_location(self):
        report = ("INSTRUMENTATION_STATUS: test=picker\nINSTRUMENTATION_STATUS: stack=teardown failed\n"
                  "INSTRUMENTATION_STATUS_CODE: -2\nINSTRUMENTATION_RESULT: stream=\n"
                  f"1) picker({EMU.PACKAGE}.TinyTest)\njava.lang.AssertionError: sample text here\n"
                  f"\tat {EMU.PACKAGE}.Tiny.check(Tiny.kt:14)\n"
                  f"2) picker({EMU.PACKAGE}.TinyTest)\n\tat {EMU.PACKAGE}.Tiny.close(Tiny.kt:33)\n")
        with self.assertRaisesRegex(RuntimeError, r"TinyTest#picker.*Tiny.kt:14") as error:
            EMU.results(report)
        self.assertIn("teardown failed", str(error.exception))
        self.assertNotIn("sample text here", str(error.exception))
        self.assertNotIn("Tiny.kt:33", str(error.exception))

    def test_correct_totals_cannot_hide_a_missing_or_repeated_case(self):
        def event(class_name, index, code):
            return (f"INSTRUMENTATION_STATUS: class={class_name}\n"
                    f"INSTRUMENTATION_STATUS: current={index}\n"
                    "INSTRUMENTATION_STATUS: numtests=2\n"
                    "INSTRUMENTATION_STATUS: test=roundTrip\n"
                    f"INSTRUMENTATION_STATUS_CODE: {code}\n")

        ending = "OK (2 tests)\nINSTRUMENTATION_CODE: -1\n"
        first = event("Quick", 1, 1) + event("Quick", 1, 0)
        second = event("Writing", 2, 1) + event("Writing", 2, 0)
        self.assertEqual(EMU.results(first + second + ending), (2, 0))
        for incorrect in (second.replace("Writing", "Quick"), event("Writing", 2, 0),
                          second.replace("current=2", "current=1"),
                          second.replace("current=2", "current=3"),
                          second.replace("current=2", "current=1", 1),
                          second.replace("Writing", "Clipboard", 1),
                          event("Writing", 2, 1) + second,
                          second + event("Clipboard", 3, 1)):
            with self.subTest(events=incorrect), self.assertRaises(RuntimeError):
                EMU.results(first + incorrect + ending)

    def test_large_text_requires_the_requested_scale_on_the_disposable_guest(self):
        process = Mock()
        process.poll.return_value = None
        serial = ["adb", "-s", "emulator-5586"]
        for actual in ("1.0", "null"):
            with self.subTest(actual=actual):
                replies = {"sys.boot_completed": "1", "ro.kernel.qemu": "1", "ro.hardware": "ranchu",
                           "ro.build.version.sdk": "29", "name": "Suzaku29_trial\nOK", "font_scale": actual}
                with patch.object(EMU.subprocess, "check_output",
                                  side_effect=lambda cmd, **opts: replies.get(cmd[-1], "")) as adb:
                    with self.assertRaisesRegex(RuntimeError, "font scale"):
                        EMU.instrument(serial, 29, "Suzaku29_trial", process, False, "2.0")
                    commands = [call.args[0] for call in adb.call_args_list]
                    self.assertIn(serial + ["shell", "settings", "put", "system", "font_scale", "2.0"], commands)
                    self.assertIn(serial + ["shell", "settings", "get", "system", "font_scale"], commands)
                    self.assertFalse(any("install" in cmd or "instrument" in cmd for cmd in commands))


if __name__ == "__main__":
    unittest.main()
