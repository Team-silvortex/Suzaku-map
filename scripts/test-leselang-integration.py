#!/usr/bin/env python3
"""Real offline Suzaku CLI / official LeseLang worker-v4 interoperability.

Both executable paths are mandatory. Missing or incompatible workers fail; no
downloads, fallback evaluator, personal data, model, bus or desktop service is
used. Each invocation receives synthetic files in a private temporary directory.
The selected native executables are trusted code, not a security sandbox.
"""
import argparse
import hashlib
from itertools import product
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SOURCE_LIMIT = 16 * 1024
DRAFT_LIMIT = 1024
PROCESS_TIMEOUT_SECONDS = 15
OUTPUT_LIMIT = 256 * 1024
READ = "suzaku.read"
EDIT = "suzaku.edit"
LANGUAGE = "suzaku.language"
ALL_GRANTS = (READ, EDIT, LANGUAGE)
# Only this release trial pins a build. Runtime compatibility uses scalar v4.
PIN = json.loads(Path(__file__).with_name("leselang-worker.json").read_bytes())
WORKER_VERSION = f"leselang-agent-worker {PIN['project_version']}\n".encode("ascii")
ADOPT_SELECTED = {
    "name": "suzaku.candidates.adopt_selected", "parameters": {"revision": "integer"},
    "result": "integer", "capability": EDIT,
}
UNDO_ADOPTION = {
    "name": "suzaku.candidates.undo_adoption", "parameters": {"revision": "integer"},
    "result": "integer", "capability": EDIT,
}
# Freeze all four fields of the original declarations, not just their names.
# Additive discovery must not silently weaken an existing type or capability.
LEGACY_OPERATIONS = [
    {"name": "suzaku.revision", "parameters": {}, "result": "integer", "capability": READ},
    {"name": "suzaku.draft.read", "parameters": {}, "result": "string", "capability": READ},
    {"name": "suzaku.draft.replace", "parameters": {"text": "string", "revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.candidates.list", "parameters": {}, "result": "string_list", "capability": READ},
    {"name": "suzaku.candidates.select", "parameters": {"index": "integer", "revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.language.read", "parameters": {}, "result": "string", "capability": READ},
    {"name": "suzaku.language.set", "parameters": {"language": "string", "revision": "integer"},
     "result": "integer", "capability": LANGUAGE},
]
EXTENDED_OPERATIONS = [
    {"name": "suzaku.seed.read", "parameters": {}, "result": "string", "capability": READ},
    {"name": "suzaku.draft.append", "parameters": {"text": "string", "revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.draft.clear", "parameters": {"revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.draft.delete_last", "parameters": {"revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.candidates.count", "parameters": {}, "result": "integer", "capability": READ},
    {"name": "suzaku.candidates.selected", "parameters": {}, "result": "integer", "capability": READ},
    {"name": "suzaku.candidates.next", "parameters": {"revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.candidates.previous", "parameters": {"revision": "integer"},
     "result": "integer", "capability": EDIT},
    {"name": "suzaku.languages.list", "parameters": {}, "result": "string_list", "capability": READ},
    {"name": "suzaku.composition.mode", "parameters": {}, "result": "string", "capability": READ},
    {"name": "suzaku.prediction.status", "parameters": {}, "result": "string", "capability": READ},
]
METADATA_OPERATIONS = [
    {"name": "suzaku.candidates.kind", "parameters": {"index": "integer"},
     "result": "string", "capability": READ},
    {"name": "suzaku.candidates.source", "parameters": {"index": "integer"},
     "result": "string", "capability": READ},
    {"name": "suzaku.candidates.weight", "parameters": {"index": "integer"},
     "result": "integer", "capability": READ},
]
OBSERVATION_OPERATIONS = [
    {"name": "suzaku.candidates.list_at", "parameters": {"revision": "integer"},
     "result": "string_list", "capability": READ},
    {"name": "suzaku.candidates.kind_at", "parameters": {"index": "integer", "revision": "integer"},
     "result": "string", "capability": READ},
    {"name": "suzaku.candidates.source_at", "parameters": {"index": "integer", "revision": "integer"},
     "result": "string", "capability": READ},
    {"name": "suzaku.candidates.weight_at", "parameters": {"index": "integer", "revision": "integer"},
     "result": "integer", "capability": READ},
]
TOOL = None
WORKER = None


def executable(value):
    path = Path(value)
    if not path.is_absolute() or not path.is_file() or not os.access(path, os.X_OK):
        raise argparse.ArgumentTypeError("requires an existing absolute executable path")
    return path


class LeselangIntegrationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="suzaku-leselang-interop-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.environment = {
            "PATH": os.defpath,
            "HOME": str(self.root / "home"),
            "XDG_CONFIG_HOME": str(self.root / "config"),
            "XDG_DATA_HOME": str(self.root / "data"),
            "XDG_CACHE_HOME": str(self.root / "cache"),
            "XDG_RUNTIME_DIR": str(self.root / "runtime"),
            "TMPDIR": str(self.root / "tmp"),
            "TMP": str(self.root / "tmp"),
            "TEMP": str(self.root / "tmp"),
            "LANG": "C.UTF-8",
        }
        for key in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME",
                    "XDG_RUNTIME_DIR", "TMPDIR"):
            Path(self.environment[key]).mkdir(mode=0o700)
        # Windows process creation may need the OS directory; do not inherit
        # application settings, bus addresses, model credentials or keychains.
        for key in ("SYSTEMROOT", "WINDIR"):
            if key in os.environ:
                self.environment[key] = os.environ[key]

    def invoke(self, arguments):
        try:
            process = subprocess.run(
                [str(TOOL), "leselang", *arguments],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                cwd=self.root,
                env=self.environment,
                timeout=PROCESS_TIMEOUT_SECONDS,
                check=False,
            )
        except subprocess.TimeoutExpired:
            self.fail("CLI exceeded the fixed subprocess deadline")
        except OSError:
            self.fail("CLI executable could not be started")
        self.assertTrue(len(process.stdout) <= OUTPUT_LIMIT, "CLI stdout exceeded the test budget")
        self.assertTrue(len(process.stderr) <= OUTPUT_LIMIT, "CLI stderr exceeded the test budget")
        return process

    def execute(self, source, *, text="", language="en", grants=(), extra=()):
        path = self.root / "task.lese"
        path.write_bytes(source.encode("utf-8") if isinstance(source, str) else source)
        return self.invoke([
            "run", str(path), "--worker", str(WORKER), "--language", language,
            "--text", text,
            *(argument for grant in grants for argument in ("--allow", grant)),
            *extra,
        ])

    def object_json(self, payload):
        try:
            value = json.loads(payload.decode("utf-8"))
        except (UnicodeError, ValueError):
            self.fail("CLI did not return one valid UTF-8 JSON document")
        self.assertTrue(isinstance(value, dict), "CLI JSON report must be an object")
        return value

    def success(self, process, *, effects=None, revision=None):
        self.assertTrue(process.returncode == 0, "real CLI / worker execution failed")
        self.assertTrue(process.stderr == b"", "successful execution emitted unexpected diagnostics")
        report = self.object_json(process.stdout)
        self.assertTrue(report.get("schema_version") == 1, "unexpected report schema")
        self.assertTrue(report.get("kind") == "suzaku_leselang_run", "unexpected report kind")
        self.assertTrue(report.get("mode") == "isolated_local", "execution was not an isolated draft")
        self.assertTrue("committed_text" not in report, "external commit data must not be exposed")
        evaluator = report.get("evaluator", {})
        self.assertTrue(evaluator.get("kind") == "operation_task_run", "missing real evaluator report")
        self.assertTrue(evaluator.get("profile") == "lese.operations", "unexpected worker profile")
        self.assertTrue(report.get("effects") == evaluator.get("effects"), "effect counts disagree")
        if effects is not None:
            self.assertTrue(report.get("effects") == effects, "unexpected effect count")
        if revision is not None:
            self.assertTrue(report.get("revision") == str(revision), "unexpected revision")
        return report

    def rejected(self, process, *, code=None, markers=()):
        self.assertTrue(process.returncode != 0, "invalid or unauthorized run unexpectedly succeeded")
        self.assertTrue(process.stdout == b"", "rejected run published a draft or partial result")
        error = self.object_json(process.stderr)
        self.assertTrue(set(error) == {"ok", "error"}, "unexpected error envelope")
        self.assertTrue(error["ok"] is False, "error envelope was not marked failed")
        self.assertTrue(isinstance(error["error"], str) and bool(error["error"]),
                        "missing stable error description")
        if code is not None:
            self.assertTrue(error["error"] == code, "unexpected rejection reason")
        for marker in (*markers, str(self.root)):
            self.assertTrue(marker.encode("utf-8") not in process.stderr,
                            "diagnostics disclosed synthetic source, input or private file paths")
        return error

    def result(self, report, result_type, expected):
        result = report["evaluator"].get("result")
        self.assertTrue(isinstance(result, dict), "missing typed result")
        self.assertTrue(result.get("type") == result_type, "unexpected scalar type")
        self.assertTrue(result.get("value") == expected, "unexpected scalar result")

    def test_00_describe_preserves_legacy_eighteen_and_discovers_twenty_one_without_commit(self):
        process = self.invoke(["describe"])
        self.assertTrue(process.returncode == 0 and not process.stderr, "discovery failed")
        catalog = self.object_json(process.stdout)
        self.assertTrue(catalog.get("schema_version") == 1, "unexpected catalog schema")
        self.assertTrue(catalog.get("profile") == "lese.operations", "unexpected catalog profile")
        operations = catalog.get("operations", [])
        self.assertEqual(len(operations), 27)
        self.assertEqual(operations[:7], LEGACY_OPERATIONS, "original declarations changed")
        self.assertEqual(operations[:18], [*LEGACY_OPERATIONS, *EXTENDED_OPERATIONS],
                         "original eighteen declarations changed")
        self.assertEqual(operations[:21], [
            *LEGACY_OPERATIONS, *EXTENDED_OPERATIONS, *METADATA_OPERATIONS,
        ], "original twenty-one local declarations changed")
        self.assertEqual(operations[21:25], OBSERVATION_OPERATIONS,
                         "fenced reads were not appended after the existing declarations")
        self.assertEqual(operations[25:], [ADOPT_SELECTED, UNDO_ADOPTION])
        declarations = {item.get("name"): item for item in operations}
        expected = {item["name"]: item for item in (
            *LEGACY_OPERATIONS, *EXTENDED_OPERATIONS, *METADATA_OPERATIONS, *OBSERVATION_OPERATIONS,
            ADOPT_SELECTED, UNDO_ADOPTION,
        )}
        self.assertEqual(declarations, expected, "operation signatures or grants differ")
        self.assertTrue(all("commit" not in name for name in declarations), "commit was exposed")
        native_process = self.invoke(["describe", "--target", "native"])
        self.assertEqual(native_process.returncode, 0, "native discovery failed")
        self.assertEqual(native_process.stderr, b"", "native discovery emitted diagnostics")
        native = self.object_json(native_process.stdout).get("operations", [])
        native_original = [
            *LEGACY_OPERATIONS[:6], *EXTENDED_OPERATIONS[:8], EXTENDED_OPERATIONS[9],
            {"name": "suzaku.candidates.adopt", "parameters": {"index": "integer", "revision": "integer"},
             "result": "integer", "capability": EDIT},
            {"name": "suzaku.draft.backspace", "parameters": {"revision": "integer"},
             "result": "integer", "capability": EDIT},
            {"name": "suzaku.composition.continue", "parameters": {"revision": "integer"},
             "result": "integer", "capability": EDIT},
            *METADATA_OPERATIONS,
        ]
        self.assertEqual(len(native), 29)
        self.assertEqual(native[:21], native_original, "original native declarations changed")
        self.assertEqual(native[21:25], OBSERVATION_OPERATIONS, "native fenced reads were not appended")
        self.assertEqual(native[25:], [
            {"name": "suzaku.candidates.page_next", "parameters": {"revision": "integer"},
             "result": "integer", "capability": EDIT},
            {"name": "suzaku.candidates.page_previous", "parameters": {"revision": "integer"},
             "result": "integer", "capability": EDIT},
            ADOPT_SELECTED, UNDO_ADOPTION,
        ])
        coverage_process = self.invoke(["coverage"])
        self.assertEqual(coverage_process.returncode, 0, "coverage discovery failed")
        self.assertEqual(coverage_process.stderr, b"", "coverage discovery emitted diagnostics")
        coverage = self.object_json(coverage_process.stdout)
        settings_process = self.invoke(["describe", "--target", "settings"])
        self.assertEqual(settings_process.returncode, 0)
        self.assertEqual(settings_process.stderr, b"")
        settings = self.object_json(settings_process.stdout)["operations"]
        self.assertEqual(settings, [
            {"name": "suzaku.settings.revision", "parameters": {}, "result": "integer", "capability": READ},
            {"name": "suzaku.completion.read", "parameters": {}, "result": "string", "capability": READ},
            {"name": "suzaku.completion.set", "parameters": {"mode": "string", "revision": "integer"},
             "result": "integer", "capability": "suzaku.completion"},
            {"name": "suzaku.settings.language.set", "parameters": {"language": "string", "revision": "integer"},
             "result": "integer", "capability": LANGUAGE},
            {"name": "suzaku.translation.prepare", "parameters": {"target": "string", "revision": "integer"},
             "result": "integer", "capability": "suzaku.translation"},
        ])
        keyboard_process = self.invoke(["describe", "--target", "keyboard"])
        self.assertEqual((keyboard_process.returncode, keyboard_process.stderr), (0, b""))
        keyboard = self.object_json(keyboard_process.stdout)["operations"]
        self.assertEqual(keyboard, [settings[0], *[
            {"name": "suzaku.keyboard." + name, "capability": "suzaku.keyboard",
             "parameters": {"revision": "integer", **dict.fromkeys(fields, "string")}, "result": "integer"}
            for name, fields in (("hand", ["hand"]), ("number_row", ["state"]), ("haptics", ["state"]),
                                 ("auto_capitalization", ["state"]), ("theme", ["theme"]),
                                 ("day_night", ["light", "dark"]))
        ]])
        self.assertEqual(len(coverage.get("operations", [])), 43)
        for target, count in (("local", 27), ("native", 29), ("settings", 5), ("keyboard", 7)):
            self.assertEqual(coverage["targets"][target]["operation_count"], count)
        self.assertEqual(coverage["assistant_proposals"], {
            "operation_count": 33,
            "operations": [item["name"] for item in native[:25]] + [
                "suzaku.completion.read", "suzaku.completion.set",
                "suzaku.candidates.page_next", "suzaku.candidates.page_previous",
                "suzaku.settings.language.set", "suzaku.translation.prepare",
                ADOPT_SELECTED["name"], UNDO_ADOPTION["name"],
            ],
        })
        support = {operation["name"]: operation for operation in coverage["operations"]}
        published = {operation["name"]: operation for operation in (*operations, *native)}
        self.assertEqual(len(published), 32)
        published.update({operation["name"]: operation for operation in settings})
        self.assertEqual(len(published), 37)
        self.assertEqual({item["name"] for item in coverage["operations"][:37]}, set(published))
        self.assertEqual(coverage["android_keyboard_proposals"], {
            "operation_count": 13, "review_required": True, "device_attached": False,
            "operations": ["suzaku.draft.replace", "suzaku.draft.append", "suzaku.draft.clear",
                           "suzaku.candidates.page_next", "suzaku.candidates.page_previous",
                           "suzaku.settings.language.set", "suzaku.completion.tune",
                           *(op["name"] for op in keyboard[1:])],
        })
        published.update({operation["name"]: operation for operation in keyboard})
        self.assertEqual({op["name"] for op in keyboard}, {name for name in support if support[name]["keyboard"]})
        self.assertEqual(set(support), set(published), "coverage and executable catalogs differ")
        for name, operation in published.items():
            self.assertIs(support[name]["requires_revision"],
                          operation["parameters"].get("revision") == "integer",
                          f"incorrect revision requirement for {name}")

    def test_pure_integer_program_needs_no_capability(self):
        report = self.success(self.execute("fn main() = 42"), effects=0, revision=0)
        self.result(report, "integer", "42")
        self.assertNotIn("worker_profile", report)

    def test_portable_catalogs_match_the_distinct_bindings(self):
        for target, expected in [("local", 10), ("native", 8), ("settings", 2), ("keyboard", 1)]:
            with self.subTest(target=target):
                def get(command):
                    process = self.invoke([command, "--target", target])
                    self.assertEqual((process.returncode, process.stderr), (0, b""))
                    return self.object_json(process.stdout)

                descriptor, catalog = get("interface"), get("tasks")
                self.assertEqual(set(descriptor), {"schema_version", "profile", "operations", "tasks"})
                self.assertEqual(descriptor["profile"], "lese.interface")
                self.assertEqual(descriptor["schema_version"], 1)
                operations = get("describe")["operations"]
                self.assertEqual(descriptor["operations"], [
                    {**op, "effect": "read" if op["capability"] == READ else "write"}
                    for op in operations
                ])
                by_name = {op["name"]: op for op in operations}
                self.assertEqual(len(descriptor["tasks"]), expected)
                self.assertEqual(len({t["id"] for t in descriptor["tasks"]}), expected)
                projected = []
                for task in descriptor["tasks"]:
                    self.assertEqual(set(task), {"id", "summary", "steps"})
                    steps = [by_name[name] for name in task["steps"]]
                    self.assertTrue(all(s["capability"] == READ for s in steps))
                    self.assertEqual(steps[0]["parameters"], {})
                    projected.append({**task, "parameters": {}, "effect": "read",
                                      "result": steps[-1]["result"], "capabilities": [READ]})
                self.assertEqual(catalog, {"profile": "lese.tasks", "schema_version": 1,
                                           "tasks": projected})

    def test_fixed_tasks_run_with_only_read_authority_and_report_only_the_result(self):
        for target in ("local", "settings", "keyboard"):
            catalog = self.object_json(self.invoke(["tasks", "--target", target]).stdout)
            for task in catalog["tasks"]:
                with self.subTest(task=task["id"]):
                    base = ["invoke", task["id"], "--target", target, "--worker", str(WORKER)]
                    if target == "local":
                        base.extend(["--language", "zh-Hans", "--text", "nihao"])
                    item = self.invoke([*base, "--allow", READ])
                    self.assertEqual((item.returncode, item.stderr), (0, b""))
                    report = self.object_json(item.stdout)
                    self.assertEqual(report, {"schema_version": 1, "kind": "suzaku_leselang_task",
                                              "task": task["id"], "target": target,
                                              "effects": len(task["steps"]), "result": report["result"]})
                    self.assertEqual(report["result"]["type"], task["result"])
                    if task["id"] == "preview_candidates":
                        self.assertIn("你好", report["result"]["value"])
                        self.assertEqual(report["effects"], 2)
                    if task["id"] == "read_completion_mode":
                        self.assertEqual(report["result"]["value"], "standard")

    def test_fixed_task_scope_and_grants_fail_closed(self):
        for target, task, extra in [
            ("native", "read_draft", ["--allow", READ]),
            ("local", "read_draft", []),
            ("local", "read_draft", ["--allow", READ, "--allow", EDIT]),
            ("local", "read_draft", ["--allow", READ, "--arg", "text=unused"]),
            ("local", "read_completion_mode", ["--allow", READ]),
            ("settings", "read_draft", ["--allow", READ]),
            ("settings", "read_completion_mode", ["--allow", READ, "--text", "unused"]),
            ("local", "suzaku.draft.replace", ["--allow", READ]),
            ("local", "SYNTHETIC_FILE.lese", ["--allow", READ]),
        ]:
            with self.subTest(target=target, task=task, extra=extra):
                self.rejected(self.invoke(["invoke", task, "--target", target, "--worker",
                                           str(WORKER), *extra]), markers=("SYNTHETIC_FILE",))

    def test_diagnostics_are_explicit_content_free_and_versioned(self):
        for problem, code, marker in [
            ("suzaku.synthetic_private()", "unknown_operation", "synthetic_private"),
            ('suzaku.candidates.kind(index: "合成サンプル")', "argument_type_mismatch", "合成サンプル"),
        ]:
            source = "// 位置確認\nfn main() = " + problem
            self.rejected(self.execute(source, grants=(READ,)), code="leselang_worker_rejected",
                          markers=(marker,))
            for version in ("v1", "v2"):
                with self.subTest(problem=code, version=version):
                    self.rejected(self.execute(
                        source, grants=(READ,), extra=("--compile-diagnostics", version),
                    ), code="leselang_" + code, markers=(marker,))

    def test_missing_argument_label_keeps_scalar_errors_generic(self):
        # The GUI's first syntax note is separate from the scalar v4 wire.
        text = "明天见"
        for version in (None, "v1", "v2"):
            with self.subTest(version=version):
                flags = ("--compile-diagnostics", version) if version else ()
                self.rejected(self.execute(
                    f'fn main() = suzaku.draft.append("{text}", revision: 0)',
                    grants=(EDIT,), extra=flags,
                ), code="leselang_worker_rejected", markers=(text, "suzaku.draft.append"))
        report = self.success(self.execute(
            f'fn main() = suzaku.draft.append(text: "{text}", revision: 0)', grants=(EDIT,),
        ), effects=1, revision=1)
        self.assertEqual(report["seed"], text)
        self.result(report, "integer", "1")

    def test_v2_distinguishes_call_depth_and_control_limits_before_dispatch(self):
        def bind(count, expression, body):
            for index in reversed(range(count)):
                body = f"bind(x{index}: {expression}, body: {body})"
            return body

        read = "suzaku.revision()"
        direct = "fn main() = " + bind(15, read, read)
        options = ("--compile-diagnostics", "v2")
        self.success(self.execute(direct, grants=(READ,), extra=options), effects=16, revision=0)
        nested = "fn main() = " + bind(16, read, "x0")
        self.rejected(self.execute(nested, grants=(READ,),
                                   extra=("--compile-diagnostics", "v1")),
                      code="leselang_worker_rejected")
        self.rejected(self.execute(nested, grants=(READ,), extra=options),
                      code="leselang_syntax_call_depth_exceeded")
        grouped = (f"fn row() = {bind(2, read, read)}\n"
                   f"fn five() = {bind(4, 'row()', 'row()')}\n"
                   f"fn main() = {bind(3, 'five()', 'five()')}")
        self.rejected(self.execute(grouped, grants=(READ,), extra=options),
                      code="leselang_control_call_limit")

    def test_profile_measures_local_and_settings_without_changing_results(self):
        for target, operation, expected in [
            ("local", "suzaku.draft.read", "中英日"),
            ("settings", "suzaku.completion.read", "standard"),
        ]:
            with self.subTest(target=target):
                source = self.root / "read.lese"
                source.write_text(f"fn main() = {operation}()", encoding="utf-8")
                base = ["run", str(source), "--worker", str(WORKER), "--target", target,
                        "--allow", READ]
                if target == "local":
                    base.extend(("--text", expected))
                ordinary = self.invoke(base)
                measured = self.invoke([*base, "--execution-profile", "v1",
                                        "--compile-diagnostics", "v2"])
                for process in (ordinary, measured):
                    self.assertEqual((process.returncode, process.stderr), (0, b""))
                result = self.object_json(measured.stdout)
                profile = result.pop("worker_profile")
                self.assertEqual(result, self.object_json(ordinary.stdout))
                self.result(result, "string", expected)
                self.assertEqual(set(profile), {"compile_ns", "vm_local_ns", "exchange_ns",
                                                "exchange_count", "effects_accepted"})
                self.assertTrue(all(type(v) is int and v >= 0 for v in profile.values()))
                self.assertEqual(profile["exchange_count"], 1)
                self.assertEqual(profile["effects_accepted"], result["effects"])

    def test_shipped_programs_preserve_results_and_grants_across_diagnostic_versions(self):
        examples = Path(__file__).resolve().parents[1] / "examples" / "leselang"
        read = (READ,)
        edit = (READ, EDIT)
        settings = ("--target", "settings", "--arg")
        cases = [
            ("compose", (), ALL_GRANTS, 5),
            ("controls", (), edit, 7),
            ("completion-mode", (*settings, "choice=deep"), (READ, "suzaku.completion"), 3),
            ("language-tools", (*settings, "inputId=ja", "--arg", "targetId=pt"),
             (READ, LANGUAGE, "suzaku.translation"), 3),
            ("keyboard", ("--target", "keyboard", "--arg", "side=right",
                          "--arg", "day=baihu", "--arg", "night=xuanwu"),
             (READ, "suzaku.keyboard"), 3),
        ]
        for language, seed, suffix in (("en", "hel", "lo"), ("zh-Hans", "nihao", "呀"),
                                       ("ja", "nihongo", "です")):
            draft = ("--language", language, "--text", seed)
            cases.extend([
                ("preview", draft, read, 1),
                ("candidate-observation", draft, read, 5),
                ("adopt-selected", draft, edit, 5),
                ("undo-adoption", draft, edit, 5),
                ("task-inputs", (*draft, "--arg", "fragment=" + suffix), edit, 3),
            ])
        self.assertEqual({case[0] for case in cases}, {f.stem for f in examples.glob("*.lese")})
        for name, inputs, grants, effects in cases:
            with self.subTest(example=name, inputs=inputs):
                args = ["run", str(examples / (name + ".lese")), "--worker", str(WORKER), *inputs]
                for grant in grants:
                    args.extend(("--allow", grant))
                ordinary = self.invoke(args)
                self.assertEqual((ordinary.returncode, ordinary.stderr), (0, b""))
                expected = self.object_json(ordinary.stdout)
                self.assertNotIn("worker_profile", expected)
                self.assertEqual(expected["effects"], effects)
                for version in ("v1", "v2"):
                    result = self.invoke([*args, "--compile-diagnostics", version,
                                          "--execution-profile", "v1"])
                    self.assertEqual((result.returncode, result.stderr), (0, b""))
                    observed = self.object_json(result.stdout)
                    sample = observed.pop("worker_profile")
                    self.assertEqual(sample["exchange_count"], effects)
                    self.assertEqual(sample["effects_accepted"], effects)
                    self.assertEqual(observed, expected)
                # Leave out the final required grant. No partial snapshot may escape.
                self.rejected(self.invoke([*args[:-2], "--compile-diagnostics", "v2",
                                           "--execution-profile", "v1"]),
                              code="leselang_worker_rejected")

    def test_official_worker_reports_the_tested_release(self):
        process = subprocess.run(
            [str(WORKER), "--version"], timeout=PROCESS_TIMEOUT_SECONDS,
            cwd=self.root, env=self.environment, stdin=subprocess.DEVNULL, capture_output=True,
        )
        self.assertEqual(process.returncode, 0)
        self.assertTrue(process.stdout == WORKER_VERSION and not process.stderr,
                        "this trial requires the pinned official LeseLang worker")
        discovery = subprocess.run(
            [str(WORKER), "--describe-operations"], timeout=PROCESS_TIMEOUT_SECONDS,
            cwd=self.root, env=self.environment, stdin=subprocess.DEVNULL, capture_output=True,
        )
        self.assertEqual((discovery.returncode, discovery.stderr), (0, b""))
        self.assertEqual(hashlib.sha256(discovery.stdout).hexdigest(),
                         PIN["scalar_capabilities_sha256"])

    def test_worker_check_reports_compatible_capacity_without_opening_a_task(self):
        before = set(self.root.rglob("*"))
        process = self.invoke(["worker-check", "--worker", str(WORKER)])
        self.assertEqual(process.returncode, 0, "official worker discovery failed")
        self.assertEqual(process.stderr, b"", "worker discovery emitted diagnostics")
        summary = self.object_json(process.stdout)
        target = {"operations": 27, "worker_capacity": 32, "remaining": 5}
        self.assertEqual(summary, {
            "ok": True,
            "mode": "worker_capabilities_only",
            "schema_version": 1,
            "agent_worker_version": 4,
            "profile": "lese.operations",
            "entry": {"name": "main", "arguments": "named_strings"},
            "worker_features": {"compile_diagnostics_v1": True, "compile_diagnostics_v2": True,
                                "execution_profile_v1": True},
            "targets": {"local": target,
                        "native": {"operations": 29, "worker_capacity": 32, "remaining": 3},
                        "settings": {"operations": 5, "worker_capacity": 32, "remaining": 27},
                        "keyboard": {"operations": 7, "worker_capacity": 32, "remaining": 25}},
            "host_max_requests": 64,
            "authorization_granted": False,
            "worker_origin_verified": False,
            "native_attached": False,
        }, "discovery must expose only the verified compatibility summary")
        self.assertEqual(set(self.root.rglob("*")), before,
                         "discovery wrote files in the private test environment")
        # This command cannot seed a draft, bind task data or grant operations.
        # Environment isolation itself is covered by controlled worker fixtures;
        # the real worker's capability summary cannot prove that property.
        for extra in (("--text", "SYNTHETIC_DISCOVERY_DRAFT"),
                      ("--arg", "input=SYNTHETIC_DISCOVERY_ARGUMENT"),
                      ("--allow", READ)):
            with self.subTest(option=extra[0]):
                self.rejected(self.invoke([
                    "worker-check", "--worker", str(WORKER), *extra,
                ]), markers=("SYNTHETIC_DISCOVERY_DRAFT", "SYNTHETIC_DISCOVERY_ARGUMENT"))

    def test_pure_integer_results_preserve_the_full_unsigned_wire_range(self):
        for number in (0, 1, 9007199254740993, 18446744073709551615):
            with self.subTest(number=number):
                report = self.success(self.execute(
                    f"fn main() = {number}", text="hel",
                ), effects=0, revision=0)
                self.result(report, "integer", str(number))
                self.assertEqual(report["seed"], "hel")

    def test_pure_integer_results_reject_negative_and_overflow_literals(self):
        # Worker-v4 integers are canonical u64 decimal strings, not signed or
        # arbitrary-precision values. These programs contain no host operation.
        for literal in ("-1", "18446744073709551616"):
            with self.subTest(literal=literal):
                self.rejected(self.execute(
                    f"fn main() = {literal}", text="hel",
                ), code="leselang_worker_rejected")

    def test_pure_boolean_none_and_string_results_keep_their_wire_types(self):
        for expression, result_type, expected in (
            ("true", "boolean", True),
            ("false", "boolean", False),
            ("none", "none", None),
            ('""', "string", ""),
            # U+FEFF is legal inside the quoted result, unlike a leading BOM
            # before the report JSON document. Keep its literal value intact.
            (json.dumps("\ufeffHello 你好 日本語😀", ensure_ascii=False),
             "string", "\ufeffHello 你好 日本語😀"),
        ):
            with self.subTest(expression=expression):
                report = self.success(self.execute(
                    f"fn main() = {expression}", text="hel",
                ), effects=0, revision=0)
                self.result(report, result_type, expected)
                self.assertEqual(report["seed"], "hel")

    def test_attached_option_shaped_text_is_data_not_a_grant_or_cli_option(self):
        path = self.root / "literal.lese"
        path.write_text("fn main() = 42", encoding="utf-8")
        for text in ("--help", "--allow=suzaku.edit", "--foo bar", "", "a=b"):
            with self.subTest(text=text):
                report = self.success(self.invoke([
                    "run", str(path), "--worker", str(WORKER), f"--text={text}",
                ]), effects=0, revision=0)
                self.assertEqual(report["seed"], text)
                self.result(report, "integer", "42")
        path.write_text('fn main() = suzaku.draft.replace(text: "x", revision: 0)',
                        encoding="utf-8")
        self.rejected(self.invoke([
            "run", str(path), "--worker", str(WORKER), "--text=--allow=suzaku.edit",
        ]), code="leselang_worker_rejected")

    def test_01_three_languages_generate_real_builtin_candidates(self):
        for language, text, expected in (
            ("en", "hel", "hello"),
            ("zh-Hans", "nihao", "你好"),
            ("ja", "nihongo", "日本語"),
        ):
            with self.subTest(language=language):
                report = self.success(self.execute(
                    "fn main() = suzaku.candidates.list()",
                    text=text, language=language, grants=(READ,),
                ), effects=1, revision=0)
                self.assertTrue(report.get("language") == language, "wrong language")
                self.assertTrue(expected in report.get("candidates", []), "missing builtin candidate")
                self.result(report, "string_list", report["candidates"])

    def test_metadata_declarations_have_exact_indexed_types_and_read_authority(self):
        process = self.invoke(["describe"])
        self.assertEqual(process.returncode, 0, "discovery failed")
        self.assertEqual(process.stderr, b"", "discovery emitted diagnostics")
        operations = self.object_json(process.stdout).get("operations", [])
        names = {operation["name"] for operation in METADATA_OPERATIONS}
        actual = [operation for operation in operations if operation.get("name") in names]
        self.assertEqual(len(actual), 3, "metadata declarations are missing or duplicated")
        self.assertEqual(actual, METADATA_OPERATIONS,
                         "metadata signatures, order or authority differ")
        self.assertTrue(all(set(operation) == {"name", "parameters", "result", "capability"}
                            for operation in actual), "metadata declaration has extra fields")

    def test_metadata_three_languages_return_owner_types_not_invented_classifications(self):
        # The isolated owner does not enable the IBus mixed pool. English and
        # Japanese providers currently leave these legacy candidates untyped;
        # do not manufacture a UI classification or rescale their raw scores.
        for language, text, candidate, kind in (
            ("en", "hel", "hello", "unknown"),
            ("zh-Hans", "nihao", "你好", "word"),
            ("ja", "nihongo", "日本語", "unknown"),
        ):
            preview = self.success(self.execute(
                "fn main() = suzaku.candidates.list()",
                text=text, language=language, grants=(READ,),
            ), effects=1, revision=0)
            index = preview["candidates"].index(candidate)
            for operation, result_type, expected in (
                ("kind", "string", kind),
                ("source", "string", "local"),
                ("weight", "integer", "2"),
            ):
                with self.subTest(language=language, operation=operation):
                    report = self.success(self.execute(
                        f"fn main() = suzaku.candidates.{operation}(index: {index})",
                        text=text, language=language, grants=(READ,),
                    ), effects=1, revision=0)
                    self.assertEqual(report["candidates"], preview["candidates"])
                    self.assertEqual(report["draft"], preview["draft"])
                    self.assertEqual(report["seed"], text)
                    self.assertEqual(report["selected_index"], preview["selected_index"])
                    self.result(report, result_type, expected)

    def test_metadata_read_sequence_does_not_advance_revision_or_selection(self):
        report = self.success(self.execute('''fn main() = bind(
            kind: suzaku.candidates.kind(index: 0),
            body: bind(
                source: suzaku.candidates.source(index: 0),
                body: bind(
                    weight: suzaku.candidates.weight(index: 0),
                    body: suzaku.revision()
                )
            )
        )''', text="hel", grants=(READ,)), effects=4, revision=0)
        self.assertEqual(report["seed"], "hel")
        self.assertEqual(report["draft"], "hel")
        self.assertEqual(report["selected_index"], 0)
        self.result(report, "integer", "0")

    def test_metadata_invalid_indexes_and_extra_revision_publish_no_partial_result(self):
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        for operation in METADATA_OPERATIONS:
            name = operation["name"]
            for index in (len(preview["candidates"]), 999999):
                with self.subTest(operation=name, index=index):
                    self.rejected(self.execute(f'''fn main() = bind(
                        listed: suzaku.candidates.list(),
                        body: {name}(index: {index})
                    )''', text="hel", grants=(READ,)), code="invalid_candidate_index")
            with self.subTest(operation=name, index="negative"):
                self.rejected(self.execute(
                    f"fn main() = {name}(index: -1)", text="hel", grants=(READ,),
                ))
            with self.subTest(operation=name, arguments="extra revision"):
                self.rejected(self.execute(
                    f"fn main() = {name}(index: 0, revision: 0)",
                    text="hel", grants=(READ,),
                ), code="leselang_worker_rejected")
            with self.subTest(operation=name, candidates="empty"):
                self.rejected(self.execute(
                    f"fn main() = {name}(index: 0)", grants=(READ,),
                ), code="invalid_candidate_index")

    def test_metadata_requires_read_even_in_cold_or_preceded_by_edit_branches(self):
        marker = "SYNTHETIC_METADATA_NO_PARTIAL_RESULT"
        for operation in METADATA_OPERATIONS:
            name = operation["name"]
            result_type = operation["result"]
            fallback = '"METADATA_NOT_EXECUTED"' if result_type == "string" else "42"
            cold = f'''fn main() = choose(
                when: false, then: {name}(index: 0), otherwise: {fallback}
            )'''
            for source in (
                f"fn main() = {name}(index: 0)",
                f'''fn main() = bind(
                    edited: suzaku.draft.replace(text: "{marker}", revision: 0),
                    body: {name}(index: 0)
                )''',
                cold,
            ):
                with self.subTest(operation=name, source=source):
                    self.rejected(self.execute(source, text="hel", grants=(EDIT,)),
                                  code="leselang_worker_rejected", markers=(marker,))
            report = self.success(self.execute(cold, text="hel", grants=(READ,)),
                                  effects=0, revision=0)
            self.result(report, result_type,
                        "METADATA_NOT_EXECUTED" if result_type == "string" else "42")

    def test_metadata_stays_index_aligned_after_selection_without_regenerating_candidates(self):
        for language, text, candidate, kind in (
            ("en", "hel", "hello", "unknown"),
            ("zh-Hans", "nihao", "你好", "word"),
            ("ja", "nihongo", "日本語", "unknown"),
        ):
            preview = self.success(self.execute(
                "fn main() = suzaku.candidates.list()",
                text=text, language=language, grants=(READ,),
            ), effects=1, revision=0)
            index = preview["candidates"].index(candidate)
            for operation, result_type, expected in (
                ("kind", "string", kind),
                ("source", "string", "local"),
                ("weight", "integer", "2"),
            ):
                with self.subTest(language=language, operation=operation):
                    report = self.success(self.execute(f'''fn main() = bind(
                        before: suzaku.candidates.{operation}(index: {index}),
                        body: bind(
                            chosen: suzaku.candidates.select(index: {index}, revision: 0),
                            body: suzaku.candidates.{operation}(index: {index})
                        )
                    )''', text=text, language=language, grants=(READ, EDIT)),
                        effects=3, revision=1)
                    self.assertEqual(report["candidates"], preview["candidates"])
                    self.assertEqual(report["seed"], text)
                    self.assertEqual(report["draft"], candidate)
                    self.assertEqual(report["selected_index"], index)
                    self.result(report, result_type, expected)

    def test_selection_edits_only_the_isolated_draft(self):
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        self.assertTrue("hello" in preview["candidates"], "expected authored completion")
        index = preview["candidates"].index("hello")
        report = self.success(self.execute(
            f"fn main() = suzaku.candidates.select(index: {index}, revision: 0)",
            text="hel", grants=(EDIT,),
        ), effects=1, revision=1)
        self.assertTrue(report.get("draft") == "hello", "selection did not adopt the candidate")
        self.assertTrue(report.get("seed") == "hel", "selection replaced the source draft")
        self.assertTrue(report.get("selected_index") == index, "wrong selected candidate")
        self.result(report, "integer", "1")

    def test_revision_bound_language_replace_select_and_read(self):
        # Each bind consumes the actual host reply, not a hard-coded next revision.
        source = '''fn main() = bind(
            before: suzaku.revision(),
            body: bind(
                changed: suzaku.language.set(language: "zh-Hans", revision: before),
                body: bind(
                    edited: suzaku.draft.replace(text: "nihao", revision: changed),
                    body: bind(
                        chosen: suzaku.candidates.select(index: 0, revision: edited),
                        body: suzaku.draft.read()
                    )
                )
            )
        )'''
        report = self.success(self.execute(source, language="ja", grants=ALL_GRANTS),
                              effects=5, revision=3)
        self.assertTrue(report.get("language") == "zh-Hans", "language did not switch")
        self.assertTrue(report.get("draft") == "你好", "workflow lost candidate adoption")
        self.result(report, "string", "你好")

    def test_seed_read_distinguishes_raw_input_from_adopted_preview(self):
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        index = preview["candidates"].index("hello")
        source = f'''fn main() = bind(
            chosen: suzaku.candidates.select(index: {index}, revision: 0),
            body: suzaku.seed.read()
        )'''
        report = self.success(self.execute(source, text="hel", grants=(READ, EDIT)),
                              effects=2, revision=1)
        self.assertEqual(report["draft"], "hello")
        self.assertEqual(report["seed"], "hel")
        self.result(report, "string", "hel")

    def test_append_uses_raw_seed_and_does_not_invent_a_separator(self):
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        index = preview["candidates"].index("hello")
        source = f'''fn main() = bind(
            chosen: suzaku.candidates.select(index: {index}, revision: 0),
            body: bind(
                appended: suzaku.draft.append(text: "lo", revision: chosen),
                body: suzaku.seed.read()
            )
        )'''
        report = self.success(self.execute(source, text="hel", grants=(READ, EDIT)),
                              effects=3, revision=2)
        self.assertEqual(report["seed"], "hello")
        self.result(report, "string", "hello")
        report = self.success(self.execute(
            'fn main() = suzaku.draft.append(text: "world", revision: 0)',
            text="hello", grants=(EDIT,),
        ), effects=1, revision=1)
        self.assertEqual(report["seed"], "helloworld")
        self.result(report, "integer", "1")

    def test_delete_last_removes_one_unicode_scalar_not_a_byte_or_grapheme(self):
        for text, expected in (("ab😀é", "ab😀"), ("ab😀", "ab"), ("e\u0301", "e")):
            with self.subTest(text=text):
                report = self.success(self.execute('''fn main() = bind(
                    deleted: suzaku.draft.delete_last(revision: 0),
                    body: suzaku.seed.read()
                )''', text=text, grants=(READ, EDIT)), effects=2, revision=1)
                self.assertEqual(report["seed"], expected)
                self.result(report, "string", expected)

    def test_clear_resets_seed_candidates_and_composition_without_commit(self):
        report = self.success(self.execute('''fn main() = bind(
            cleared: suzaku.draft.clear(revision: 0),
            body: suzaku.composition.mode()
        )''', text="hel", grants=(READ, EDIT)), effects=2, revision=1)
        self.assertEqual(report["seed"], "")
        self.assertEqual(report["draft"], "")
        self.assertEqual(report["candidates"], [])
        self.result(report, "string", "idle")

    def test_counts_and_selected_index_are_observed_without_mutation(self):
        for text in ("", "hel"):
            with self.subTest(text=text):
                report = self.success(self.execute(
                    "fn main() = suzaku.candidates.count()", text=text, grants=(READ,),
                ), effects=1, revision=0)
                self.result(report, "integer", str(len(report["candidates"])))
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        index = len(preview["candidates"]) - 1
        report = self.success(self.execute(f'''fn main() = bind(
            chosen: suzaku.candidates.select(index: {index}, revision: 0),
            body: suzaku.candidates.selected()
        )''', text="hel", grants=(READ, EDIT)), effects=2, revision=1)
        self.assertEqual(report["selected_index"], index)
        self.result(report, "integer", str(index))

    def test_revision_bound_navigation_changes_only_candidate_preview(self):
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        self.assertGreater(len(preview["candidates"]), 1, "fixture needs multiple candidates")
        report = self.success(self.execute('''fn main() = bind(
            moved: suzaku.candidates.next(revision: 0),
            body: suzaku.candidates.selected()
        )''', text="hel", grants=(READ, EDIT)), effects=2, revision=1)
        self.assertEqual(report["draft"], preview["candidates"][1])
        self.assertEqual(report["seed"], "hel")
        self.result(report, "integer", "1")
        report = self.success(self.execute('''fn main() = bind(
            moved: suzaku.candidates.next(revision: 0),
            body: bind(
                restored: suzaku.candidates.previous(revision: moved),
                body: suzaku.candidates.selected()
            )
        )''', text="hel", grants=(READ, EDIT)), effects=3, revision=2)
        self.assertEqual(report["draft"], preview["candidates"][0])
        self.assertEqual(report["seed"], "hel")
        self.result(report, "integer", "0")

    def test_readonly_language_mode_and_prediction_discovery_is_local(self):
        report = self.success(self.execute(
            "fn main() = suzaku.languages.list()", grants=(READ,),
        ), effects=1, revision=0)
        self.assertEqual(set(report["evaluator"]["result"]["value"]), {"en", "zh-Hans", "ja"})
        self.assertEqual(len(report["evaluator"]["result"]["value"]), 3)
        self.result(report, "string_list", report["evaluator"]["result"]["value"])
        for text, expected in (("", "idle"), ("hel", "composing")):
            with self.subTest(text=text):
                report = self.success(self.execute(
                    "fn main() = suzaku.composition.mode()", text=text, grants=(READ,),
                ), effects=1, revision=0)
                self.result(report, "string", expected)
        report = self.success(self.execute(
            "fn main() = suzaku.prediction.status()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        self.result(report, "string", "disabled")

    def test_navigation_boundaries_are_errors_not_wrapping_or_partial_reports(self):
        self.rejected(self.execute(
            "fn main() = suzaku.candidates.previous(revision: 0)",
            text="hel", grants=(EDIT,),
        ), code="selection_boundary")
        preview = self.success(self.execute(
            "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
        ), effects=1, revision=0)
        index = len(preview["candidates"]) - 1
        self.rejected(self.execute(f'''fn main() = bind(
            chosen: suzaku.candidates.select(index: {index}, revision: 0),
            body: suzaku.candidates.next(revision: chosen)
        )''', text="hel", grants=(EDIT,)), code="selection_boundary")

    def test_adopt_selected_example_continues_the_actual_highlight_in_three_languages(self):
        path = Path(__file__).resolve().parent.parent / "examples" / "leselang" / "adopt-selected.lese"
        for language, text in (("en", "say hel"), ("zh-Hans", "nihao"), ("ja", "nihongo")):
            with self.subTest(language=language):
                preview = self.success(self.execute(
                    "fn main() = suzaku.candidates.list()", language=language, text=text, grants=(READ,),
                ), effects=1, revision=0)
                self.assertGreater(len(preview["candidates"]), 1)
                expected = preview["candidates"][1] + "!"
                report = self.success(self.execute(
                    path.read_bytes(), language=language, text=text, grants=(READ, EDIT),
                ), effects=5, revision=3)
                self.assertEqual(report["seed"], expected)
                self.result(report, "string", expected)

    def test_undo_adoption_restores_exact_seed_in_a_single_run(self):
        path = Path(__file__).resolve().parent.parent / "examples" / "leselang" / "undo-adoption.lese"
        for language, text in (("en", "say hel"), ("zh-Hans", "nihao"), ("ja", "nihongo")):
            with self.subTest(language=language):
                preview = self.success(self.execute(
                    "fn main() = suzaku.candidates.list()", language=language, text=text, grants=(READ,),
                ), effects=1, revision=0)
                self.assertNotEqual(preview["candidates"][1], text)
                report = self.success(self.execute(
                    path.read_bytes(), language=language, text=text, grants=(READ, EDIT),
                ), effects=5, revision=3)
                self.assertEqual(report["seed"], text)
                self.assertEqual(report["candidates"], preview["candidates"])
                self.result(report, "string", text)

    def test_undo_cannot_delete_new_text_replay_or_cross_runs(self):
        for action in ('suzaku.draft.append(text: "!", revision: adopted)',
                       'suzaku.candidates.undo_adoption(revision: adopted)'):
            source = f'''fn main() = bind(moved: suzaku.candidates.next(revision: 0), body:
                bind(adopted: suzaku.candidates.adopt_selected(revision: moved), body:
                    bind(changed: {action}, body:
                        suzaku.candidates.undo_adoption(revision: changed))))'''
            self.rejected(self.execute(source, text="hel", grants=(EDIT,)), code="no_adoption")
        self.success(self.execute('''fn main() = bind(moved: suzaku.candidates.next(revision: 0),
            body: suzaku.candidates.adopt_selected(revision: moved))''',
            text="hel", grants=(EDIT,)), effects=2, revision=2)
        self.rejected(self.execute("fn main() = suzaku.candidates.undo_adoption(revision: 0)",
                                   text="hello", grants=(EDIT,)), code="no_adoption")

    def test_empty_observation_and_deletion_fail_with_explicit_codes(self):
        for source, grant, code in (
            ("fn main() = suzaku.candidates.selected()", READ, "no_candidates"),
            ("fn main() = suzaku.candidates.next(revision: 0)", EDIT, "no_candidates"),
            ("fn main() = suzaku.candidates.previous(revision: 0)", EDIT, "no_candidates"),
            ("fn main() = suzaku.candidates.adopt_selected(revision: 0)", EDIT, "no_candidates"),
            ("fn main() = suzaku.draft.delete_last(revision: 0)", EDIT, "empty_draft"),
        ):
            with self.subTest(source=source):
                self.rejected(self.execute(source, grants=(grant,)), code=code)

    def test_every_new_operation_still_requires_its_declared_capability(self):
        for operation in [*EXTENDED_OPERATIONS, ADOPT_SELECTED, UNDO_ADOPTION]:
            arguments = []
            for name, value_type in operation["parameters"].items():
                arguments.append(f'{name}: "x"' if value_type == "string" else f"{name}: 0")
            source = f'fn main() = {operation["name"]}({", ".join(arguments)})'
            with self.subTest(operation=operation["name"]):
                self.rejected(self.execute(source, text="hel"), code="leselang_worker_rejected")

    def test_every_new_mutation_rejects_a_stale_revision(self):
        for source in (
            'fn main() = suzaku.draft.append(text: "x", revision: 1)',
            "fn main() = suzaku.draft.clear(revision: 1)",
            "fn main() = suzaku.draft.delete_last(revision: 1)",
            "fn main() = suzaku.candidates.next(revision: 1)",
            "fn main() = suzaku.candidates.previous(revision: 1)",
            "fn main() = suzaku.candidates.adopt_selected(revision: 1)",
            "fn main() = suzaku.candidates.undo_adoption(revision: 1)",
        ):
            with self.subTest(source=source):
                self.rejected(self.execute(source, text="hel", grants=(EDIT,)), code="stale_revision")

    def test_append_budget_and_control_rejection_do_not_publish_a_partial_draft(self):
        for text, fragment in (("x" * 256, "y"), ("😀" * 256, "x"), ("hel", "\n")):
            source = ("fn main() = suzaku.draft.append(text: "
                      + json.dumps(fragment, ensure_ascii=False) + ", revision: 0)")
            with self.subTest(scalars=len(text), fragment=repr(fragment)):
                self.rejected(self.execute(source, text=text, grants=(EDIT,)), code="invalid_draft")

    def test_completion_preview_uses_its_own_fresh_catalog_and_grants(self):
        path = Path(__file__).resolve().parent.parent / "examples" / "leselang" / "completion-mode.lese"
        base = ["run", str(path), "--worker", str(WORKER), "--target", "settings"]
        args = ["--allow", READ, "--allow", "suzaku.completion", "--arg", "choice=deep"]
        before = set(self.root.rglob("*"))
        process = self.invoke([*base, *args])
        self.assertEqual(process.returncode, 0)
        self.assertEqual(process.stderr, b"")
        report = self.object_json(process.stdout)
        self.assertEqual(report["mode"], "isolated_settings_preview")
        self.assertEqual(report["completion_mode"], "deep")
        self.assertEqual(report["revision"], "1")
        self.assertEqual(report["effects"], 3)
        self.assertIs(report["persisted"], False)
        self.assertTrue({"seed", "draft", "candidates", "language"}.isdisjoint(report))
        self.result(report, "string", "deep")
        self.assertEqual(before, set(self.root.rglob("*")))
        self.rejected(self.invoke([*base, "--allow", READ, "--arg", "choice=deep"]),
                      code="leselang_worker_rejected")
        self.rejected(self.invoke([*base, *args[:-1], "choice=Deep"]), code="invalid_completion_mode")
        self.rejected(self.invoke([*base, *args, "--text", "unused"]))
        self.rejected(self.invoke([*base, *args, "--allow", EDIT]))
        read = self.root / "read.lese"
        read.write_text("fn main() = suzaku.completion.read()", encoding="utf-8")
        process = self.invoke(["run", str(read), "--worker", str(WORKER),
                               "--allow", READ, "--target", "settings"])
        self.assertEqual(process.returncode, 0)
        report = self.object_json(process.stdout)
        self.assertEqual(report["revision"], "0")
        self.result(report, "string", "standard")
        self.rejected(self.execute("fn main() = suzaku.completion.read()", grants=(READ,)),
                      code="leselang_worker_rejected")

    def test_input_language_and_translation_preview_isolated_and_separately_granted(self):
        path = Path(__file__).resolve().parent.parent / "examples" / "leselang" / "language-tools.lese"
        base = ["run", str(path), "--worker", str(WORKER), "--target", "settings", "--allow", READ]
        permissions = ["--allow", LANGUAGE, "--allow", "suzaku.translation"]
        before = set(self.root.rglob("*"))
        for source, target in (("en", "ja"), ("zh-Hans", "fr"), ("ja", "pt")):
            args = ["--arg", f"inputId={source}", "--arg", f"targetId={target}"]
            process = self.invoke([*base, *permissions, *args])
            self.assertEqual(process.returncode, 0)
            self.assertEqual(process.stderr, b"")
            report = self.object_json(process.stdout)
            self.assertEqual(report["mode"], "isolated_settings_preview")
            self.assertEqual(report["revision"], "2")
            self.assertEqual(report["effects"], 3)
            self.assertEqual(report["input_language"], source)
            self.assertEqual(report["translation_target"], target)
            self.assertEqual(report["completion_mode"], "standard")
            self.assertIs(report["persisted"], False)
            self.assertTrue({"text", "draft", "translation", "seed", "candidates"}.isdisjoint(report))
            self.result(report, "integer", "2")
            for grant in (LANGUAGE, "suzaku.translation"):
                self.rejected(self.invoke([*base, "--allow", grant, *args]), code="leselang_worker_rejected")
        for source, target, code in (("en-US", "es", "unsupported_language"),
                                     ("en", "zh-CN", "unsupported_translation_target")):
            self.rejected(self.invoke([*base, *permissions, "--arg", f"inputId={source}",
                                       "--arg", f"targetId={target}"]), code=code)
        self.assertEqual(before, set(self.root.rglob("*")))

    def test_keyboard_example_is_an_isolated_review_list(self):
        path = Path(__file__).resolve().parent.parent / "examples" / "leselang" / "keyboard.lese"
        base = ["run", str(path), "--worker", str(WORKER), "--target", "keyboard",
                "--arg", "side=right", "--arg", "day=baihu", "--arg", "night=xuanwu"]
        grants = ["--allow", READ, "--allow", "suzaku.keyboard"]
        before = set(self.root.rglob("*"))
        for extra in ([], ["--execution-profile", "v1"]):
            item = self.invoke([*base, *grants, *extra])
            self.assertEqual((item.returncode, item.stderr), (0, b""))
            report = self.object_json(item.stdout)
            self.assertEqual(report["mode"], "isolated_keyboard_preview")
            self.assertEqual(report["revision"], "2")
            self.assertEqual(report["effects"], 3)
            self.result(report, "integer", "2")
            self.assertIs(report["device_attached"], False)
            self.assertIs(report["persisted"], False)
            self.assertEqual(report["proposals"], [
                {"operation": "suzaku.keyboard.hand", "arguments": {"hand": "right"}},
                {"operation": "suzaku.keyboard.day_night", "arguments": {"light": "baihu", "dark": "xuanwu"}},
            ])
        self.assertEqual(set(self.root.rglob("*")), before)
        self.rejected(self.invoke([*base[:-1], "night=system", *grants]), code="invalid_keyboard_setting")
        for options in (grants[:2], grants[2:], [*grants, "--text", "no"], [*grants, "--language", "ja"],
                        [*grants, "--allow", EDIT], [*grants, "--allow", "suzaku.completion"]):
            self.rejected(self.invoke([*base, *options]))

    def test_keyboard_command_arguments_keep_their_order_for_every_setting(self):
        skins = ["suzaku", "baihu", "qinglong", "xuanwu"]
        switch = {"state": ["on", "off"]}
        expected = {
            "hand": ("/hand", {"hand": ["full", "left", "right"]}),
            "number_row": ("/numbers", switch),
            "haptics": ("/haptics", switch),
            "auto_capitalization": ("/autocap", switch),
            "theme": ("/theme", {"theme": [*skins, "system"]}),
            "day_night": ("/themes", {"light": skins, "dark": skins}),
        }
        item = self.invoke(["coverage"])
        self.assertEqual((item.returncode, item.stderr), (0, b""))
        settings = self.object_json(item.stdout)["keyboard_settings"]
        self.assertEqual(set(settings), {"suzaku.keyboard." + key for key in expected})
        path = self.root / "settings.lese"
        commands = set()
        for name, (verb, signature) in expected.items():
            operation = "suzaku.keyboard." + name
            spec = settings[operation]
            self.assertEqual(spec["command"], verb)
            self.assertEqual(spec["command_arguments"], list(signature))
            self.assertEqual(spec["arguments"], signature)
            for values in product(*signature.values()):
                command = " ".join((verb, *values))
                with self.subTest(command=command):
                    arguments = dict(zip(spec["command_arguments"], values, strict=True))
                    fields = ", ".join(f'{key}: "{value}"' for key, value in arguments.items())
                    path.write_text(f"fn main() = {operation}({fields}, revision: 0)", encoding="utf-8")
                    item = self.invoke(["run", str(path), "--worker", str(WORKER),
                                        "--target", "keyboard", "--allow", "suzaku.keyboard"])
                    self.assertEqual((item.returncode, item.stderr), (0, b""))
                    report = self.object_json(item.stdout)
                    self.assertEqual(report["proposals"], [{"operation": operation, "arguments": arguments}])
                    self.assertIs(report["persisted"], False)
                    self.assertIs(report["device_attached"], False)
                    commands.add(command)
        self.assertEqual(len(commands), 30)

    def test_keyboard_preview_rejects_stale_changes_and_unknown_values(self):
        path = self.root / "preferences.lese"
        base = ["run", str(path), "--worker", str(WORKER), "--target", "keyboard", "--allow", "suzaku.keyboard"]
        for op, parameter, value in (("auto_capitalization", "state", "on"), ("number_row", "state", "on"),
                                     ("haptics", "state", "off"), ("theme", "theme", "system")):
            path.write_text(f'fn main(v: string) = suzaku.keyboard.{op}({parameter}: v, revision: 0)', encoding="utf-8")
            item = self.invoke([*base, "--arg", f"v={value}"])
            self.assertEqual((item.returncode, item.stderr), (0, b""))
            report = self.object_json(item.stdout)
            self.assertEqual(report["proposals"], [{"operation": "suzaku.keyboard." + op,
                                                    "arguments": {parameter: value}}])
            self.rejected(self.invoke([*base, "--arg", "v=unspecified"]), code="invalid_keyboard_setting")
        path.write_text('fn main() = bind(first: suzaku.keyboard.hand(hand: "right", revision: 0), '
                        'body: suzaku.keyboard.haptics(state: "off", revision: 0))', encoding="utf-8")
        self.rejected(self.invoke(base), code="stale_revision")

    def test_controls_example_runs_on_the_real_worker(self):
        source = (Path(__file__).resolve().parent.parent / "examples" / "leselang" / "controls.lese")
        report = self.success(self.execute(source.read_text(encoding="utf-8"), grants=(READ, EDIT)),
                              effects=7, revision=5)
        self.assertEqual(report["seed"], "hell")
        self.result(report, "string", "hell")

    def test_ungranted_operations_are_rejected_even_in_cold_branches(self):
        marker = "SYNTHETIC_UNAUTHORIZED_DRAFT"
        cold = (f'fn main() = choose(when: false, then: suzaku.draft.replace('
                f'text: "{marker}", revision: 0), otherwise: 42)')
        for source in (
            "fn main() = suzaku.candidates.list()",
            cold,
        ):
            with self.subTest(case="cold" if marker in source else "direct"):
                self.rejected(self.execute(source), code="leselang_worker_rejected", markers=(marker,))
        # Establish that rejection above was not merely invalid syntax or types.
        report = self.success(self.execute(cold, grants=(EDIT,)), effects=0, revision=0)
        self.result(report, "integer", "42")

    def test_unknown_system_operation_cannot_be_granted_or_called(self):
        self.rejected(self.execute("fn main() = system.shell()", grants=ALL_GRANTS),
                      code="leselang_worker_rejected", markers=("system.shell",))
        self.rejected(self.execute("fn main() = 42", extra=("--allow", "system.shell")),
                      markers=("system.shell",))

    def test_stale_revision_never_publishes_mutation_or_source(self):
        marker = "SYNTHETIC_STALE_DRAFT"
        source = f'fn main() = suzaku.draft.replace(text: "{marker}", revision: 1)'
        self.rejected(self.execute(source, text="hel", grants=(EDIT,)),
                      code="stale_revision", markers=(marker,))

    def test_unsupported_language_and_candidate_index_are_explicit_errors(self):
        cases = (
            ('fn main() = suzaku.language.set(language: "zz", revision: 0)',
             (LANGUAGE,), {}, "unsupported_language"),
            ("fn main() = suzaku.candidates.select(index: 999999, revision: 0)",
             (EDIT,), {}, "invalid_candidate_index"),
            ("fn main() = 42", (), {"language": "zz"}, "unsupported_language"),
        )
        for index, (source, grants, options, code) in enumerate(cases):
            with self.subTest(case=index):
                self.rejected(self.execute(source, text="hel", grants=grants, **options), code=code)

    def test_lese_syntax_in_input_is_literal_data_not_a_program(self):
        text = 'suzaku.draft.replace(text: "SYNTHETIC_NOT_EXECUTED", revision: 0)'
        report = self.success(self.execute(
            "fn main() = suzaku.draft.read()", text=text, grants=(READ,),
        ), effects=1, revision=0)
        self.assertTrue(report.get("seed") == text, "literal input was interpreted or rewritten")
        self.assertTrue(report.get("draft") == text, "literal input changed the draft")
        self.result(report, "string", text)

    def test_source_and_input_budgets_and_utf8_are_enforced(self):
        marker = "SYNTHETIC_PRIVATE_INPUT"
        for index, (source, text, code) in enumerate((
            ("x" * (SOURCE_LIMIT + 1), "", None),
            (b"\xff\xfeSYNTHETIC_BAD_UTF8", "", None),
            ("fn main() = 42\0" + marker, "", "invalid_source"),
            ("fn main() = 42", "x" * (DRAFT_LIMIT + 1), None),
            ("fn main() = 42", "x" * 257, "invalid_draft"),
            ("fn main() = 42", marker + "\n", "invalid_draft"),
        )):
            with self.subTest(case=index):
                self.rejected(self.execute(source, text=text), code=code,
                              markers=(marker, "SYNTHETIC_BAD_UTF8"))

    def test_explicit_worker_and_regular_files_are_required(self):
        source = self.root / "explicit.lese"
        source.write_text("fn main() = 42", encoding="utf-8")
        self.rejected(self.invoke(["run", str(source)]))
        unavailable = self.root / "missing-worker"
        self.rejected(self.invoke(["run", str(source), "--worker", str(unavailable)]))
        missing = self.root / "missing.lese"
        self.rejected(self.invoke(["run", str(missing), "--worker", str(WORKER)]))
        self.rejected(self.invoke(["run", str(self.root), "--worker", str(WORKER)]))
        if os.name == "posix":
            link = self.root / "linked.lese"
            link.symlink_to(source)
            self.rejected(self.invoke(["run", str(link), "--worker", str(WORKER)]))

    def test_task_arguments_reuse_one_append_program_in_three_languages(self):
        example = (Path(__file__).resolve().parent.parent / "examples" / "leselang"
                   / "task-inputs.lese")
        source = example.read_text(encoding="utf-8")
        for language, initial, fragment, expected, candidate in (
            ("en", "hel", "lo", "hello", "hello"),
            ("zh-Hans", "ni", "hao", "nihao", "你好"),
            ("ja", "nihon", "go", "nihongo", "日本語"),
        ):
            with self.subTest(language=language):
                report = self.success(self.execute(
                    source, text=initial, language=language, grants=(READ, EDIT),
                    extra=("--arg", f"fragment={fragment}"),
                ), effects=3, revision=1)
                self.assertEqual(report["language"], language)
                self.assertEqual(report["seed"], expected)
                self.assertIn(candidate, report["candidates"])
                self.result(report, "string", expected)

    def test_task_string_arguments_and_files_are_literal_data_without_grants(self):
        source = "fn main(input: string) = input"
        for index, value in enumerate((
            "", "a=b=c", "--help", "--allow=suzaku.edit", "こんにちは😀",
            'fn main() = suzaku.draft.replace(text: "SYNTHETIC_NOT_EXECUTED", revision: 0)',
            "first line\nsecond line\r\nlast line\tend",
        )):
            path = self.root / f"task-input-{index}.txt"
            path.write_bytes(value.encode("utf-8"))
            for option, argument in (
                ("--arg", f"input={value}"),
                ("--arg-file", f"input={path}"),
            ):
                with self.subTest(case=index, option=option):
                    report = self.success(self.execute(
                        source, text="hel", extra=(option, argument),
                    ), effects=0, revision=0)
                    self.assertEqual(report["seed"], "hel")
                    self.assertEqual(report["draft"], "hel")
                    self.result(report, "string", value)

    def test_task_argument_count_and_utf8_byte_limits_include_exact_boundaries(self):
        # 1,366 Unicode scalars occupy exactly 4,096 UTF-8 bytes.
        bounded = "界" * 1365 + "a"
        self.assertEqual(len(bounded.encode("utf-8")), 4096)
        report = self.success(self.execute(
            "fn main(input: string) = input", extra=("--arg", f"input={bounded}"),
        ), effects=0, revision=0)
        self.result(report, "string", bounded)
        names = [f"input{index}" for index in range(8)]
        source = "fn main(" + ", ".join(f"{name}: string" for name in names) + ") = input7"
        values = ["x" * 2048 for _ in names]
        self.assertEqual(sum(len(value.encode("utf-8")) for value in values), 16 * 1024)
        arguments = tuple(argument for name, value in zip(names, values)
                          for argument in ("--arg", f"{name}={value}"))
        report = self.success(self.execute(source, extra=arguments), effects=0, revision=0)
        self.result(report, "string", values[-1])
        for case, invalid_source, invalid_arguments in (
            ("one_value_over", "fn main(input: string) = input",
             ("--arg", f"input={bounded}a")),
            ("ninth_argument", "fn main(" + ", ".join(
                f"input{index}: string" for index in range(9)) + ") = input8",
             tuple(argument for index in range(9)
                   for argument in ("--arg", f"input{index}=x"))),
            ("total_over", source, tuple(argument for index, name in enumerate(names)
                                        for argument in ("--arg", f"{name}=" + "x" * (
                                            2049 if index == 0 else 2048)))),
        ):
            with self.subTest(case=case):
                self.rejected(self.execute(invalid_source, extra=invalid_arguments))

    def test_task_argument_admission_rejects_names_duplicates_and_invalid_files(self):
        source = "fn main(input: string) = input"
        marker = "SYNTHETIC_INVALID_TASK_INPUT"
        argument_file = self.root / "input.txt"
        argument_file.write_text(marker, encoding="utf-8")
        for arguments in (
            ("--arg", f"input={marker}", "--arg", "input=other"),
            ("--arg", f"input={marker}", "--arg-file", f"input={argument_file}"),
            ("--arg-file", f"input={argument_file}", "--arg", f"input={marker}"),
            ("--arg", marker),
            *(("--arg", f"{name}={marker}") for name in (
                "", "9input", "task.input", "body", "_lese_input", "a" * 65,
            )),
        ):
            with self.subTest(options=arguments[::2]):
                self.rejected(self.execute(source, extra=arguments), markers=(marker,))
        for payload in (marker.encode("utf-8") + b"\0", b"\xff\xfe" + marker.encode("utf-8")):
            argument_file.write_bytes(payload)
            self.rejected(self.execute(
                source, extra=("--arg-file", f"input={argument_file}"),
            ), markers=(marker,))

    def test_task_parameter_binding_failures_never_publish_a_partial_result(self):
        marker = "SYNTHETIC_TASK_BINDING_NO_PARTIAL_RESULT"
        source = f'''fn main(input: string) = bind(
            edited: suzaku.draft.replace(text: "{marker}", revision: 0),
            body: input
        )'''
        for case, invalid_source, arguments in (
            ("missing", source, ()),
            ("unknown", source, ("--arg", "input=hello", "--arg", "other=value")),
            ("wrong_type", source.replace("input: string", "input: integer"),
             ("--arg", "input=42")),
        ):
            with self.subTest(case=case):
                self.rejected(self.execute(
                    invalid_source, grants=(EDIT,), extra=arguments,
                ), code="leselang_worker_rejected", markers=(marker,))
        # The same admitted source and argument can perform its authorized edit.
        report = self.success(self.execute(
            source, grants=(EDIT,), extra=("--arg", "input=hello"),
        ), effects=1, revision=1)
        self.assertEqual(report["seed"], marker)
        self.result(report, "string", "hello")

    def test_task_arguments_cannot_grant_edits_in_direct_or_cold_branches(self):
        marker = "SYNTHETIC_TASK_INPUT_WITHOUT_EDIT_GRANT"
        direct = "fn main(input: string) = suzaku.draft.append(text: input, revision: 0)"
        cold = '''fn main(input: string) = choose(
            when: false,
            then: suzaku.draft.append(text: input, revision: 0),
            otherwise: 42
        )'''
        for source in (direct, cold):
            with self.subTest(cold=source == cold):
                self.rejected(self.execute(
                    source, text="hel", grants=(READ,), extra=("--arg", f"input={marker}"),
                ), code="leselang_worker_rejected", markers=(marker,))
        report = self.success(self.execute(
            cold, text="hel", grants=(EDIT,), extra=("--arg", f"input={marker}"),
        ), effects=0, revision=0)
        self.assertEqual(report["seed"], "hel")
        self.result(report, "integer", "42")

    def test_observation_declarations_append_exact_revision_fenced_read_types(self):
        for target in ("local", "native"):
            with self.subTest(target=target):
                process = self.invoke(["describe", "--target", target])
                self.assertEqual(process.returncode, 0, "target discovery failed")
                self.assertEqual(process.stderr, b"", "target discovery emitted diagnostics")
                operations = self.object_json(process.stdout).get("operations", [])
                self.assertEqual(len(operations), 27 if target == "local" else 29)
                self.assertEqual(operations[18:21], METADATA_OPERATIONS,
                                 "existing metadata declarations moved or changed")
                self.assertEqual(operations[21:25], OBSERVATION_OPERATIONS,
                                 "fenced read signatures, order or authority differ")
                self.assertTrue(all(set(operation) == {
                    "name", "parameters", "result", "capability",
                } for operation in operations), "worker declaration has extra fields")

    def test_observation_three_languages_match_legacy_reads_at_one_revision(self):
        for language, text, candidate in (
            ("en", "hel", "hello"),
            ("zh-Hans", "nihao", "你好"),
            ("ja", "nihongo", "日本語"),
        ):
            preview = self.success(self.execute(
                "fn main() = suzaku.candidates.list()",
                text=text, language=language, grants=(READ,),
            ), effects=1, revision=0)
            index = preview["candidates"].index(candidate)
            for operation, binding in zip(OBSERVATION_OPERATIONS, ("listed", "kind", "source", "weight")):
                with self.subTest(language=language, operation=operation["name"]):
                    legacy = operation["name"].removesuffix("_at")
                    arguments = "" if binding == "listed" else f"index: {index}"
                    expected = self.success(self.execute(
                        f"fn main() = {legacy}({arguments})",
                        text=text, language=language, grants=(READ,),
                    ), effects=1, revision=0)["evaluator"]["result"]["value"]
                    source = f'''fn main() = bind(before: suzaku.revision(), body:
                        bind(listed: suzaku.candidates.list_at(revision: before), body:
                            bind(kind: suzaku.candidates.kind_at(index: {index}, revision: before), body:
                                bind(source: suzaku.candidates.source_at(index: {index}, revision: before), body:
                                    bind(weight: suzaku.candidates.weight_at(index: {index}, revision: before), body:
                                        {binding})))))'''
                    report = self.success(self.execute(
                        source, text=text, language=language, grants=(READ,),
                    ), effects=5, revision=0)
                    for field in ("language", "seed", "draft", "selected_index", "candidates"):
                        self.assertEqual(report[field], preview[field], f"read changed {field}")
                    self.result(report, operation["result"], expected)

    def test_observation_old_revision_rejects_after_edit_and_fresh_reply_succeeds(self):
        marker = "SYNTHETIC_FENCED_READ_NO_PARTIAL_RESULT"
        for operation in OBSERVATION_OPERATIONS:
            name = operation["name"]
            index = "index: 0, " if "index" in operation["parameters"] else ""
            for revision in ("before", "99"):
                with self.subTest(operation=name, stale=revision):
                    self.rejected(self.execute(f'''fn main() = bind(
                        before: suzaku.revision(), body: bind(
                            edited: suzaku.draft.replace(text: "{marker}", revision: before),
                            body: {name}({index}revision: {revision})
                        )
                    )''', text="hel", grants=(READ, EDIT)),
                        code="stale_revision", markers=(marker,))
            legacy = name.removesuffix("_at")
            arguments = "index: 0" if index else ""
            expected = self.success(self.execute(
                f"fn main() = {legacy}({arguments})", text="hello", grants=(READ,),
            ), effects=1, revision=0)["evaluator"]["result"]["value"]
            report = self.success(self.execute(f'''fn main() = bind(
                before: suzaku.revision(), body: bind(
                    edited: suzaku.draft.replace(text: "hello", revision: before),
                    body: {name}({index}revision: edited)
                )
            )''', text="hel", grants=(READ, EDIT)), effects=3, revision=1)
            self.assertEqual(report["seed"], "hello")
            self.assertEqual(report["selected_index"], 0)
            self.result(report, operation["result"], expected)

    def test_observation_rejects_invalid_revision_fields_and_candidate_indexes(self):
        for operation in OBSERVATION_OPERATIONS:
            name = operation["name"]
            index = "index: 0, " if "index" in operation["parameters"] else ""
            for arguments in (
                "", f'{index}revision: "00"', f'{index}revision: "0"',
                f"{index}revision: 0, unexpected: 0",
            ):
                with self.subTest(operation=name, arguments=arguments):
                    self.rejected(self.execute(
                        f"fn main() = {name}({arguments})", text="hel", grants=(READ,),
                    ), code="leselang_worker_rejected")
            # Legal integer expressions are canonicalized by the official
            # worker. Negative and over-u64 values still must not cross the
            # host's canonical nonnegative integer boundary.
            for revision in ("-1", "18446744073709551616"):
                with self.subTest(operation=name, revision=revision):
                    self.rejected(self.execute(
                        f"fn main() = {name}({index}revision: {revision})",
                        text="hel", grants=(READ,),
                    ))
            with self.subTest(operation=name, revision="future"):
                self.rejected(self.execute(
                    f"fn main() = {name}({index}revision: 1)", text="hel", grants=(READ,),
                ), code="stale_revision")
            if not index:
                report = self.success(self.execute(
                    f"fn main() = {name}(revision: 0)", grants=(READ,),
                ), effects=1, revision=0)
                self.result(report, "string_list", [])
                continue
            preview = self.success(self.execute(
                "fn main() = suzaku.candidates.list()", text="hel", grants=(READ,),
            ), effects=1, revision=0)
            for candidate_index in (len(preview["candidates"]), 999999):
                with self.subTest(operation=name, index=candidate_index):
                    self.rejected(self.execute(
                        f"fn main() = {name}(index: {candidate_index}, revision: 0)",
                        text="hel", grants=(READ,),
                    ), code="invalid_candidate_index")
            for candidate_index in ('"00"', "-1", "18446744073709551616"):
                with self.subTest(operation=name, index=candidate_index):
                    self.rejected(self.execute(
                        f"fn main() = {name}(index: {candidate_index}, revision: 0)",
                        text="hel", grants=(READ,),
                    ))
            with self.subTest(operation=name, candidates="empty"):
                self.rejected(self.execute(
                    f"fn main() = {name}(index: 0, revision: 0)", grants=(READ,),
                ), code="invalid_candidate_index")
            with self.subTest(operation=name, stale="checked before index"):
                self.rejected(self.execute(
                    f"fn main() = {name}(index: 999999, revision: 1)",
                    text="hel", grants=(READ,),
                ), code="stale_revision")

    def test_observation_requires_read_in_direct_edited_and_cold_branches(self):
        marker = "SYNTHETIC_FENCED_READ_WITHOUT_GRANT"
        for operation in OBSERVATION_OPERATIONS:
            name = operation["name"]
            index = "index: 0, " if "index" in operation["parameters"] else ""
            cold = f'''fn main() = choose(
                when: false,
                then: bind(observed: {name}({index}revision: 99), body: 42),
                otherwise: 42
            )'''
            for source in (
                f"fn main() = {name}({index}revision: 0)",
                f'''fn main() = bind(
                    edited: suzaku.draft.replace(text: "{marker}", revision: 0),
                    body: {name}({index}revision: edited)
                )''',
                cold,
            ):
                with self.subTest(operation=name, cold=source == cold):
                    self.rejected(self.execute(source, text="hel", grants=(EDIT,)),
                                  code="leselang_worker_rejected", markers=(marker,))
            report = self.success(self.execute(cold, text="hel", grants=(READ,)),
                                  effects=0, revision=0)
            self.assertEqual(report["seed"], "hel")
            self.assertEqual(report["selected_index"], 0)
            self.result(report, "integer", "42")

    def test_observation_example_reads_one_revision_without_editing(self):
        example = (Path(__file__).resolve().parent.parent / "examples" / "leselang"
                   / "candidate-observation.lese")
        source = example.read_text(encoding="utf-8")
        for language, text in (("en", "hel"), ("zh-Hans", "nihao"), ("ja", "nihongo")):
            with self.subTest(language=language):
                report = self.success(self.execute(
                    source, text=text, language=language, grants=(READ,),
                ), effects=5, revision=0)
                self.assertEqual(report["seed"], text)
                self.assertEqual(report["selected_index"], 0)
                self.result(report, "string_list", report["candidates"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tool", required=True, type=executable,
                        help="absolute path to the newly built suzaku_tool executable")
    parser.add_argument("--worker", required=True, type=executable,
                        help="absolute path to the pinned official LeseLang worker executable")
    arguments = parser.parse_args()
    global TOOL, WORKER
    TOOL, WORKER = arguments.tool, arguments.worker
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(LeselangIntegrationTests)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    expected = 65
    if result.testsRun != expected or result.skipped:
        print(f"Expected {expected} worker tests, ran {result.testsRun}, "
              f"skipped {len(result.skipped)}", file=sys.stderr)
        return 1
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main())
