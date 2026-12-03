#!/usr/bin/env python3
"""Real offline Suzaku CLI / official LeseLang worker-v4 interoperability.

Both executable paths are mandatory. Missing or incompatible workers fail; no
downloads, fallback evaluator, personal data, model, bus or desktop service is
used. Each invocation receives synthetic files in a private temporary directory.
The selected native executables are trusted code, not a security sandbox.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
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

    def test_00_describe_preserves_legacy_seven_and_discovers_eighteen_without_commit(self):
        process = self.invoke(["describe"])
        self.assertTrue(process.returncode == 0 and not process.stderr, "discovery failed")
        catalog = self.object_json(process.stdout)
        self.assertTrue(catalog.get("schema_version") == 1, "unexpected catalog schema")
        self.assertTrue(catalog.get("profile") == "lese.operations", "unexpected catalog profile")
        operations = catalog.get("operations", [])
        self.assertTrue(len(operations) == 18, "expected exactly eighteen local operations")
        self.assertEqual(operations[:7], LEGACY_OPERATIONS, "original declarations changed")
        declarations = {item.get("name"): item for item in operations}
        expected = {item["name"]: item for item in (*LEGACY_OPERATIONS, *EXTENDED_OPERATIONS)}
        self.assertEqual(declarations, expected, "operation signatures or grants differ")
        self.assertTrue(all("commit" not in name for name in declarations), "commit was exposed")

    def test_pure_integer_program_needs_no_capability(self):
        report = self.success(self.execute("fn main() = 42"), effects=0, revision=0)
        self.result(report, "integer", "42")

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

    def test_empty_observation_and_deletion_fail_with_explicit_codes(self):
        for source, grant, code in (
            ("fn main() = suzaku.candidates.selected()", READ, "no_candidates"),
            ("fn main() = suzaku.candidates.next(revision: 0)", EDIT, "no_candidates"),
            ("fn main() = suzaku.candidates.previous(revision: 0)", EDIT, "no_candidates"),
            ("fn main() = suzaku.draft.delete_last(revision: 0)", EDIT, "empty_draft"),
        ):
            with self.subTest(source=source):
                self.rejected(self.execute(source, grants=(grant,)), code=code)

    def test_every_new_operation_still_requires_its_declared_capability(self):
        for operation in EXTENDED_OPERATIONS:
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
        ):
            with self.subTest(source=source):
                self.rejected(self.execute(source, text="hel", grants=(EDIT,)), code="stale_revision")

    def test_append_budget_and_control_rejection_do_not_publish_a_partial_draft(self):
        for text, fragment in (("x" * 256, "y"), ("😀" * 256, "x"), ("hel", "\n")):
            source = ("fn main() = suzaku.draft.append(text: "
                      + json.dumps(fragment, ensure_ascii=False) + ", revision: 0)")
            with self.subTest(scalars=len(text), fragment=repr(fragment)):
                self.rejected(self.execute(source, text=text, grants=(EDIT,)), code="invalid_draft")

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
    return 0 if result.wasSuccessful() and result.testsRun == 26 else 1


if __name__ == "__main__":
    raise SystemExit(main())
