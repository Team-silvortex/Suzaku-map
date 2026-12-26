#!/usr/bin/env python3
"""Synthetic documentation guards and read-only checks of the actual repository."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import posixpath
import sys
import tempfile
import unittest
from unittest import mock


sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("documentation", Path(__file__).with_name("check-documentation.py"))
DOCS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(DOCS)
ROOT = Path(__file__).resolve().parent.parent


class DocumentationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="suzaku-docs-test-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.write("README.md", "# 开始使用\n\n[guide](docs/guide.md#word-词库)\n")
        self.write("docs/guide.md", "# `Word` 词库\n\n[home](../README.md#开始使用)\n")
        self.raw = b"# Old guide\n[dev](DEVELOPMENT.md#commands)\n[remote](https://example.com)\n"
        archived, ledger = DOCS.relocate(self.raw, "README.md", DOCS.MAPPING["README.md"])
        self.archived = archived
        self.row = {
            "original_path": "README.md", "archive_path": DOCS.MAPPING["README.md"],
            "source_bytes": len(self.raw), "archive_bytes": len(archived),
            "source_sha256": hashlib.sha256(self.raw).hexdigest(),
            "archive_sha256": hashlib.sha256(archived).hexdigest(), "link_rewrites": ledger,
        }

    def write(self, path, text):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def test_unicode_heading_and_back_links(self):
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 1)
        self.assertEqual(DOCS.check_links(self.root, "docs/guide.md"), 1)

    def test_inline_reference_angle_and_image_destinations(self):
        self.write("docs/space name.md", "# 入口\n")
        self.write("docs/picture.png", "fixture")
        self.write("README.md", "[x](<docs/space name.md#入口>)\n[x]: docs/guide.md#word-词库\n![img](docs/picture.png)\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 3)

    def test_fenced_examples_are_not_navigation(self):
        self.write("README.md", "```md\n[x](missing.md)\n```\n~~~\n[y](absent.md)\n~~~\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 0)

    def test_external_urls_are_not_fetched(self):
        self.write("README.md", "[https](https://invalid.example/no) [mail](mailto:a@example.com) [web](//invalid.example/no)\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 0)

    def test_missing_file_rejected(self):
        self.write("README.md", "[x](missing.md)\n")
        with self.assertRaisesRegex(ValueError, "Missing link"):
            DOCS.check_links(self.root, "README.md")

    def test_missing_fragment_rejected(self):
        self.write("README.md", "[x](docs/guide.md#absent)\n")
        with self.assertRaisesRegex(ValueError, "Missing heading"):
            DOCS.check_links(self.root, "README.md")

    def test_local_fragment_duplicate_and_explicit_ids(self):
        self.write("README.md", "# One\n# One\n# One-1\n<a id='explicit'></a>\n[x](#one-1) [y](#one-1-1) [z](#explicit)\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 3)

    def test_decorative_icon_does_not_change_the_readme_anchor(self):
        self.write("README.md", '# <img src="logo.svg" alt=""> Suzaku Map\n[Top](#suzaku-map)\n')
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 1)

    def test_percent_encoded_path_query_and_unicode_anchor(self):
        self.write("docs/space name.md", "# 中文\n")
        self.write("README.md", "[x](docs/space%20name.md?plain=1#%E4%B8%AD%E6%96%87)\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 1)

    def test_directory_link_and_directory_fragment_resolution(self):
        self.write("README.md", "[x](docs/)\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 1)
        self.write("README.md", "[x](docs/#index)\n")
        with self.assertRaisesRegex(ValueError, "Directory fragment has no README"):
            DOCS.check_links(self.root, "README.md")
        self.write("docs/README.md", "# Index\n")
        self.assertEqual(DOCS.check_links(self.root, "README.md"), 1)

    def test_absolute_parent_escape_and_symlink_escape_rejected(self):
        for target in ("/etc/passwd", "../../outside.md"):
            with self.subTest(target=target):
                self.write("README.md", f"[x]({target})\n")
                with self.assertRaisesRegex(ValueError, "Non-relative link"):
                    DOCS.check_links(self.root, "README.md")
        (self.root / "outside").symlink_to("/etc/passwd")
        self.write("README.md", "[x](outside)\n")
        with self.assertRaisesRegex(ValueError, "Non-relative link"):
            DOCS.check_links(self.root, "README.md")

    def test_fenced_headings_do_not_create_anchors(self):
        self.assertNotIn("fake", DOCS.headings(b"```\n# Fake\n```\n"))

    def test_valid_history_roundtrip(self):
        self.assertEqual(DOCS.verify_record(self.row, self.archived), self.raw)

    def test_archive_follows_grouped_fixtures_and_preserves_standalone_links(self):
        fixture = "tests/daily_chinese/daily_care_chinese.rs"
        self.write(fixture, "// grouped")
        self.write("tests/daily_care_packs.rs", "// separate process")
        raw = b"[care](tests/daily_care_chinese.rs#L15) [packs](tests/daily_care_packs.rs)"
        moved, _ = DOCS.relocate(raw, "README.md", DOCS.MAPPING["README.md"],
                                 DOCS.daily_test_moves(self.root))
        self.assertIn((fixture + "#L15").encode(), moved)
        self.assertIn(b"/tests/daily_care_packs.rs)", moved)
        self.write("tests/daily_care_chinese.rs", "// ambiguous")
        with self.assertRaisesRegex(ValueError, "Ambiguous daily fixture"):
            DOCS.daily_test_moves(self.root)

    def test_changed_archived_bytes_rejected(self):
        with self.assertRaisesRegex(ValueError, "Archive hash"):
            DOCS.verify_record(self.row, self.archived.replace(b"guide", b"Guide", 1))

    def test_coordinated_archive_hash_edit_still_checks_original(self):
        changed = self.archived.replace(b"guide", b"Guide", 1)
        self.row["archive_sha256"] = hashlib.sha256(changed).hexdigest()
        with self.assertRaisesRegex(ValueError, "Original hash"):
            DOCS.verify_record(self.row, changed)

    def test_incorrect_archive_and_original_lengths_rejected(self):
        for key, message in (("archive_bytes", "Archive byte"), ("source_bytes", "Original byte")):
            with self.subTest(key=key):
                row = copy.deepcopy(self.row)
                row[key] += 1
                with self.assertRaisesRegex(ValueError, message):
                    DOCS.verify_record(row, self.archived)

    def test_invalid_overlapping_and_boolean_offsets_rejected(self):
        for offset in (-1, True, len(self.archived)):
            with self.subTest(offset=offset):
                row = copy.deepcopy(self.row)
                row["link_rewrites"][0]["at"] = offset
                with self.assertRaisesRegex(ValueError, "offset|types"):
                    DOCS.verify_record(row, self.archived)
        self.row["link_rewrites"] *= 2
        with self.assertRaisesRegex(ValueError, "overlapping"):
            DOCS.verify_record(self.row, self.archived)

    def test_reversible_non_link_edit_is_not_allowed(self):
        changed = self.archived.replace(b"Old guide", b"New guide")
        row = copy.deepcopy(self.row)
        row["archive_sha256"] = hashlib.sha256(changed).hexdigest()
        row["link_rewrites"].insert(0, {"at": 2, "old": "Old", "new": "New"})
        with self.assertRaisesRegex(ValueError, "beyond relocated link targets"):
            DOCS.verify_record(row, changed)

    def test_relocation_retains_fragments_query_urls_and_code(self):
        raw = b"[x](docs/guide.md?q=1#heading)\n[z]: <docs/guide.md#heading>\n```\n[x](README.md)\n```\n"
        moved, _ = DOCS.relocate(raw, "README.md", DOCS.MAPPING["README.md"])
        self.assertIn(b"../../../guide.md?q=1#heading", moved)
        self.assertIn(b"<../../../guide.md#heading>", moved)
        self.assertIn(b"```\n[x](README.md)\n```", moved)

    def test_non_markdown_archive_never_changes_bytes(self):
        raw = b"flowchart TB\n  a --> b\n"
        row = dict(self.row, original_path="docs/functional-network.mmd", link_rewrites=[],
                   source_bytes=len(raw), archive_bytes=len(raw),
                   source_sha256=hashlib.sha256(raw).hexdigest(), archive_sha256=hashlib.sha256(raw).hexdigest())
        self.assertEqual(DOCS.verify_record(row, raw), raw)

    def test_entry_size_and_batch_log_rejected(self):
        original = DOCS.ENTRY_LIMITS
        try:
            DOCS.ENTRY_LIMITS = {"README.md": 2}
            with self.assertRaisesRegex(ValueError, "exceeds"):
                DOCS.check(self.root)
            self.write("README.md", "<!-- batch:start -->\n")
            with self.assertRaisesRegex(ValueError, "Batch log"):
                DOCS.check(self.root)
        finally:
            DOCS.ENTRY_LIMITS = original

    def test_real_archive_has_six_frozen_originals_and_reversible_ledger(self):
        self.assertEqual(DOCS.check_archive(ROOT), (6, 846))
        # Later reorganizations must keep their own record instead of
        # regenerating offsets, hashes and destinations in the old ledger.
        raw = (ROOT / DOCS.ARCHIVE / "manifest.json").read_bytes()
        self.assertEqual(hashlib.sha256(raw).hexdigest(),
                         "d3735c34dd47fd3b1cb1907baf1fa4e7aac73c944497ae90c3658c8f82df58c6")

    def test_archived_test_paths_have_a_current_destination(self):
        index = "tests/README.md"
        navigation = (ROOT / index).read_bytes()
        for path in DOCS.MAPPING.values():
            if not path.endswith(".md"):
                continue
            for _, _, target in DOCS.markdown_targets((ROOT / path).read_bytes()):
                name = posixpath.normpath(posixpath.join(
                    posixpath.dirname(path), target.decode().split("#", 1)[0]))
                if not name.startswith("tests/") or not name.endswith(".rs") or (ROOT / name).is_file():
                    continue
                matches = list((ROOT / "tests").glob(f"*/{posixpath.basename(name)}"))
                self.assertEqual(len(matches), 1, name)
                current = matches[0].relative_to(ROOT).as_posix()
                self.assertTrue(DOCS.links_to(navigation, index, current), current)

    def test_history_index_reaches_every_dated_investigation(self):
        index = "docs/history/README.md"
        raw = (ROOT / index).read_bytes()
        dated = set((ROOT / "docs/history").glob("????-??/*.md"))
        # Early reports keep the flat URLs shipped with published packages.
        dated.update((ROOT / "docs").glob("*-????-??-??.md"))
        missing = [path.name for path in sorted(dated)
                   if not DOCS.links_to(raw, index, path.relative_to(ROOT).as_posix())]
        self.assertEqual(missing, [])

    def test_release_index_cannot_omit_source_notes(self):
        self.write("docs/releases/README.md", "# Versions\n")
        self.write("docs/zh-CN/releases/README.md", "# 版本\n[x](../../releases/1.0.0.md)\n")
        self.write("docs/releases/1.0.0.md", "# Source version\n")
        with self.assertRaisesRegex(ValueError, "missing from index"):
            DOCS.check_release_index(self.root)
        self.write("docs/releases/README.md", "# Versions\n[x](1.0.0.md)\n")
        DOCS.check_release_index(self.root)

    def test_translated_index_must_also_reach_source_only_versions(self):
        self.write("docs/releases/0.10.8.md", "# Source version\n")
        self.write("docs/releases/README.md", "# Versions\n[Source](0.10.8.md)\n")
        index = "docs/zh-CN/releases/README.md"
        for link in ("", "[x](0.10.8.md)", "[x](https://example.com/0.10.8.md)"):
            with self.subTest(link=link):
                self.write(index, "# 版本\n" + link + "\n")
                with self.assertRaisesRegex(ValueError, r"docs/zh-CN/releases/README.md.*0\.10\.8\.md"):
                    DOCS.check_release_index(self.root)
        self.write(index, "# 版本\n[仅源码](../../releases/0.10.8.md#source-version)\n")
        DOCS.check_release_index(self.root)

    def test_first_run_follows_published_assets_across_languages_even_with_newer_source(self):
        base = "https://github.com/Team-silvortex/Suzaku-map/releases"
        tags = f"[Alpha]({base}/tag/v1.2.0) [Rollback]({base}/tag/v1.0.0)\n"
        package = "suzaku_1.2.0_amd64.deb"
        entry = tags + (f"[Deb]({base}/download/v1.2.0/{package})\n"
                        f"[Sum]({base}/download/v1.2.0/{package}.sha256)\n")
        guide = entry + f"```sh\nsha256sum -c {package}.sha256 &&\n  sudo apt install ./{package}\n```\n"
        receipt = f"`{package}` and `{package}.sha256`"
        pages = {
            "docs/releases/README.md": tags + "[1.3.0 source only](1.3.0.md)\n",
            "docs/releases/1.2.0.md": receipt, "docs/zh-CN/releases/README.md": tags,
            "README.md": entry, "README.zh-CN.md": entry,
            "docs/users/getting-started.md": guide, "docs/zh-CN/users/getting-started.md": guide,
        }
        for path, text in pages.items():
            self.write(path, text)
        DOCS.check_first_run_downloads(self.root)
        for path, old, new in (
                ("docs/zh-CN/releases/README.md", "tag/v1.0.0", "tag/v1.1.0"),
                ("docs/releases/1.2.0.md", ".deb.sha256", ".tar.gz.sha256"),
                ("README.zh-CN.md", "download/v1.2.0", "download/v1.3.0"),
                ("README.md", ".deb.sha256", ".deb"),
                ("docs/users/getting-started.md", "1.2.0", "1.0.0"),
                ("docs/zh-CN/users/getting-started.md", "./suzaku_1.2.0", "./suzaku_1.0.0"),
                ("docs/users/getting-started.md", ".sha256 &&", ".sha256"),
                ("docs/users/getting-started.md", "sha256sum -c suzaku_1.2.0", "sha256sum -c suzaku_1.0.0")):
            with self.subTest(path=path, change=old):
                self.write(path, pages[path].replace(old, new))
                with self.assertRaises(ValueError):
                    DOCS.check_first_run_downloads(self.root)
                self.write(path, pages[path])

    def test_reader_routes_stay_direct_and_in_the_selected_language(self):
        pages = {}
        for home, tree in (("README.md", "docs"), ("README.zh-CN.md", "docs/zh-CN")):
            for section in ("users", "advanced", "development"):
                for path, target in ((home, f"{tree}/{section}/README.md"),
                                     (f"{tree}/README.md", f"{section}/README.md"),
                                     (f"{tree}/{section}/README.md", "../README.md")):
                    pages[path] = pages.get(path, "") + f"[Guide]({target})\n"
        for path, content in pages.items():
            self.write(path, content)
        DOCS.check_reader_routes(self.root)
        for path, content in pages.items():
            for line in content.splitlines(keepends=True):
                with self.subTest(path=path, link=line):
                    self.write(path, content.replace(line, "```md\n" + line + "```\n"))
                    with self.assertRaisesRegex(ValueError, "Missing (reader route|documentation index backlink)"):
                        DOCS.check_reader_routes(self.root)
                    self.write(path, content)
        self.write("README.zh-CN.md", pages["README.zh-CN.md"].replace("zh-CN/advanced/", "advanced/"))
        with self.assertRaisesRegex(ValueError, "Missing reader route"):
            DOCS.check_reader_routes(self.root)

    def test_older_guides_cannot_keep_removed_entry_anchors(self):
        self.write("docs/older.md", "[x](../DEVELOPMENT.md#old-heading)\n")
        self.write("DEVELOPMENT.md", "# New entry\n")
        for path in ("data/lexicons/README.md", "data/offline-packs/README.md",
                     "sdk/offline-packs/README.md", "src/00-Map.md"):
            self.write(path, "# Fixture\n")
        with self.assertRaisesRegex(ValueError, "Missing heading"):
            DOCS.check_moved_backlinks(self.root)
        self.write("docs/older.md", "[x](../DEVELOPMENT.md#new-entry)\n")
        self.assertEqual(DOCS.check_moved_backlinks(self.root), 2)

    def test_older_audits_require_aliases_in_all_current_english_guides(self):
        source = "docs/model-providers.md"
        self.assertIn(source, DOCS.CURRENT_DOCUMENTS)
        self.assertNotIn(source, DOCS.MAPPING)
        self.write("docs/history/audit.md", "[model](../model-providers.md#legacy-model-profile)\n")
        self.write(source, "# Model providers\n")
        for path in ("data/lexicons/README.md", "data/offline-packs/README.md",
                     "sdk/offline-packs/README.md", "src/00-Map.md"):
            self.write(path, "# Fixture\n")
        with self.assertRaisesRegex(ValueError, "Missing heading"):
            DOCS.check_moved_backlinks(self.root)
        self.write(source, '# Model providers\n\n<a id="legacy-model-profile"></a>\n')
        self.assertEqual(DOCS.check_moved_backlinks(self.root), 2)

    def test_real_manifest_cannot_replace_frozen_source_hash(self):
        manifest = json.loads((ROOT / DOCS.ARCHIVE / "manifest.json").read_bytes())
        manifest["documents"][0]["source_sha256"] = "0" * 64
        self.write(f"{DOCS.ARCHIVE}/manifest.json", json.dumps(manifest))
        with self.assertRaisesRegex(ValueError, "Frozen archive source"):
            DOCS.check_archive(self.root)

    def test_actual_entry_navigation_and_archive(self):
        self.assertTrue(DOCS.check(ROOT).startswith("PASS:"))


class LanguageManifestTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="suzaku-doc-language-test-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.portable = {
            "data/offline-packs/README.md": "docs/zh-CN/data/offline-packs/README.md",
            "sdk/offline-packs/README.md": "docs/zh-CN/sdk/offline-packs/README.md",
        }
        self.sources = frozenset({"README.md", "docs/languages.md", *self.portable})
        for name, value in (
                ("CURRENT_DOCUMENTS", self.sources),
                ("LEGACY_FRAGMENTS", {"README.md": ("legacy-entry",)}),
                ("PORTABLE_CATALOGS", frozenset(self.portable))):
            patcher = mock.patch.object(DOCS, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)
        self.manifest = {
            "format": 1,
            "default_language": "en",
            "historical_language_policy": "preserve-original",
            "translations": {"zh-CN": {"label": "简体中文", "status": "reference"}},
            "pages": [
                {"source": "README.md", "translations": {"zh-CN": "README.zh-CN.md"}},
                {"source": "docs/languages.md", "translations": {}},
                *({"source": source, "translations": {"zh-CN": target}, "navigation": "catalog"}
                  for source, target in self.portable.items()),
            ],
            "legacy_fragments": {"README.md": ["legacy-entry"]},
        }
        self.source_text = '# English entry\n\n[简体中文](README.zh-CN.md)\n\n<a id="legacy-entry"></a>\n'
        self.write("README.md", self.source_text)
        self.write("README.zh-CN.md", "# 中文参考\n\n[English](README.md)\n")
        catalog = "# Documentation languages\n\n"
        for source, target in {"README.md": "README.zh-CN.md", **self.portable}.items():
            for path in (source, target):
                relative = posixpath.relpath(path, "docs")
                catalog += f"[Page]({relative})\n"
        self.write("docs/languages.md", catalog)
        for source, target in self.portable.items():
            self.write(source, "# Portable pack guide\n\nData-only portable documentation.\n")
            relative = posixpath.relpath(source, posixpath.dirname(target))
            self.write(target, f"# 中文参考\n\n[English]({relative})\n")

    def write(self, path, text):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def check_manifest(self, manifest=None):
        value = self.manifest if manifest is None else manifest
        self.write("docs/documentation.json", json.dumps(value, ensure_ascii=False) + "\n")
        return DOCS.check_language_manifest(self.root)

    def test_language_manifest_accepts_direct_pairs_and_portable_catalogs(self):
        sources, pairs, links = self.check_manifest()
        self.assertEqual((sources, pairs), (4, 3))
        self.assertGreater(links, 0)

    def test_language_manifest_rejects_missing_and_unknown_top_fields(self):
        for field in self.manifest:
            with self.subTest(missing=field):
                manifest = copy.deepcopy(self.manifest)
                del manifest[field]
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)
        manifest = dict(self.manifest, unexpected=True)
        with self.assertRaises(ValueError):
            self.check_manifest(manifest)

    def test_language_manifest_rejects_wrong_versions_policies_and_shapes(self):
        for field, value in (
                ("format", True), ("format", "1"), ("format", 2),
                ("default_language", "zh-CN"),
                ("historical_language_policy", "translate-originals"),
                ("translations", []), ("pages", {}), ("legacy_fragments", [])):
            with self.subTest(field=field, value=value):
                manifest = copy.deepcopy(self.manifest)
                manifest[field] = value
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_language_manifest_rejects_duplicate_json_keys_at_each_level(self):
        raw = json.dumps(self.manifest, ensure_ascii=False)
        for old, new in (
                ('"format": 1', '"format": 1, "format": 1'),
                ('"zh-CN": {', '"zh-CN": {}, "zh-CN": {'),
                ('"source": "README.md"', '"source": "README.md", "source": "README.md"')):
            with self.subTest(key=old):
                self.write("docs/documentation.json", raw.replace(old, new, 1))
                with self.assertRaises(ValueError):
                    DOCS.check_language_manifest(self.root)

    def test_language_manifest_rejects_malformed_json_and_nonobject_roots(self):
        for raw in ('{"format":', '[]', 'null', 'true'):
            with self.subTest(raw=raw):
                self.write("docs/documentation.json", raw)
                with self.assertRaises(ValueError):
                    DOCS.check_language_manifest(self.root)

    def test_language_manifest_rejects_invalid_locale_metadata(self):
        for metadata in (
                {"label": "简体中文", "status": "current"},
                {"label": None, "status": "reference"},
                {"label": "简体中文", "status": "reference", "unknown": True}):
            with self.subTest(metadata=metadata):
                manifest = copy.deepcopy(self.manifest)
                manifest["translations"]["zh-CN"] = metadata
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_language_manifest_rejects_unknown_missing_and_invalid_row_fields(self):
        for row in (
                {"source": "README.md"},
                {"translations": {"zh-CN": "README.zh-CN.md"}},
                {"source": "README.md", "translations": []},
                {"source": "README.md", "translations": [], "extra": True},
                {"source": "README.md", "translations": {"zh-CN": "README.zh-CN.md"}, "extra": True},
                {"source": "README.md", "translations": {"zh-CN": "README.zh-CN.md"}, "navigation": "catalog"},
                {"source": "README.md", "translations": {"zh-CN": "README.zh-CN.md"}, "navigation": "other"}):
            with self.subTest(row=row):
                manifest = copy.deepcopy(self.manifest)
                manifest["pages"][0] = row
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_language_manifest_rejects_undeclared_translation_locale(self):
        self.manifest["pages"][0]["translations"]["fr"] = "docs/zh-CN/french.md"
        self.write("docs/zh-CN/french.md", "# Reference\n\n[English](../../README.md)\n")
        with self.assertRaises(ValueError):
            self.check_manifest()

    def test_language_manifest_rejects_duplicate_sources_and_references(self):
        manifest = copy.deepcopy(self.manifest)
        manifest["pages"].append(copy.deepcopy(manifest["pages"][0]))
        with self.assertRaises(ValueError):
            self.check_manifest(manifest)
        manifest = copy.deepcopy(self.manifest)
        manifest["pages"][1]["translations"] = {"zh-CN": "README.zh-CN.md"}
        with self.assertRaises(ValueError):
            self.check_manifest(manifest)

    def test_language_manifest_rejects_source_reference_overlap(self):
        self.manifest["pages"].append({"source": "README.zh-CN.md", "translations": {}})
        with self.assertRaises(ValueError):
            self.check_manifest()

    def test_language_manifest_rejects_missing_required_source(self):
        self.manifest["pages"] = [row for row in self.manifest["pages"]
                                  if row["source"] != "docs/languages.md"]
        with self.assertRaises(ValueError):
            self.check_manifest()

    def test_language_manifest_rejects_unregistered_reference_files(self):
        self.write("docs/zh-CN/unregistered.md", "# 未登记参考\n")
        with self.assertRaises(ValueError):
            self.check_manifest()

    def test_language_manifest_rejects_unsafe_or_noncanonical_source_paths(self):
        for path in ("/README.md", "../outside.md", "docs/../README.md", "docs//guide.md",
                     "docs/./guide.md", "docs\\guide.md", "docs/guide.txt", "file:guide.md",
                     "docs/guide.md?view=1.md", "docs/guide.md#entry.md", "docs/%67uide.md", None):
            with self.subTest(path=path):
                manifest = copy.deepcopy(self.manifest)
                manifest["pages"].append({"source": path, "translations": {}})
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_language_manifest_rejects_unsafe_or_misplaced_reference_paths(self):
        for path in ("docs/reference.md", "README.es.md", "docs/zh-CN/../reference.md",
                     "docs/zh-CN//reference.md", "docs/zh-CN/reference.txt", "/reference.md",
                     "file:reference.md", "docs/zh-CN/reference.md?view=1.md",
                     "docs/zh-CN/reference.md#entry.md", "docs/zh-CN/%72eference.md", None):
            with self.subTest(path=path):
                manifest = copy.deepcopy(self.manifest)
                manifest["pages"][0]["translations"]["zh-CN"] = path
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_document_path_rejects_url_syntax_even_when_literal_files_exist(self):
        for path in ("file:guide.md", "docs/guide.md?view=1.md", "docs/guide.md#entry.md",
                     "docs/%67uide.md"):
            with self.subTest(path=path):
                self.write(path, "# Literal filename fixture\n")
                with self.assertRaises(ValueError):
                    DOCS.document_path(self.root, path)

    def test_language_manifest_rejects_missing_or_symlinked_documents(self):
        for path in ("README.md", "README.zh-CN.md"):
            with self.subTest(path=path):
                target = self.root / path
                original = target.read_text(encoding="utf-8")
                target.unlink()
                with self.assertRaises(ValueError):
                    self.check_manifest()
                self.write("docs/symlink-target.md", original)
                target.symlink_to(self.root / "docs/symlink-target.md")
                with self.assertRaises(ValueError):
                    self.check_manifest()
                target.unlink()
                self.write(path, original)

    def test_language_manifest_rejects_symlinked_parent_directories(self):
        original = self.root / "data"
        stored = self.root / "stored-data"
        original.rename(stored)
        original.symlink_to(stored, target_is_directory=True)
        with self.assertRaises(ValueError):
            self.check_manifest()

    def test_language_manifest_requires_an_english_ascii_h1(self):
        for title in ("# 中文入口", "# 12345", "## English entry", "```md\n# English entry\n```"):
            with self.subTest(title=title):
                self.write("README.md", self.source_text.replace("# English entry", title, 1))
                with self.assertRaises(ValueError):
                    self.check_manifest()

    def test_language_manifest_requires_direct_pair_links_in_both_directions(self):
        for path, text in (
                ("README.md", '# English entry\n\n<a id="legacy-entry"></a>\n'),
                ("README.zh-CN.md", "# 中文参考\n"),
                (next(iter(self.portable.values())), "# 中文参考\n")):
            with self.subTest(path=path):
                target = self.root / path
                original = target.read_text(encoding="utf-8")
                self.write(path, text)
                with self.assertRaises(ValueError):
                    self.check_manifest()
                self.write(path, original)

    def test_language_manifest_requires_catalog_links_to_both_portable_pages(self):
        original = (self.root / "docs/languages.md").read_text(encoding="utf-8")
        for source, reference in self.portable.items():
            for target in (source, reference):
                with self.subTest(target=target):
                    relative = posixpath.relpath(target, "docs")
                    self.write("docs/languages.md", original.replace(f"[Page]({relative})\n", ""))
                    with self.assertRaises(ValueError):
                        self.check_manifest()
        self.write("docs/languages.md", original)

    def test_language_manifest_requires_both_sides_of_nonportable_pairs_in_catalog(self):
        original = (self.root / "docs/languages.md").read_text(encoding="utf-8")
        for page in ("README.md", "README.zh-CN.md"):
            with self.subTest(page=page):
                self.write("docs/languages.md", original.replace(f"[Page](../{page})\n", ""))
                with self.assertRaisesRegex(ValueError, "Language pair missing from catalog"):
                    self.check_manifest()

    def test_removing_both_a_required_translation_and_its_registration_fails(self):
        self.manifest["pages"][0]["translations"] = {}
        (self.root / "README.zh-CN.md").unlink()
        self.write("README.md", '# English entry\n\n<a id="legacy-entry"></a>\n')
        with self.assertRaisesRegex(ValueError, "Missing Chinese references"):
            self.check_manifest()

    def test_new_guide_in_manifest_needs_a_reference_even_before_it_is_required(self):
        self.write("docs/new.md", "# Another guide\n")
        self.manifest["pages"].append({"source": "docs/new.md", "translations": {}})
        with self.assertRaisesRegex(ValueError, "Missing Chinese references.*docs/new.md"):
            self.check_manifest()

    def test_language_manifest_requires_explicit_portable_navigation_exception(self):
        for value in (None, "other"):
            with self.subTest(value=value):
                manifest = copy.deepcopy(self.manifest)
                if value is None:
                    del manifest["pages"][2]["navigation"]
                else:
                    manifest["pages"][2]["navigation"] = value
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_language_manifest_validates_all_source_and_reference_links(self):
        for path, suffix in (("README.md", "[bad](docs/missing.md)\n"),
                             ("README.zh-CN.md", "[bad](README.md#missing)\n")):
            with self.subTest(path=path):
                target = self.root / path
                original = target.read_text(encoding="utf-8")
                self.write(path, original + suffix)
                with self.assertRaises(ValueError):
                    self.check_manifest()
                self.write(path, original)

    def test_language_manifest_preserves_required_legacy_alias_declarations(self):
        for value in ({}, {"README.md": []}, {"unknown.md": ["legacy-entry"]}):
            with self.subTest(value=value):
                manifest = copy.deepcopy(self.manifest)
                manifest["legacy_fragments"] = value
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)

    def test_language_manifest_checks_declared_aliases_against_real_headings(self):
        self.manifest["legacy_fragments"]["README.md"].append("missing-entry")
        with self.assertRaises(ValueError):
            self.check_manifest()
        self.manifest["legacy_fragments"]["README.md"] = ["legacy-entry"]
        self.write("README.md", self.source_text.replace('<a id="legacy-entry"></a>', ""))
        with self.assertRaises(ValueError):
            self.check_manifest()

    def test_language_manifest_rejects_invalid_or_duplicate_alias_declarations(self):
        for aliases in ("legacy-entry", ["legacy-entry", "legacy-entry"], ["legacy-entry", ""],
                        ["legacy-entry", None]):
            with self.subTest(aliases=aliases):
                manifest = copy.deepcopy(self.manifest)
                manifest["legacy_fragments"]["README.md"] = aliases
                with self.assertRaises(ValueError):
                    self.check_manifest(manifest)


class ActualLanguageManifestTests(unittest.TestCase):
    def setUp(self):
        manifest = json.loads((ROOT / "docs/documentation.json").read_bytes())
        self.pairs = [(page["source"], page["translations"]["zh-CN"])
                      for page in manifest["pages"] if "zh-CN" in page["translations"]]

    def test_actual_language_manifest_and_navigation(self):
        sources, pairs, links = DOCS.check_language_manifest(ROOT)
        self.assertGreaterEqual(sources, len(DOCS.CURRENT_DOCUMENTS))
        self.assertEqual(pairs, sources - 1)  # Only the shared language index stands alone.
        self.assertIn("docs/advanced/README.md", DOCS.CURRENT_DOCUMENTS)
        self.assertGreater(links, 0)

    def test_language_catalog_keeps_each_reference_beside_its_source(self):
        catalog = "docs/languages.md"
        rows = [tuple(DOCS.local_paths(line, catalog))
                for line in (ROOT / catalog).read_bytes().splitlines() if line.startswith(b"|")]
        self.assertCountEqual([row for row in rows if row], self.pairs)

    def test_current_guides_are_reachable_without_switching_languages_or_using_the_catalog(self):
        for index, pages in (("docs/README.md", {en for en, _ in self.pairs}),
                             ("docs/zh-CN/README.md", {zh for _, zh in self.pairs})):
            with self.subTest(index=index):
                seen = set()
                pending = {index}
                while pending:
                    page = pending.pop()
                    seen.add(page)
                    links = DOCS.local_paths((ROOT / page).read_bytes(), page)
                    pending.update(target for target in links if target in pages and target not in seen)
                self.assertEqual(pages, seen)


if __name__ == "__main__":
    unittest.main()
