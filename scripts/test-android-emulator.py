#!/usr/bin/env python3
"""Exercise the disposable test runner with fake SDK files. No adb or emulator."""
import importlib.util
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch
from zipfile import ZipFile


SPEC = importlib.util.spec_from_file_location("emulator", Path(__file__).with_name("android-emulator.py"))
EMU = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(EMU)


class RunnerTests(unittest.TestCase):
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

    def test_a_busy_port_even_offline_does_not_start_a_guest(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("emulator/emulator", "platform-tools/adb",
                         "system-images/android-29/google_apis/x86_64/system.img", "test.apk"):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.touch()
            with ZipFile(root / "debug.apk", "w") as apk:
                apk.writestr("lib/x86_64/libsuzaku_map.so", b"fixture")
            with (patch.object(EMU, "APP", root / "debug.apk"), patch.object(EMU, "TEST", root / "test.apk"),
                  patch.object(EMU.subprocess, "check_output", return_value="emulator-5586\toffline\n") as adb,
                  patch.object(EMU.subprocess, "Popen") as launch):
                with self.assertRaisesRegex(RuntimeError, "already exists"):
                    EMU.run(root, 29, False)
                self.assertEqual(adb.call_count, 1)
                self.assertEqual(adb.call_args.args[0][-1], "devices")
                launch.assert_not_called()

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


if __name__ == "__main__":
    unittest.main()
