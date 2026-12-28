#!/usr/bin/env python3
"""Stdlib-only tensor fixtures and read-only architecture documentation checks."""
import copy
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import re
import runpy
import shlex
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout


sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "functional_tensor", Path(__file__).with_name("functional-tensor.py"))
TENSOR = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(TENSOR)


class TensorTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="suzaku-tensor-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        for name, content in (("src/core.rs", "fn core() {}\n"),
                              ("tests/core.rs", "test\n"), ("docs/run.md", "evidence\n")):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        self.data = {
            "schema_version": 1,
            "snapshot": {"date": "2026-10-03", "head": "baseline", "dirty": True,
                         "source_sha256": "", "note": "Static fixture snapshot"},
            "semantics": {
                "axes": "Architecture, function, implementation, criterion",
                "missing": "Missing coordinates and null are not zero",
                "score_zero": "Explicitly absent or failed",
                "aggregation": "No averages",
                "evidence": "History does not certify today's snapshot",
                "coverage": "Declared relationships only",
                "exclusions": ["No implicit current delivery"]
            },
            "architectures": [{"id": "A01", "title": "Core"}],
            "criteria": [{"id": key, "title": key,
                          "levels": [f"level {number}" for number in range(5)]}
                         for key in TENSOR.CRITERIA],
            "implementations": [{"id": "core", "a": "A01", "title": "Engine",
                                 "scope": "Unit fixture", "paths": ["src/core.rs"],
                                 "tests": ["tests/core.rs"]}],
            "functions": [{"id": "F01", "title": "Input", "parents": []}],
            "evidence": [{"id": "E01", "kind": "source", "paths": ["src/core.rs"],
                          "scope": "Static", "note": "Not an execution claim"}],
            "cells": [{"a": "A01", "f": "F01", "i": "core", "m": [2, 2, None, 0],
                       "evidence": ["E01"], "limit": "No real desktop acceptance"}],
        }
        self.refresh_digest()

    def refresh_digest(self):
        self.data["snapshot"]["source_sha256"] = TENSOR.source_digest(self.data, self.root)

    def invalid(self, pattern):
        with self.assertRaisesRegex(TENSOR.TensorError, pattern):
            TENSOR.validate(self.data, self.root)

    def enable_relations(self):
        self.data["schema_version"] = 2
        self.data["relations"] = [{
            "id": "R01", "kind": "hard", "scope": "Bounded fixture route",
            "functions": ["F01"],
            "producer": {"project": "Suzaku-map", "component": "core", "revision": None},
            "consumer": {"project": "External project", "component": "view", "revision": None},
            "contract": {"id": "fixture-v1", "version": "1", "paths": ["docs/run.md"]},
            "authority": {"state_owner": "core", "grant_owner": "user",
                          "completion": "Explicit result receipt"},
            "prerequisites": [], "state": "preview",
            "evidence": [{"ref": "E01", "category": "I", "scope": "Source connection only"}],
            "gaps": ["No real environment acceptance"], "next_gate": "Review fixture scope",
            "owner": None, "reviewer": None, "last_verified": None, "adr": [],
        }]
        return self.data["relations"][0]

    def add_relation(self, identifier):
        item = copy.deepcopy(self.data["relations"][0])
        item["id"] = identifier
        item["consumer"]["component"] = identifier
        self.data["relations"].append(item)
        return item

    def test_valid_dirty_snapshot_preserves_null_distinct_from_zero(self):
        TENSOR.validate(self.data, self.root)
        entries = list(TENSOR.coo(self.data))
        self.assertEqual([entry["m"] for entry in entries], ["I", "T", "V", "O"])
        self.assertIsNone(entries[2]["value"])
        self.assertEqual(entries[3]["value"], 0)
        self.assertIsNone(TENSOR.slice_cells(self.data, "F01")[0]["m"]["V"])

    def test_duplicate_coordinates_are_rejected(self):
        self.data["cells"].append(copy.deepcopy(self.data["cells"][0]))
        self.invalid("duplicate coordinate")

    def test_catalog_ids_are_unique_within_each_axis(self):
        for name in ("architectures", "criteria", "implementations", "functions", "evidence"):
            with self.subTest(catalog=name):
                original = self.data[name][:]
                self.data[name].append(copy.deepcopy(self.data[name][0]))
                self.invalid("duplicate id")
                self.data[name] = original

    def test_catalog_ids_cannot_collide_across_slice_axes(self):
        original = copy.deepcopy(self.data)
        for catalog, collision in (("architectures", "F01"),
                                   ("architectures", "core"),
                                   ("implementations", "F01")):
            with self.subTest(catalog=catalog, collision=collision):
                self.data = copy.deepcopy(original)
                self.data[catalog][0]["id"] = collision
                self.invalid("axis catalog collision")

    def test_evidence_and_criteria_keep_separate_id_namespaces(self):
        self.data["evidence"][0]["id"] = "F01"
        self.data["cells"][0]["evidence"] = ["F01"]
        self.data["architectures"][0]["id"] = "I"
        self.data["implementations"][0]["a"] = "I"
        self.data["cells"][0]["a"] = "I"
        TENSOR.validate(self.data, self.root)
        self.assertEqual(len(TENSOR.slice_cells(self.data, "I")), 1)

    def test_dangling_cell_ids_and_evidence_are_rejected(self):
        for field in ("a", "f", "i"):
            with self.subTest(field=field):
                original = self.data["cells"][0][field]
                self.data["cells"][0][field] = "missing"
                self.invalid("unknown")
                self.data["cells"][0][field] = original
        self.data["cells"][0]["evidence"] = ["missing"]
        self.invalid("unknown evidence")

    def test_implementation_architecture_must_match_cell(self):
        self.data["architectures"].append({"id": "A02", "title": "Host"})
        self.data["cells"][0]["a"] = "A02"
        self.invalid("architecture does not match")
        self.data["cells"][0]["a"] = "A01"
        self.data["implementations"][0]["a"] = "missing"
        self.invalid("unknown architecture")

    def test_scores_are_integers_or_null_never_booleans(self):
        for invalid in (True, False, -1, 5, 2.0, "2"):
            with self.subTest(value=invalid):
                self.data["cells"][0]["m"][0] = invalid
                self.invalid("integer 0..4 or null")
        self.data["cells"][0]["m"][0] = None
        TENSOR.validate(self.data, self.root)

    def test_high_scores_require_referenced_evidence_of_the_right_kind(self):
        original = copy.deepcopy(self.data)
        for position, value, kind in ((1, 3, "historical_run"),
                                      (3, 1, "delivery_contract"),
                                      (3, 2, "delivery_contract")):
            with self.subTest(kind=kind):
                self.data = copy.deepcopy(original)
                self.data["cells"][0]["m"][position] = value
                self.invalid(f"requires {kind}")
                self.data["evidence"].append({"id": "E02", "kind": kind,
                                             "paths": ["docs/run.md"], "scope": "Fixture",
                                             "note": "Exact controlled scope"})
                self.invalid(f"requires {kind}")
                self.data["cells"][0]["evidence"].append("E02")
                TENSOR.validate(self.data, self.root)

    def test_history_and_contracts_cannot_claim_current_snapshot_high_scores(self):
        for number, kind in enumerate(("historical_run", "manual_acceptance", "delivery_contract"), 2):
            identifier = f"E{number:02}"
            self.data["evidence"].append({"id": identifier, "kind": kind,
                                         "paths": ["docs/run.md"], "scope": "Historical fixture",
                                         "note": "Not current snapshot acceptance"})
            self.data["cells"][0]["evidence"].append(identifier)
        original = self.data["cells"][0]["m"][:]
        for position, value in ((0, 4), (1, 4), (2, 1), (2, 4), (3, 3), (3, 4)):
            with self.subTest(criterion=TENSOR.CRITERIA[position], value=value):
                self.data["cells"][0]["m"] = original[:]
                self.data["cells"][0]["m"][position] = value
                self.invalid("schema v1 cannot verify current-snapshot")

    def test_semantics_and_snapshot_notes_are_validated(self):
        self.data["snapshot"]["note"] = ""
        self.invalid("snapshot.note")
        self.data["snapshot"]["note"] = "No current acceptance"
        self.data["semantics"]["missing"] = False
        self.invalid("semantics.missing")
        self.data["semantics"]["missing"] = "Unknown is not zero"
        self.data["semantics"]["exclusions"] = [1]
        self.invalid("semantics.exclusions")

    def test_unknown_evidence_kind_and_empty_paths_are_rejected(self):
        self.data["evidence"][0]["kind"] = "trust_me"
        self.invalid("unknown kind")
        self.data["evidence"][0]["kind"] = "source"
        self.data["evidence"][0]["paths"] = []
        self.invalid("must cite a file")

    def test_paths_reject_parent_absolute_windows_missing_and_directories(self):
        for name in ("../outside", str(self.root / "src/core.rs"),
                     "C:/outside.txt", "..\\outside", "missing.rs", "src"):
            with self.subTest(path=name):
                self.data["implementations"][0]["paths"] = [name]
                self.invalid("path")

    def test_symlink_escape_is_rejected_but_internal_file_link_is_safe(self):
        with tempfile.TemporaryDirectory(prefix="suzaku-tensor-outside-") as outside:
            target = Path(outside) / "outside.txt"
            target.write_text("outside", encoding="utf-8")
            (self.root / "escape").symlink_to(target)
            self.data["implementations"][0]["paths"] = ["escape"]
            self.invalid("symlink escapes")
        (self.root / "inside").symlink_to(self.root / "src/core.rs")
        self.data["implementations"][0]["paths"] = ["inside"]
        self.refresh_digest()
        TENSOR.validate(self.data, self.root)

    def test_digest_uses_sorted_unique_source_and_test_paths_not_evidence(self):
        expected = hashlib.sha256()
        for name in ("src/core.rs", "tests/core.rs"):
            content_hash = hashlib.sha256((self.root / name).read_bytes()).hexdigest().encode("ascii")
            expected.update(name.encode() + b"\0" + content_hash)
        self.assertEqual(TENSOR.source_digest(self.data, self.root), expected.hexdigest())
        self.data["implementations"][0]["paths"].extend(["tests/core.rs", "src/core.rs"])
        self.assertEqual(TENSOR.source_digest(self.data, self.root), expected.hexdigest())
        (self.root / "docs/run.md").write_text("new evidence", encoding="utf-8")
        self.assertEqual(TENSOR.source_digest(self.data, self.root), expected.hexdigest())
        (self.root / "src/core.rs").write_text("changed source", encoding="utf-8")
        self.invalid("digest drift")

    def test_digest_frames_adversarial_content_and_path_boundaries(self):
        first = {"a": b"foo", "b": b"b\0bar"}
        second = {"a": b"foob\0", "b": b"bar"}

        def old_unframed_bytes(contents):
            return b"".join(name.encode() + b"\0" + contents[name] for name in sorted(contents))

        self.assertEqual(old_unframed_bytes(first), old_unframed_bytes(second))
        self.data["implementations"][0]["paths"] = ["a", "b"]
        self.data["implementations"][0]["tests"] = []
        digests = []
        for contents in (first, second):
            for name, content in contents.items():
                (self.root / name).write_bytes(content)
            digests.append(TENSOR.source_digest(self.data, self.root))
        self.assertNotEqual(*digests)

    def test_parent_references_cycles_and_missing_cells_are_rejected(self):
        self.data["functions"][0]["parents"] = ["F99"]
        self.invalid("unknown parent")
        self.data["functions"][0]["parents"] = ["F01"]
        self.invalid("parent cycle")
        self.data["functions"][0]["parents"] = []
        self.data["functions"].append({"id": "F69", "title": "Future", "parents": ["F01"]})
        self.invalid("functions without cells")
        cell = copy.deepcopy(self.data["cells"][0])
        cell["f"] = "F69"
        self.data["cells"].append(cell)
        TENSOR.validate(self.data, self.root)

    def test_fixed_criteria_order_and_snapshot_types(self):
        self.data["criteria"].reverse()
        self.invalid("ordered I, T, V, O")
        self.data["criteria"].reverse()
        self.data["snapshot"]["dirty"] = 1
        self.invalid("expected a boolean")
        self.data["snapshot"]["dirty"] = True
        self.data["schema_version"] = True
        self.invalid("integer 1")

    def test_slice_by_any_axis_and_unknown_id(self):
        for identifier in ("F01", "A01", "core"):
            result = TENSOR.slice_cells(self.data, identifier)
            self.assertEqual(len(result), 1)
            self.assertEqual(result[0]["paths"], ["src/core.rs"])
            self.assertEqual(result[0]["evidence"][0]["id"], "E01")
        with self.assertRaisesRegex(TENSOR.TensorError, "unknown"):
            TENSOR.slice_cells(self.data, "missing")

    def test_impact_preserves_file_roles_and_prefers_the_smaller_scope(self):
        extra = copy.deepcopy(self.data["implementations"][0])
        extra.update(id="edit", title="Edit")
        self.data["implementations"][0]["paths"].append("docs/run.md")
        self.data["implementations"].append(extra)
        self.data["cells"].append(dict(self.data["cells"][0], i="edit"))
        self.refresh_digest()
        TENSOR.validate(self.data, self.root)
        before = copy.deepcopy(self.data)
        report = TENSOR.impact(self.data, ["tests/core.rs", "src/core.rs", "tests/core.rs"])
        self.assertEqual(report["query"], ["src/core.rs", "tests/core.rs"])
        self.assertEqual([m["id"] for m in report["implementations"]], ["edit", "core"])
        for item in report["implementations"]:
            self.assertEqual(item["source_hits"], ["src/core.rs"])
            self.assertEqual(item["test_hits"], ["tests/core.rs"])
            self.assertEqual(item["tests"], ["tests/core.rs"])
            self.assertEqual(item["architecture"], "A01")
            self.assertEqual(item["functions"], ["F01"])
        self.assertEqual(report["contracts"], [])
        self.assertEqual(report["dependent_ids"], [])
        self.assertEqual(self.data, before)

    def test_impact_follows_direct_contract_paths_and_only_their_downstream_edges(self):
        first = self.enable_relations()
        first["contract"]["paths"] = ["src/core.rs"]
        self.add_relation("R02")["contract"]["paths"] = ["docs/run.md"]
        for key, needs in (("R03", ["R01"]), ("R04", ["R01", "R02"]), ("R05", ["R03", "R04"])):
            item = self.add_relation(key)
            item["contract"]["paths"] = ["tests/core.rs"]
            item["prerequisites"] = needs
        self.data["relations"].reverse()
        TENSOR.validate(self.data, self.root)
        report = TENSOR.impact(self.data, ["src/core.rs"])
        self.assertEqual([c["id"] for c in report["contracts"]], ["R01"])
        self.assertEqual(report["dependent_ids"], ["R05", "R04", "R03"])
        self.assertNotIn("evidence", report)
        report = TENSOR.impact(self.data, ["docs/run.md"])
        self.assertEqual(report["implementations"], [])
        self.assertEqual(report["dependent_ids"], ["R05", "R04"])
        report = TENSOR.impact(self.data, ["tests/core.rs", "src/core.rs"])
        self.assertEqual(report["dependent_ids"], [])

    def test_impact_needs_every_path_to_be_declared_and_ignores_evidence_only_files(self):
        self.data["evidence"][0]["paths"].append("docs/run.md")
        for query in ([], [""], ["core.rs"], ["src/core.rs", "missing"], ["docs/run.md"],
                      ["../src/core.rs"], ["src/*.rs"], [str(self.root / "src/core.rs")]):
            with self.subTest(query=query), self.assertRaisesRegex(TENSOR.TensorError, "impact:"):
                TENSOR.impact(self.data, query)

    def test_impact_helps_during_edits_without_passing_the_digest_gate(self):
        path = self.root / "docs/functional-tensor.json"
        path.write_text(json.dumps(self.data), encoding="utf-8")
        before = path.read_bytes()
        base = ["--root", str(self.root)]
        for current in (True, False):
            if not current:
                (self.root / "src/core.rs").write_text("changed", encoding="utf-8")
            with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()) as err:
                self.assertEqual(TENSOR.main(base + ["--impact", "src/core.rs"]), 0 if current else 1)
            self.assertIs(json.loads(out.getvalue())["source_matches_snapshot"], current)
            self.assertEqual("digest drift" in err.getvalue(), not current)
            self.assertEqual(path.read_bytes(), before)
        with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()):
            self.assertEqual(TENSOR.main(base + ["--check"]), 1)
            self.assertEqual(out.getvalue(), "")

    def test_trace_a_feature_without_relations_preserves_unknowns(self):
        result = TENSOR.trace(self.data, "F01")
        self.assertEqual(result["features"], self.data["functions"])
        self.assertEqual(result["cells"], self.data["cells"])
        self.assertEqual(result["evidence"], self.data["evidence"])
        self.assertEqual(result["relations"], [])
        self.assertEqual(result["prerequisite_ids"], [])
        self.assertEqual(result["cells"][0]["m"], [2, 2, None, 0])
        for identifier in ("A01", "core", "R01", "missing"):
            with self.assertRaisesRegex(TENSOR.TensorError, "unknown"):
                TENSOR.trace(self.data, identifier)

    def test_trace_distinguishes_decomposition_from_shared_prerequisites(self):
        first = self.enable_relations()
        self.data["functions"].append({"id": "F02", "title": "Child", "parents": ["F01"]})
        self.data["cells"].append(dict(self.data["cells"][0], f="F02", evidence=[]))
        self.data["evidence"].append(dict(self.data["evidence"][0], id="E02"))
        second = self.add_relation("R02")
        second["prerequisites"] = ["R01"]
        for key in ("R03", "R04"):
            child = self.add_relation(key)
            child.update(functions=["F02"], prerequisites=["R02", "R01"])
            child["evidence"][0]["ref"] = "E02"
        TENSOR.validate(self.data, self.root)
        self.assertEqual(TENSOR.trace(self.data, "F01")["relations"], [first, second])
        self.assertEqual(TENSOR.trace(self.data, "F01")["prerequisite_ids"], [])
        result = TENSOR.trace(self.data, "F02")
        self.assertEqual(result["prerequisite_ids"], ["R01", "R02"])
        self.assertEqual(result["relations"], self.data["relations"][2:])
        self.assertEqual(result["cells"], self.data["cells"][1:])
        self.assertEqual(result["evidence"], self.data["evidence"][1:])

    def test_trace_a_plan_never_borrows_implementation_or_test_results(self):
        item = self.enable_relations()
        self.data["evidence"].append(dict(self.data["evidence"][0], id="E02", scope="Design"))
        item.update(kind="research", state="planned",
                    evidence=[{"ref": "E02", "category": "D", "scope": "Proposal only"}])
        TENSOR.validate(self.data, self.root)
        result = TENSOR.trace(self.data, "R01")
        self.assertEqual(result["relations"], [item])
        self.assertEqual(result["features"], self.data["functions"])
        self.assertEqual(result["cells"], [])
        self.assertEqual(result["evidence"], self.data["evidence"][1:])

    def test_trace_cli_checks_digest_before_printing_and_never_writes(self):
        self.enable_relations()
        path = self.root / "docs/functional-tensor.json"
        path.write_text(json.dumps(self.data), encoding="utf-8")
        before = path.read_bytes()
        base = ["--root", str(self.root), "--trace"]
        for key in ("F01", "R01"):
            with redirect_stdout(io.StringIO()) as output:
                self.assertEqual(TENSOR.main(base + [key]), 0)
            self.assertEqual(json.loads(output.getvalue()), TENSOR.trace(self.data, key))
        for key, message in (("R99", "unknown"), ("F01", "digest drift")):
            if key == "F01":
                (self.root / "src/core.rs").write_text("changed", encoding="utf-8")
            with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()) as error:
                self.assertEqual(TENSOR.main(base + [key]), 1)
            self.assertEqual(out.getvalue(), "")
            self.assertIn(message, error.getvalue())
        self.assertEqual(path.read_bytes(), before)

    def test_cli_default_check_digest_and_coo_are_read_only(self):
        path = self.root / "docs/functional-tensor.json"
        path.write_text(json.dumps(self.data), encoding="utf-8")
        before = path.read_bytes()
        base = ["--root", str(self.root)]
        for flags in ([], ["--check"], ["--digest"], ["--coo"], ["--slice", "F01"]):
            with self.subTest(flags=flags), redirect_stdout(io.StringIO()) as output:
                self.assertEqual(TENSOR.main(base + flags), 0)
                self.assertTrue(output.getvalue())
                self.assertEqual(path.read_bytes(), before)
        self.data["snapshot"]["source_sha256"] = ""
        path.write_text(json.dumps(self.data), encoding="utf-8")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(TENSOR.main(base + ["--digest"]), 0)
        with redirect_stderr(io.StringIO()) as error:
            self.assertEqual(TENSOR.main(base), 1)
        self.assertIn("source_sha256", error.getvalue())

    def test_duplicate_json_fields_are_not_silently_overwritten(self):
        path = self.root / "duplicate.json"
        path.write_text('{"schema_version": 1, "schema_version": 1}', encoding="utf-8")
        with redirect_stderr(io.StringIO()) as error:
            self.assertEqual(TENSOR.main(["--root", str(self.root), "--data", str(path)]), 1)
        self.assertIn("duplicate object field", error.getvalue())

    def test_v2_adds_relations_without_changing_v1_cells_or_digest(self):
        before = copy.deepcopy(self.data)
        item = self.enable_relations()
        TENSOR.validate(self.data, self.root)
        self.assertEqual(self.data["cells"], before["cells"])
        self.assertEqual(TENSOR.source_digest(self.data, self.root),
                         before["snapshot"]["source_sha256"])
        self.assertIsNone(item["last_verified"])
        self.assertIsNone(item["owner"])
        self.assertEqual(TENSOR.relation(self.data, "R01"), item)
        self.data["relations"] = []
        TENSOR.validate(self.data, self.root)
        with self.assertRaisesRegex(TENSOR.TensorError, "unknown relation"):
            TENSOR.relation(self.data, "R01")

    def test_v2_requires_relations_while_v1_rejects_them(self):
        self.data["schema_version"] = 2
        self.invalid("missing fields.*relations")
        self.data["relations"] = []
        self.data["schema_version"] = 1
        self.invalid("unknown fields.*relations")
        for version in (0, 3, True, "2", 2.0):
            with self.subTest(version=version):
                self.data["schema_version"] = version
                self.invalid("expected integer 1 or 2")

    def test_v2_relation_ids_are_unique_well_formed_and_do_not_collide(self):
        item = self.enable_relations()
        for identifier in ("R1", "F01", "R１２", "r01", "R01-extra"):
            with self.subTest(identifier=identifier):
                item["id"] = identifier
                self.invalid("R-number|collides")
        item["id"] = "R01"
        self.data["relations"].append(copy.deepcopy(item))
        self.invalid("duplicate id")
        self.data["relations"].pop()
        for catalog, entry in (("architectures", {"id": "R01", "title": "Collision"}),
                               ("evidence", dict(self.data["evidence"][0], id="R01"))):
            with self.subTest(catalog=catalog):
                self.data[catalog].append(entry)
                self.invalid("collides")
                self.data[catalog].pop()

    def test_v2_relation_function_refs_are_nonempty_unique_and_known(self):
        item = self.enable_relations()
        for functions, error in (([], "must not be empty"), (["F01", "F01"], "duplicate reference"),
                                 (["F99"], "unknown function"), ([None], "nonempty string")):
            with self.subTest(functions=functions):
                item["functions"] = functions
                self.invalid(error)

    def test_v2_exact_relation_object_fields_reject_omissions_and_extras(self):
        self.enable_relations()
        original = copy.deepcopy(self.data)
        for key, required in ((None, "scope"), ("producer", "revision"),
                              ("consumer", "project"), ("contract", "version"),
                              ("authority", "completion"), ("evidence", "scope")):
            for extra in (False, True):
                with self.subTest(key=key, extra=extra):
                    self.data = copy.deepcopy(original)
                    item = self.data["relations"][0]
                    target = item if key is None else item[key]
                    if key == "evidence":
                        target = target[0]
                    if extra:
                        target["unexpected"] = "value"
                    else:
                        del target[required]
                    self.invalid("unknown fields" if extra else "missing fields")

    def test_v2_endpoints_allow_external_components_but_require_full_revisions(self):
        item = self.enable_relations()
        for side in ("producer", "consumer"):
            for revision in ("", "abc123", "A" * 40, "g" * 40, "a" * 39, "a" * 41, 1, True):
                with self.subTest(side=side, revision=revision):
                    item[side]["revision"] = revision
                    self.invalid("revision: expected null or 40 lowercase hex digits")
            item[side]["revision"] = "1a" * 20
            TENSOR.validate(self.data, self.root)
            for field in ("project", "component"):
                original = item[side][field]
                item[side][field] = " "
                self.invalid("nonempty string")
                item[side][field] = original

    def test_v2_contract_requires_scoped_file_and_optional_version(self):
        item = self.enable_relations()
        item["contract"]["version"] = None
        TENSOR.validate(self.data, self.root)
        for version in ("", " ", 1, False):
            item["contract"]["version"] = version
            self.invalid("contract.version: expected a nonempty string")
        item["contract"]["version"] = "v1"
        for paths, error in (([], "must cite a file"), (["missing.md"], "path"),
                             (["../outside"], "path"), (["docs"], "regular file")):
            with self.subTest(paths=paths):
                item["contract"]["paths"] = paths
                self.invalid(error)

    def test_v2_duplicate_edges_ignore_changes_to_revision_and_description(self):
        item = self.enable_relations()
        duplicate = copy.deepcopy(item)
        duplicate["id"] = "R02"
        duplicate["scope"] = "Another description of the same edge"
        duplicate["producer"]["revision"] = "a" * 40
        self.data["relations"].append(duplicate)
        self.invalid("duplicate edge")
        for kind in ("soft", "research"):
            duplicate["kind"] = kind
            self.invalid("duplicate edge")
        duplicate["contract"]["id"] = "another-contract"
        TENSOR.validate(self.data, self.root)
        duplicate["contract"]["id"] = item["contract"]["id"]
        duplicate["producer"], duplicate["consumer"] = duplicate["consumer"], duplicate["producer"]
        TENSOR.validate(self.data, self.root)

    def test_v2_prerequisites_are_known_unique_and_acyclic(self):
        first = self.enable_relations()
        second = self.add_relation("R02")
        for prerequisites, error in ((["R99"], "unknown prerequisite"),
                                    (["R01"], "self prerequisite"),
                                    (["R02", "R02"], "duplicate reference")):
            first["prerequisites"] = prerequisites
            self.invalid(error)
        first["prerequisites"] = ["R02"]
        second["prerequisites"] = ["R01"]
        self.invalid("prerequisite cycle")
        second["prerequisites"] = []
        third = self.add_relation("R03")
        third["prerequisites"] = ["R01", "R02"]
        TENSOR.validate(self.data, self.root)

    def test_v2_evidence_category_kind_matrix(self):
        item = self.enable_relations()
        item["state"] = "planned"
        for side in ("producer", "consumer"):
            item[side]["revision"] = "a" * 40
        for kind in sorted(TENSOR.EVIDENCE_KINDS):
            self.data["evidence"][0]["kind"] = kind
            for category, kinds in TENSOR.RELATION_CATEGORIES.items():
                with self.subTest(kind=kind, category=category):
                    item["evidence"] = [{"ref": "E01", "category": category, "scope": "Fixture"}]
                    if kind in kinds:
                        TENSOR.validate(self.data, self.root)
                    else:
                        self.invalid(f"category {category} does not allow evidence kind {kind}")

    def test_v2_evidence_refs_scopes_and_bindings_are_checked(self):
        item = self.enable_relations()
        original = copy.deepcopy(item["evidence"])
        for field, value, error in (("ref", "E99", "unknown evidence"),
                                    ("category", "Z", "unknown evidence category"),
                                    ("scope", "", "nonempty string")):
            item["evidence"] = copy.deepcopy(original)
            item["evidence"][0][field] = value
            self.invalid(error)
        item["evidence"] = original + copy.deepcopy(original)
        self.invalid("duplicate evidence binding")

    def test_v2_nonplanned_states_require_implementation_evidence(self):
        item = self.enable_relations()
        for state in ("implemented", "preview"):
            item["state"] = state
            item["evidence"] = [{"ref": "E01", "category": "D", "scope": "Design only"}]
            self.invalid("nonplanned relation requires I evidence")
            item["evidence"][0]["category"] = "I"
            TENSOR.validate(self.data, self.root)
        item["state"] = "planned"
        item["evidence"] = []
        TENSOR.validate(self.data, self.root)

    def test_v2_x_and_f_observations_require_both_endpoint_revisions(self):
        item = self.enable_relations()
        self.data["evidence"].append({"id": "E02", "kind": "manual_acceptance",
                                      "paths": ["docs/run.md"], "scope": "Fixture", "note": "History"})
        for category in ("X", "F"):
            item["evidence"] = [{"ref": "E01", "category": "I", "scope": "Source"},
                                {"ref": "E02", "category": category, "scope": "Historical observation"}]
            for revisions in ((None, None), ("a" * 40, None), (None, "b" * 40)):
                for side, revision in zip(("producer", "consumer"), revisions):
                    item[side]["revision"] = revision
                self.invalid("X/F evidence requires producer and consumer revisions")
            item["producer"]["revision"], item["consumer"]["revision"] = "a" * 40, "b" * 40
            TENSOR.validate(self.data, self.root)

    def test_v2_observations_do_not_promote_state_or_scores_or_lift_caps(self):
        item = self.enable_relations()
        item["state"] = "planned"
        item["producer"]["revision"], item["consumer"]["revision"] = "a" * 40, "b" * 40
        self.data["evidence"].extend([
            {"id": "E02", "kind": "historical_run", "paths": ["docs/run.md"],
             "scope": "Fixture", "note": "History"},
            {"id": "E03", "kind": "manual_acceptance", "paths": ["docs/run.md"],
             "scope": "Fixture", "note": "History"},
        ])
        item["evidence"] = [{"ref": reference, "category": category, "scope": "Historical observation"}
                            for reference, category in (("E02", "R"), ("E02", "A"),
                                                        ("E03", "X"), ("E03", "F"))]
        original = copy.deepcopy(self.data)
        TENSOR.validate(self.data, self.root)
        self.assertEqual(self.data, original)
        for position, value in ((0, 4), (1, 4), (2, 1), (2, 4), (3, 3), (3, 4)):
            self.data["cells"][0]["m"] = original["cells"][0]["m"][:]
            self.data["cells"][0]["m"][position] = value
            self.invalid("schema v2 cannot verify current-snapshot")

    def test_v2_relation_metadata_is_explicit_and_typed(self):
        self.enable_relations()
        original = copy.deepcopy(self.data)
        for field, value in (("scope", ""), ("kind", "unknown"), ("state", "accepted"),
                             ("next_gate", ""), ("owner", " "), ("reviewer", False),
                             ("gaps", [None]), ("adr", "not-an-array"),
                             ("last_verified", "2026-02-30"), ("last_verified", "20261207"),
                             ("last_verified", 20261207)):
            with self.subTest(field=field, value=value):
                self.data = copy.deepcopy(original)
                self.data["relations"][0][field] = value
                self.invalid("nonempty string|unknown relation|expected an array|YYYY-MM-DD")
        self.data = copy.deepcopy(original)
        item = self.data["relations"][0]
        item.update(owner="Team owner", reviewer="Named reviewer", last_verified="2026-12-07",
                    gaps=[], adr=["ADR-fixture"])
        TENSOR.validate(self.data, self.root)

    def test_v2_relation_cli_queries_are_read_only_and_v1_has_no_relations(self):
        item = self.enable_relations()
        path = self.root / "docs/functional-tensor.json"
        path.write_text(json.dumps(self.data), encoding="utf-8")
        before = path.read_bytes()
        for flags, expected in ((["--relations"], [item]), (["--relation", "R01"], item)):
            with redirect_stdout(io.StringIO()) as output:
                self.assertEqual(TENSOR.main(["--root", str(self.root), *flags]), 0)
            self.assertEqual(json.loads(output.getvalue()), expected)
            self.assertEqual(path.read_bytes(), before)
        with redirect_stderr(io.StringIO()) as error:
            self.assertEqual(TENSOR.main(["--root", str(self.root), "--relation", "R99"]), 1)
        self.assertIn("unknown relation", error.getvalue())
        self.data["schema_version"] = 1
        del self.data["relations"]
        path.write_text(json.dumps(self.data), encoding="utf-8")
        before = path.read_bytes()
        with redirect_stdout(io.StringIO()) as output:
            self.assertEqual(TENSOR.main(["--root", str(self.root), "--relations"]), 0)
        self.assertEqual(json.loads(output.getvalue()), [])
        self.assertEqual(path.read_bytes(), before)


class RepositoryArchitectureTests(unittest.TestCase):
    """Keep current summaries in sync; never rewrite historical evidence."""

    @classmethod
    def setUpClass(cls):
        cls.root = Path(__file__).resolve().parent.parent
        cls.data = json.loads((cls.root / "docs/functional-tensor.json").read_text(encoding="utf-8"))
        cls.document = (cls.root / "docs/functional-network.md").read_text(encoding="utf-8")

    def test_lese_setup_and_contracts_follow_the_registered_worker(self):
        # Registration and build source are different commits. Discovery bytes
        # can stay identical across releases, so they cannot identify the pin.
        pin = json.loads((self.root / "scripts/leselang-worker.json").read_bytes())
        version = pin["project_version"]
        source = pin["source_revision"]
        contracts = {r["id"]: r["producer"] for r in self.data["relations"]}
        for name in ("R10", "R11"):
            with self.subTest(contract=name):
                self.assertEqual(contracts[name]["project"], "LeseLang")
                self.assertEqual(contracts[name]["revision"], source)
        worker = next(item for item in self.data["implementations"] if item["id"] == "leselang")
        self.assertIn(f"LeseLang {version} ", worker["scope"])
        for base in ("docs", "docs/zh-CN"):
            with self.subTest(guide=base):
                guide = (self.root / base / "development/leselang-integration.md").read_text(encoding="utf-8")
                self.assertIn(f"/{pin['registration_revision']}/project/version.json", guide)
                self.assertIn(f"/{source}/hosts/registered/Cargo.toml", guide)
                versions = re.findall(r"target/leselang/([^/\s]+)/leselang-agent-worker", guide)
                self.assertEqual(set(versions), {version})

    def test_repository_sources_are_mapped_to_the_snapshot(self):
        # The digest only follows declared paths. A new module omitted from every
        # owner would otherwise be invisible to --check, even after it changed.
        sources, tests = set(), set()
        for item in self.data["implementations"]:
            for field, inventory in (("paths", sources), ("tests", tests)):
                names = item[field]
                self.assertEqual(len(names), len(set(names)), f"{item['id']}: repeated {field}")
                inventory.update(names)

        def files(directory, suffixes):
            return {p.relative_to(self.root).as_posix() for p in (self.root / directory).rglob("*")
                    if p.is_file() and p.suffix in suffixes}

        native = files("src", {".rs", ".c", ".cpp", ".h", ".m", ".mm", ".wgsl", ".py", ".tsv", ".plist"})
        mobile = files("android/app/src", {".kt", ".java", ".xml"})
        # The debug application and activity host the instrumented practice editors.
        mobile_tests = {p for p in mobile if Path(p).parts[3] in {"test", "androidTest", "debug"}}
        self.assertEqual(sorted(native - (sources | tests)), [], "Unmapped native modules")
        self.assertEqual(sorted(mobile - mobile_tests - sources), [], "Unmapped Android sources")
        self.assertEqual(sorted((files("tests", {".rs"}) | mobile_tests) - tests), [], "Unmapped tests")

        scripts = files("scripts", {".py", ".sh", ".c", ".rs", ".js", ".html", ".json", ".XCompose"})
        tools = scripts | files("examples", {".rs"}) | files("sdk", {".py"})
        self.assertEqual(sorted(tools - (sources | tests)), [], "Unmapped tools or fixtures")
        build = {".cargo/config.toml", "Cargo.toml", "Cargo.lock", "build.rs",
                 "android/gradlew", "android/gradlew.bat", "android/gradle.properties",
                 "android/gradle/wrapper/gradle-wrapper.properties", "android/app/proguard-rules.pro",
                 "android/settings.gradle.kts", "android/build.gradle.kts", "android/app/build.gradle.kts"}
        self.assertEqual(sorted(build - sources), [], "Unmapped build configuration")

    def test_android_owners_select_existing_checks_without_an_sdk(self):
        # A mapped file can still point to an obsolete test class or scenario.
        # Use the real planner. Validate each distinct set of owners only once.
        planner = runpy.run_path(str(self.root / "scripts/android-checks.py"))
        src = planner["SRC"]
        classes = {}
        for path in (src / "test").rglob("*Test.kt"):
            text = path.read_text(encoding="utf-8")
            package = re.search(r"^package ([\w.]+)", text, re.M)
            self.assertIsNotNone(package, path)
            declared = re.search(rf"^(?:\w+ )*class {re.escape(path.stem)}\b", text, re.M)
            self.assertIsNotNone(declared, f"{path.name} must declare {path.stem} for Gradle filters")
            classes[path] = f"{package[1]}.{path.stem}"
        suites = set(classes.values())
        self.assertTrue(suites)

        checked = {}
        for path in sorted(src.rglob("*")):
            if not path.is_file() or path.suffix not in {".kt", ".java", ".xml", ".properties"}:
                continue
            name = path.relative_to(self.root).as_posix()
            owners = planner["owners"](TENSOR.impact(self.data, [name]))
            key = tuple(item["id"] for item in owners)
            if key not in checked:
                commands, _ = planner["plan"](owners)  # resolves device filters against JUnit
                args = shlex.split(commands[0])
                selected = {args[i + 1] for i, arg in enumerate(args) if arg == "--tests"}
                self.assertFalse(selected - suites, f"{name} selects unknown JVM tests {sorted(selected - suites)}")
                checked[key] = (selected or suites) if ":app:testDebugUnitTest" in args else set()
            if path in classes:
                self.assertTrue(classes[path] in checked[key], f"{name} omits its own JVM class")

    def test_integration_entry_points_do_not_compile_each_other(self):
        tests = self.root / "tests"
        entries = set(tests.glob("*.rs")) | set(tests.glob("*/main.rs"))
        self.assertEqual(len(entries), len({p.stem if p.parent == tests else p.parent.name
                                            for p in entries}), "ambiguous Cargo test target")
        for entry in entries:
            source = entry.read_text(encoding="utf-8")
            for path, name in re.findall(r'^(?:#\[path\s*=\s*"([^"]+)"\]\s*)?mod (\w+);$', source, re.M):
                child = (entry.parent / (path or f"{name}.rs")).resolve()
                self.assertNotIn(child, entries, f"{entry.name} imports another test target: {child}")

    def test_grouped_suites_compile_every_registered_fixture(self):
        # Every child must be compiled by Rust and tracked as test evidence.
        inventory = {name for item in self.data["implementations"] for name in item["tests"]}
        tests = self.root / "tests"
        required = {"daily_english", "daily_chinese", "daily_japanese", "daily_compatibility",
                    "ime_engine", "pinyin", "romaji", "english_context", "panel_layout", "draft_edits"}
        suites = {path.parent for path in tests.glob("*/main.rs")}
        self.assertLessEqual(required, {suite.name for suite in suites})
        for suite in sorted(suites):
            with self.subTest(suite=suite.name):
                entry = suite / "main.rs"
                modules = re.findall(r"^mod (\w+);$", entry.read_text(encoding="utf-8"), re.M)
                sources = set(suite.glob("*.rs"))
                self.assertCountEqual(modules, [p.stem for p in sources if p != entry])
                self.assertTrue(modules)
                if suite.name.startswith("daily_"):
                    self.assertTrue(any(name.startswith("daily_") for name in modules))
                self.assertLessEqual({p.relative_to(self.root).as_posix() for p in sources}, inventory)

    def test_current_architecture_counts_match_the_inventory(self):
        match = re.search(
            r"The tensor contains (\d+) architecture domains,\s+(\d+) features,\s+"
            r"(\d+) implementation slices, and (\d+) populated associations\.",
            self.document)
        self.assertIsNotNone(match, "missing current architecture summary")
        self.assertEqual(tuple(map(int, match.groups())), tuple(
            len(self.data[key]) for key in ("architectures", "functions", "implementations", "cells")))
        coo = re.search(r"Each association has four maturity slots, producing (\d+) COO records,\s+"
                        r"not \1 separate features\.", self.document)
        self.assertIsNotNone(coo, "missing current coordinate summary")
        self.assertEqual(int(coo.group(1)), len(list(TENSOR.coo(self.data))))

    def test_embedded_runtime_route_matches_the_standalone_diagram(self):
        # The separate LR diagram describes an ACK timeline, not this route map.
        diagrams = re.findall(r"```mermaid\n(flowchart TB\n.*?)\n```", self.document, re.S)
        self.assertEqual(len(diagrams), 1)
        standalone = (self.root / "docs/functional-network.mmd").read_text(encoding="utf-8")
        current_route = standalone[standalone.index("flowchart TB"):].strip()
        self.assertEqual(diagrams[0].strip(), current_route)

    def test_reference_diagram_keeps_owners_directions_and_contract_ids(self):
        def topology(text):
            graphs = re.findall(r"```mermaid\n(flowchart TB\n.*?)\n```", text, re.S)
            self.assertEqual(len(graphs), 1)

            def label(match):
                return " ".join(re.findall(r"\bR\d+\b", match.group()))

            return re.sub(r'"[^"]*"|\|[^|\n]*\|', label, graphs[0])

        reference = (self.root / "docs/zh-CN/functional-network.md").read_text(encoding="utf-8")
        self.assertEqual(topology(self.document), topology(reference))

    def test_network_indexes_cover_each_feature_and_contract_once(self):
        for name in ("functional-network.md", "zh-CN/functional-network.md"):
            with self.subTest(name=name):
                guide = (self.root / "docs" / name).read_text(encoding="utf-8")
                # Evidence tables can cite the same ID many times. Only
                # the two lookup sections form the complete inventories.
                def section(title):
                    match = re.search(rf"^#{{2,3}} (?:{title})\n(.*?)(?=^## |\Z)", guide, re.M | re.S)
                    self.assertIsNotNone(match, title)
                    return match[1]

                catalog = section("Feature groups and implementation entry points|功能分组与实现入口")
                features = re.findall(r"^\|[^|]*\| (F\d+) ", catalog, re.M)
                self.assertCountEqual(features, [entry["id"] for entry in self.data["functions"]])
                lookup = section("Contract relation lookup|按契约查找")
                relations = []
                for start, end in re.findall(r"^\| R(\d+)(?:–R(\d+))? \|", lookup, re.M):
                    self.assertLessEqual(int(start), int(end or start))
                    self.assertLessEqual(int(end or start) - int(start), len(self.data["relations"]))
                    relations.extend(f"R{i:02d}" for i in range(int(start), int(end or start) + 1))
                self.assertCountEqual(relations, [entry["id"] for entry in self.data["relations"]])

    def test_counts_in_both_guides_include_plans_without_rating_them(self):
        reference = (self.root / "docs/zh-CN/functional-network.md").read_text(encoding="utf-8")
        for field, unit in (("architectures", "个架构域"), ("functions", "个功能"),
                            ("implementations", "个实现切片"), ("cells", "条有效关联"),
                            ("relations", "条契约关系"), ("evidence", "条证据记录")):
            self.assertIn(f"{len(self.data[field])} {unit}", reference)
        self.assertIn(f"{len(list(TENSOR.coo(self.data)))} 条 COO 记录", reference)
        self.assertIn(f"{len(self.data['relations'])} contracts", self.document)
        self.assertIn(f"{len(self.data['evidence'])} evidence records", self.document)
        for edge in self.data["relations"]:
            if edge["state"] == "planned":
                scope = TENSOR.trace(self.data, edge["id"])
                self.assertEqual(scope["cells"], [])
                self.assertIn("D", {item["category"] for item in edge["evidence"]})

    def test_pack_private_implementations_remain_in_the_source_snapshot(self):
        packs = next(row for row in self.data["implementations"] if row["id"] == "packs")
        facade = (self.root / "src/lexicon/packs.rs").read_text(encoding="utf-8")
        modules = re.findall(r"^mod ([a-z_]+);$", facade, re.M)
        self.assertTrue(modules, "missing private pack implementation modules")
        self.assertEqual(len(modules), len(set(modules)))
        for module in modules:
            path = f"src/lexicon/packs/{module}.rs"
            with self.subTest(path=path):
                self.assertTrue((self.root / path).is_file())
                self.assertIn(path, packs["paths"])
        self.assertIn("tests/offline_pack_boundaries.rs", packs["tests"])

    def test_current_optional_pack_count_matches_data_not_installed_slots(self):
        match = re.search(r"The optional catalog has (\d+) packs: EN (\d+), ZH (\d+), JA (\d+)\.\s+"
                          r"At most (\d+) may be installed, including disabled packs\.",
                          self.document)
        self.assertIsNotNone(match, "missing current optional pack summary")
        manifests = [json.loads(path.read_text(encoding="utf-8"))["manifest"]
                     for path in (self.root / "data/offline-packs").glob("*.json")]
        self.assertEqual(tuple(map(int, match.groups()[:4])), (
            len(manifests), *(sum(row["language"] == language for row in manifests)
                              for language in ("en", "zh-Hans", "ja"))))
        facade = (self.root / "src/lexicon/packs.rs").read_text(encoding="utf-8")
        slots = re.search(r"^pub const MAX_PACKS: usize = (\d+);$", facade, re.M)
        self.assertIsNotNone(slots, "missing installed-pack slot limit")
        self.assertEqual(int(match.group(5)), int(slots.group(1)))

    def test_model_compatibility_facade_does_not_compile_a_second_implementation(self):
        facade = (self.root / "src/languages/model.rs").read_text(encoding="utf-8")
        code = [line.strip() for line in facade.splitlines()
                if line.strip() and not line.lstrip().startswith("//")]
        self.assertEqual(code, ["pub use crate::model::*;"])
        library = (self.root / "src/lib.rs").read_text(encoding="utf-8")
        self.assertEqual(library.count("pub mod model;"), 1)
        self.assertFalse(any((self.root / "src/languages/model").glob("*.rs")))

    def test_canonical_model_sources_and_compatibility_test_remain_in_the_snapshot(self):
        registered = {path for row in self.data["implementations"]
                      for key in ("paths", "tests") for path in row[key]}
        model = next(row for row in self.data["implementations"] if row["id"] == "model")
        self.assertIn("src/model.rs", model["paths"])
        self.assertIn("src/languages/model.rs", model["paths"])
        self.assertIn("src/languages/llama.rs", model["paths"])
        self.assertIn("tests/model_module_compat.rs", model["tests"])
        source = (self.root / "src/model.rs").read_text(encoding="utf-8")
        modules = re.findall(r"^(?:pub )?mod ([a-z_]+);$", source, re.M)
        self.assertTrue(modules, "missing canonical model implementation modules")
        for module in modules:
            path = f"src/model/{module}.rs"
            with self.subTest(path=path):
                self.assertTrue((self.root / path).is_file())
                self.assertIn(path, registered)
        self.assertFalse(any(path.startswith("src/languages/model/") for path in registered))

    def test_model_production_transport_uses_protocol_types_not_legacy_aliases(self):
        # These four existing files keep their inline tests after this exact
        # marker. Test-only legacy imports remain deliberate compatibility checks.
        marker = "#[cfg(test)]\nmod tests {"
        for path in ("src/model.rs", "src/model/runtime.rs", "src/model/transport.rs",
                     "src/model/translation.rs"):
            with self.subTest(path=path):
                source = (self.root / path).read_text(encoding="utf-8")
                self.assertEqual(source.count(marker), 1, "review the production/test boundary")
                production = source.split(marker, 1)[0]
                self.assertIn("use crate::prediction", production)
                self.assertIn("PredictionError", production)
                self.assertNotRegex(production, r"\bLlm(?:Cancellation|ProviderError|Completion(?:Provider|Request)?|LanguagePlugin)\b")
                if path != "src/model/translation.rs":
                    self.assertIn("PredictionCancellation", production)
                    self.assertNotIn("crate::languages", production)
                else:
                    self.assertNotIn("llm::", production)

    def test_legacy_model_adapter_has_one_private_owner(self):
        facade = (self.root / "src/model.rs").read_text(encoding="utf-8")
        bridge = (self.root / "src/model/legacy.rs").read_text(encoding="utf-8")
        implementation = "impl LlmCompletionProvider for HttpModelProvider"
        self.assertNotIn(implementation, facade)
        self.assertEqual(bridge.count(implementation), 1)
        self.assertRegex(facade, r"(?m)^mod legacy;$")
        self.assertNotRegex(facade, r"(?m)^pub(?:\([^)]*\))? mod legacy;$")
        self.assertIn("pub use legacy::", facade)
        for factory in ("default_llama_english_plugin", "llama_english_plugin_with_config"):
            self.assertEqual(bridge.count(f"pub fn {factory}("), 1)
            self.assertNotIn(f"pub fn {factory}(", facade)

    def test_local_http_has_one_private_owner_below_the_model_facade(self):
        marker = "#[cfg(test)]\nmod tests {"
        facade = (self.root / "src/model.rs").read_text(encoding="utf-8").split(marker, 1)[0]
        self.assertRegex(facade, r"(?m)^mod local_http;$")
        self.assertNotRegex(facade, r"(?m)^pub(?:\([^)]*\))? mod local_http;$")
        self.assertIn("pub use local_http::is_local_llm_endpoint;", facade)
        self.assertNotRegex(facade, r"(?m)^pub use local_http::(?!is_local_llm_endpoint;$)")
        for implementation in ("struct ParsedHttpEndpoint", "fn http_request(",
                               "fn http_request_with_cancel(", "fn parse_http_endpoint(",
                               "fn loopback_address(", "fn decode_http_response("):
            self.assertNotIn(implementation, facade)
        # The root's existing child test modules may inherit test-only imports.
        # This explicit source guard is not a general Rust cfg/AST evaluator.
        production_imports = re.sub(r"(?m)^#\[cfg\(test\)\]\nuse [^;]+;\n", "", facade)
        self.assertNotIn("std::net::", production_imports)
        self.assertNotIn("std::io::", production_imports)
        local = (self.root / "src/model/local_http.rs").read_text(encoding="utf-8")
        self.assertIn("TcpStream::connect_timeout", local)
        self.assertIn("use crate::prediction::", local)
        self.assertNotIn("crate::languages", local)
        self.assertNotIn("reqwest", local)
        self.assertNotIn("ModelProviderConfig", local)
        for helper in ("http_request", "http_request_with_cancel", "parse_http_endpoint",
                       "decode_http_response"):
            self.assertIn(f"pub(super) fn {helper}(", local)
        for path in ("src/model/runtime.rs", "src/model/transport.rs"):
            with self.subTest(path=path):
                production = (self.root / path).read_text(encoding="utf-8").split(marker, 1)[0]
                self.assertIn("local_http::", production)

    def test_panel_settings_sync_has_one_private_owner_and_snapshot_registration(self):
        panel = (self.root / "src/bin/panel.rs").read_text(encoding="utf-8")
        controller = (self.root / "src/bin/panel/controller.rs").read_text(encoding="utf-8")
        path = "src/bin/panel/settings_sync.rs"
        leaf = (self.root / path).read_text(encoding="utf-8")
        declaration = '#[path = "panel/settings_sync.rs"]\nmod settings_sync;'
        self.assertEqual(panel.count(declaration), 1)
        self.assertNotRegex(panel, r"(?m)^pub(?:\([^)]*\))? (?:mod|use) "
                                  r"(?:(?:crate|self)::)?settings_sync\b")
        # This is an exact source-layout guard, not a Rust cfg/AST evaluator.
        production = leaf.split("#[cfg(test)]\nmod tests {", 1)[0]
        production = re.sub(r"(?m)^#\[cfg\(test\)\]\nuse [^;]+;\n", "", production)
        for method in ("persist_display_settings", "adopt_settings_from"):
            signature = f"pub(super) fn {method}("
            self.assertEqual(production.count(signature), 1)
            self.assertEqual(len(re.findall(rf"\bfn {method}\s*\(", production)), 1)
            self.assertNotIn(f"fn {method}(", controller)
            self.assertNotIn(f"fn {method}(", panel)
        for dependency in ("PersistedDisplaySettings", "apply_display_settings", "save_display_settings"):
            self.assertNotIn(dependency, controller)
            self.assertIn(dependency, leaf)
        self.assertIn("normalize_pointer_stability_settings", controller)
        # Keep this a settings application boundary, not another input host or GPU owner.
        self.assertNotRegex(production, r"(?m)^[ \t]*pub(?:\([^)]*\))? "
                                        r"(?:struct|enum|mod|use|const|static|type|trait) ")
        public_functions = re.findall(
            r"(?m)^[ \t]*(pub(?:\([^)]*\))?) fn ([A-Za-z_][A-Za-z_0-9]*)\s*(?:<|\()", production)
        self.assertEqual(sorted(public_functions), [
            ("pub(super)", "adopt_settings_from"),
            ("pub(super)", "persist_display_settings"),
        ])
        for unrelated in ("wgpu::", "ImeHostSessionBridge", "NativeOperation::", "CommitOptions"):
            self.assertNotIn(unrelated, production)
        state = (self.root / "src/bin/panel/app_state.rs").read_text(encoding="utf-8")
        self.assertNotRegex(state, r"\bPanelState\b")
        for identifier in ("settings-ui", "settings"):
            implementation = next(row for row in self.data["implementations"]
                                  if row["id"] == identifier)
            with self.subTest(implementation=identifier):
                self.assertIn(path, implementation["paths"])
                self.assertIn(path, implementation["tests"])


class RepositorySummaryFixtures(unittest.TestCase):
    def test_architecture_summary_rejects_changed_counts_and_coordinate_units(self):
        data = {key: [{}, {}] for key in ("architectures", "functions", "implementations")}
        data["cells"] = [
            {"a": "A01", "f": "F01", "i": "core", "m": [2, 2, None, 0]},
            {"a": "A02", "f": "F02", "i": "host", "m": [2, 2, None, 0]},
        ]
        document = (
            "The tensor contains 2 architecture domains, 2 features, 2 implementation slices, "
            "and 2 populated associations. Each association has four maturity slots, "
            "producing 8 COO records, not 8 separate features.\n"
        )

        def check(text):
            probe = RepositoryArchitectureTests("test_current_architecture_counts_match_the_inventory")
            probe.data, probe.document = data, text
            probe.test_current_architecture_counts_match_the_inventory()

        check(document)
        for original, replacement in (
                ("2 architecture domains", "3 architecture domains"),
                ("2 features", "3 features"),
                ("2 implementation slices", "3 implementation slices"),
                ("2 populated associations", "3 populated associations"),
                ("producing 8 COO records", "producing 9 COO records"),
                ("not 8 separate features", "not 9 separate features"),
                ("COO records", "features")):
            with self.subTest(mutation=replacement), self.assertRaises(AssertionError):
                check(document.replace(original, replacement))

    def test_optional_catalog_counts_cannot_be_replaced_with_installed_slot_counts(self):
        document = ("The optional catalog has 3 packs: EN 1, ZH 1, JA 1. "
                    "At most 16 may be installed, including disabled packs.\n")
        with tempfile.TemporaryDirectory(prefix="suzaku-pack-summary-") as temporary:
            root = Path(temporary)
            packs = root / "data/offline-packs"
            packs.mkdir(parents=True)
            for language in ("en", "zh-Hans", "ja"):
                (packs / f"{language}.json").write_text(
                    json.dumps({"manifest": {"language": language}}), encoding="utf-8")
            facade = root / "src/lexicon/packs.rs"
            facade.parent.mkdir(parents=True)
            facade.write_text("pub const MAX_PACKS: usize = 16;\n", encoding="utf-8")

            def check(text):
                probe = RepositoryArchitectureTests(
                    "test_current_optional_pack_count_matches_data_not_installed_slots")
                probe.root, probe.document = root, text
                probe.test_current_optional_pack_count_matches_data_not_installed_slots()

            check(document)
            for original, replacement in (
                    ("catalog has 3 packs", "catalog has 16 packs"),
                    ("EN 1", "EN 2"), ("ZH 1", "ZH 2"), ("JA 1", "JA 2"),
                    ("At most 16", "At most 3"),
                    ("including disabled packs", "excluding disabled packs"),
                    ("The optional catalog", "The installed registry")):
                with self.subTest(mutation=replacement), self.assertRaises(AssertionError):
                    check(document.replace(original, replacement))
            facade.write_text("pub const MAX_PACKS: usize = 17;\n", encoding="utf-8")
            with self.assertRaises(AssertionError):
                check(document)


class PanelSettingsBoundaryFixtures(unittest.TestCase):
    def test_panel_settings_boundary_text_fixtures(self):
        """Probe the same exact-layout guard with temporary text, not compiled Rust."""
        panel = "src/bin/panel.rs"
        controller = "src/bin/panel/controller.rs"
        leaf = "src/bin/panel/settings_sync.rs"
        state = "src/bin/panel/app_state.rs"
        declaration = '#[path = "panel/settings_sync.rs"]\nmod settings_sync;\n'
        methods = ("persist_display_settings", "adopt_settings_from")
        dependencies = ("PersistedDisplaySettings", "apply_display_settings", "save_display_settings")
        unrelated = ("wgpu::Device", "ImeHostSessionBridge", "NativeOperation::Select", "CommitOptions")
        files = {
            panel: declaration,
            controller: "use crate::app_state::normalize_pointer_stability_settings;\n",
            leaf: "use crate::app_state::{" + ", ".join(dependencies) + "};\nimpl PanelState {\n"
                  + "".join(f"    pub(super) fn {method}(&mut self) {{}}\n" for method in methods)
                  + "}\n",
            state: "struct PersistedDisplaySettings;\n",
        }
        data = {"implementations": [
            {"id": identifier, "paths": [leaf], "tests": [leaf]}
            for identifier in ("settings-ui", "settings")
        ]}
        with tempfile.TemporaryDirectory(prefix="suzaku-settings-boundary-") as temporary:
            root = Path(temporary)

            def check(contents, inventory=data):
                for name, text in contents.items():
                    target = root / name
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_text(text, encoding="utf-8")
                # A separate TestCase propagates its assertions to assertRaises,
                # including inventory checks inside the guard's own subTest.
                probe = RepositoryArchitectureTests(
                    "test_panel_settings_sync_has_one_private_owner_and_snapshot_registration")
                probe.root, probe.data = root, inventory
                probe.test_panel_settings_sync_has_one_private_owner_and_snapshot_registration()

            for name, suffix in (
                    ("private owner", ""),
                    ("test-only imports", "".join(
                        f"#[cfg(test)]\nuse fixture::{dependency};\n" for dependency in unrelated)),
                    ("test-only module", "#[cfg(test)]\nmod tests {\n"
                     + "\n".join(unrelated) + "\npub fn fixture() {}\n}\n")):
                with self.subTest(accepted=name):
                    positive = dict(files)
                    positive[leaf] += suffix
                    check(positive)

            mutations = [
                ("missing private module", panel, ""),
                ("duplicate module", panel, declaration * 2),
                ("public module", panel, declaration.replace("mod ", "pub mod ")),
                ("crate-visible module", panel, declaration.replace("mod ", "pub(crate) mod ")),
                ("public leaf type", leaf, files[leaf] + "pub struct Escaped;\n"),
                ("public extra helper", leaf, files[leaf] + "pub fn escaped2<T>() {}\n"),
                ("app-state reverse dependency", state, files[state] + "use super::PanelState;\n"),
                ("pointer policy removed", controller, ""),
            ]
            for export in ("pub use settings_sync::*;", "pub(crate) use settings_sync::*;",
                           "pub use crate::settings_sync::*;", "pub use self::settings_sync::*;"):
                mutations.append((export, panel, declaration + export + "\n"))
            for method in methods:
                signature = f"pub(super) fn {method}("
                mutations.extend((
                    (f"duplicate {method}", leaf, files[leaf] + f"fn {method}() {{}}\n"),
                    (f"public {method}", leaf, files[leaf].replace(signature, f"pub fn {method}(")),
                    (f"controller owns {method}", controller,
                     files[controller] + f"fn {method}() {{}}\n"),
                    (f"panel owns {method}", panel, declaration + f"fn {method}() {{}}\n"),
                ))
            for dependency in dependencies:
                mutations.append((f"controller retains {dependency}", controller,
                                  files[controller] + f"use fixture::{dependency};\n"))
            for dependency in unrelated:
                mutations.append((f"production retains {dependency}", leaf,
                                  files[leaf] + f"use fixture::{dependency};\n"))
            for name, target, text in mutations:
                with self.subTest(rejected=name), self.assertRaises(AssertionError):
                    negative = dict(files)
                    negative[target] = text
                    check(negative)
            for index, implementation in enumerate(data["implementations"]):
                for key in ("paths", "tests"):
                    with self.subTest(missing=(implementation["id"], key)), self.assertRaises(AssertionError):
                        missing = copy.deepcopy(data)
                        missing["implementations"][index][key] = []
                        check(files, missing)


if __name__ == "__main__":
    unittest.main()
