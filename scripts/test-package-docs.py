#!/usr/bin/env python3
"""Static and temporary-tree checks for packaged documentation; no binaries run."""
import importlib.util
from html.parser import HTMLParser
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import sys
import tempfile
import unittest
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("suzaku_package_docs", ROOT / "scripts/package-docs.py")
DOCS = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = DOCS
SPEC.loader.exec_module(DOCS)
NAVIGATION = runpy.run_path(str(ROOT / "scripts/check-documentation.py"))


class ReadmeMedia(HTMLParser):
    """Markdown link checks do not see inline images or picture sources."""

    def __init__(self):
        super().__init__()
        self.images = []
        self.sources = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "img":
            self.images.append((attrs.get("src"), attrs.get("alt")))
        if tag == "source":
            self.sources.append((attrs.get("srcset"), attrs.get("media")))


class PackageDocumentation(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="suzaku-package-docs-test-")
        self.addCleanup(self.temporary.cleanup)
        self.base = Path(self.temporary.name)
        self.repo = self.base / "source"
        self.tree = self.base / "tar"
        self.repo.mkdir()
        self.tree.mkdir()
        for name in DOCS.ROOT_DOCUMENTS:
            self.write(name, f"# {name}\n\n[Documentation](docs/README.md).\n")
        for name in DOCS.LINKED_GUIDES:
            self.write(name, f"# {name}\n")
        self.write("README.zh-CN.md",
                   "# 中文参考\n\n[English](README.md) [Documentation](docs/zh-CN/README.md).\n")
        self.write("data/lexicons/README.md", "# Lexicons\n")
        for icon in ("suzaku-bird", "baihu", "qinglong", "xuanwu"):
            self.write(f"src/assets/icons/{icon}.svg", "<svg/>\n")
        self.write("data/offline-packs/README.md", "# Packs\n\n[Pack](example.json).\n")
        self.write("sdk/offline-packs/README.md", "# SDK\n\n[Tool](suzaku_pack.py) [Example](example.py).\n")
        for name in DOCS.FLAT_GUIDES:
            self.write(f"docs/{name}", "# Guide\n\n[Details](development/nested.md#details).\n")
        for name, text in {
            "README.md": "# Documentation\n\n[Users](users/README.md).\n",
            "users/README.md": "# Users\n\n[Guide](../ibus-candidates.md).\n",
            "development/nested.md": "# Details\n",
            "history/2026-10/archive.md": "# History\n",
            "history/2026-10/manifest.json": '{"format":1}\n',
            "functional-network.mmd": "flowchart LR\n  A-->B\n",
            "functional-tensor.json": '{"format":1}\n',
            "releases/README.md": "# Source versions\n",
            "releases/0.9.9.md": "# 0.9.9\n",
            "releases/0.10.0.md": "# 0.10.0\n",
            "languages.md": (
                "# Documentation languages\n\n"
                "[English](README.md) [Chinese](zh-CN/README.md)\n"
                "[Project](../README.zh-CN.md) [Manifest](documentation.json).\n"
            ),
            "zh-CN/README.md": (
                "# 中文文档\n\n[English](../README.md) "
                "[Project](../../README.zh-CN.md) [Details](development/nested.md).\n"
            ),
            "zh-CN/development/nested.md": "# 细节\n\n[English](../../development/nested.md#details).\n",
            "zh-CN/linux-packaging-data.md": "# Linux 安装参考\n\n<a id=\"release-policy\"></a>\n",
        }.items():
            self.write(f"docs/{name}", text)
        self.write("docs/documentation.json", json.dumps({
            "format": 1,
            "default_language": "en",
            "translations": {"zh-CN": {"label": "简体中文", "status": "reference"}},
            "pages": [
                {"source": "README.md", "translations": {"zh-CN": "README.zh-CN.md"}},
                {"source": "docs/README.md", "translations": {"zh-CN": "docs/zh-CN/README.md"}},
                {"source": "docs/languages.md", "translations": {}},
            ],
        }, ensure_ascii=False, indent=2) + "\n")

    def write(self, relative, text):
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path

    def staged(self):
        DOCS.stage(self.repo, self.tree)
        return self.tree / "share/doc/suzaku"

    def test_nested_indexes_archives_and_all_release_notes_keep_original_bytes(self):
        docroot = self.staged()
        DOCS.verify(self.repo, self.tree, "tar")
        for source in (self.repo / "docs").rglob("*"):
            if source.is_file():
                self.assertEqual((docroot / source.relative_to(self.repo)).read_bytes(), source.read_bytes())
        self.assertEqual((docroot / "data/lexicons/README.md").read_bytes(), b"# Lexicons\n")

    def test_both_flat_layouts_relocate_nested_guide_links(self):
        docroot = self.staged()
        for guide in DOCS.FLAT_GUIDES:
            self.assertIn("](docs/development/nested.md#details)", (docroot / guide).read_text())
            outer_name = "README.md" if guide == "linux-packaging-data.md" else guide
            self.assertIn("](share/doc/suzaku/docs/development/nested.md#details)",
                          (self.tree / outer_name).read_text())
            self.assertEqual((docroot / "docs/development/nested.md").read_text(), "# Details\n")

    def test_debian_layout_reuses_exact_share_tree_without_outer_flat_guides(self):
        self.staged()
        deb = self.base / "deb/usr"
        shutil.copytree(self.tree / "share", deb / "share")
        DOCS.verify(self.repo, deb, "deb")
        self.assertFalse((deb / "README.md").exists())

    def test_locale_navigation_and_manifest_keep_paths_and_bytes_in_both_layouts(self):
        self.staged()
        deb = self.base / "deb/usr"
        shutil.copytree(self.tree / "share", deb / "share")
        expected = (
            "README.zh-CN.md", "docs/documentation.json", "docs/languages.md",
            "docs/zh-CN/README.md", "docs/zh-CN/development/nested.md",
        )
        for layout, tree in (("tar", self.tree), ("deb", deb)):
            with self.subTest(layout=layout):
                DOCS.verify(self.repo, tree, layout)
                docroot = tree / "share/doc/suzaku"
                for relative in expected:
                    self.assertEqual((docroot / relative).read_bytes(),
                                     (self.repo / relative).read_bytes(), relative)
                self.assertIn("](README.md)", (docroot / "README.zh-CN.md").read_text())
                self.assertIn("](development/nested.md)",
                              (docroot / "docs/zh-CN/README.md").read_text())
                self.assertFalse((tree / "README.zh-CN.md").exists())

    def test_flat_guide_locale_and_language_links_resolve_in_both_package_locations(self):
        self.write("docs/linux-packaging-data.md", (
            "# Guide\n\n[Chinese](zh-CN/linux-packaging-data.md#release-policy) "
            "[Languages](languages.md).\n"
        ))
        docroot = self.staged()
        flat = (docroot / "linux-packaging-data.md").read_text()
        outer = (self.tree / "README.md").read_text()
        self.assertIn("](docs/zh-CN/linux-packaging-data.md#release-policy)", flat)
        self.assertIn("](docs/languages.md)", flat)
        self.assertIn("](share/doc/suzaku/docs/zh-CN/linux-packaging-data.md#release-policy)", outer)
        self.assertIn("](share/doc/suzaku/docs/languages.md)", outer)
        DOCS.verify(self.repo, self.tree, "tar")
        deb = self.base / "deb/usr"
        shutil.copytree(self.tree / "share", deb / "share")
        DOCS.verify(self.repo, deb, "deb")
        self.assertEqual((deb / "share/doc/suzaku/linux-packaging-data.md").read_text(), flat)

    def test_verification_requires_unchanged_locale_readme_manifest_and_navigation(self):
        self.staged()
        deb = self.base / "deb/usr"
        shutil.copytree(self.tree / "share", deb / "share")
        for layout, tree in (("tar", self.tree), ("deb", deb)):
            for relative in ("README.zh-CN.md", "docs/documentation.json", "docs/languages.md",
                             "docs/zh-CN/README.md", "docs/zh-CN/development/nested.md"):
                with self.subTest(layout=layout, relative=relative):
                    target = tree / "share/doc/suzaku" / relative
                    original = target.read_bytes()
                    target.unlink()
                    with self.assertRaisesRegex(ValueError, "Missing packaged documentation"):
                        DOCS.verify(self.repo, tree, layout)
                    target.write_bytes(b"changed\n")
                    with self.assertRaisesRegex(ValueError, "differs from source/layout"):
                        DOCS.verify(self.repo, tree, layout)
                    target.write_bytes(original)
            DOCS.verify(self.repo, tree, layout)

    def test_actual_repository_ships_language_inventory_and_all_locale_pages_in_both_layouts(self):
        tar = self.base / "actual-tar"
        tar.mkdir()
        DOCS.stage(ROOT, tar)
        payloads = (
            ("data/offline-packs", "offline-packs", sorted((ROOT / "data/offline-packs").glob("*.json"))),
            ("sdk/offline-packs", "offline-pack-sdk",
             [ROOT / "sdk/offline-packs" / name for name in ("suzaku_pack.py", "example.py")]),
        )
        for _, runtime, sources in payloads:
            destination = tar / "share/suzaku" / runtime
            destination.mkdir(parents=True)
            for source in sources:
                shutil.copyfile(source, destination / source.name)
        deb = self.base / "actual-deb/usr"
        shutil.copytree(tar / "share", deb / "share")
        expected = ["README.md", "README.zh-CN.md", "docs/documentation.json", "docs/languages.md",
                    "docs/users/first-draft.png", "docs/users/first-draft.webp"]
        icons = [f"src/assets/icons/{name}.svg" for name in ("suzaku-bird", "baihu", "qinglong", "xuanwu")]
        panels = [f"docs/users/themes/{name}.png" for name in ("suzaku", "baihu", "qinglong", "xuanwu")]
        expected.extend(icons + panels)
        locale = ROOT / "docs/zh-CN"
        self.assertTrue(locale.is_dir())
        expected.extend(path.relative_to(ROOT).as_posix() for path in locale.rglob("*")
                        if path.is_file())
        self.assertIn("docs/zh-CN/development/testing.md", expected)
        self.assertIn("docs/zh-CN/data/offline-packs/README.md", expected)
        self.assertIn("docs/zh-CN/sdk/offline-packs/README.md", expected)
        for layout, tree in (("tar", tar), ("deb", deb)):
            with self.subTest(layout=layout):
                DOCS.verify(ROOT, tree, layout)
                docroot = tree / "share/doc/suzaku"
                for readme in ("README.md", "README.zh-CN.md"):
                    media = ReadmeMedia()
                    text = (docroot / readme).read_text(encoding="utf-8")
                    media.feed(text)
                    media.close()
                    for icon in icons:
                        self.assertIn((icon, ""), media.images)
                    for panel in panels:
                        self.assertRegex(text, r"!\[[^\]]+\]\(" + re.escape(panel) + r"\)")
                    self.assertTrue(any(path == "docs/users/first-draft.png" and alt
                                        for path, alt in media.images))
                    self.assertIn(("docs/users/first-draft.webp", "(prefers-reduced-motion: no-preference)"),
                                  media.sources)
                    for path, _ in media.images + media.sources:
                        self.assertIn(path, expected)
                for relative in expected:
                    original = (ROOT / relative).read_bytes()
                    intended = original
                    for source_directory, runtime, sources in payloads:
                        if relative != f"docs/zh-CN/{source_directory}/README.md":
                            continue
                        for source in sources:
                            old = f"(../../../../{source_directory}/{source.name})".encode()
                            new = f"(../../../../../../suzaku/{runtime}/{source.name})".encode()
                            intended = intended.replace(old, new)
                        self.assertNotEqual(intended, original, "reference payload links must be relocated")
                        backlink = f"[English source](../../../../{source_directory}/README.md)".encode()
                        self.assertIn(backlink, intended)
                    self.assertEqual((docroot / relative).read_bytes(), intended, relative)
                manifest = json.loads((docroot / "docs/documentation.json").read_text())
                self.assertEqual(manifest["default_language"], "en")
                self.assertEqual(manifest["translations"]["zh-CN"]["status"], "reference")
                for page in manifest["pages"]:
                    self.assertTrue((docroot / page["source"]).is_file(), page["source"])
                    for translated in page["translations"].values():
                        self.assertTrue((docroot / translated).is_file(), translated)
                language_index = docroot / "docs/languages.md"
                for target in re.findall(r"\]\(([^\s)]+)\)", language_index.read_text()):
                    uri = urlsplit(target)
                    if uri.scheme or uri.netloc or not uri.path:
                        continue
                    destination = (language_index.parent / unquote(uri.path)).resolve()
                    self.assertTrue(destination.is_relative_to(docroot.resolve()), target)
                    self.assertTrue(destination.is_file(), target)
                for source_directory, runtime, sources in payloads:
                    reference = docroot / f"docs/zh-CN/{source_directory}/README.md"
                    targets = re.findall(r"\]\(([^\s)]+)\)", reference.read_text())
                    self.assertEqual(len(targets), len(sources) + 1, "payloads plus English-source navigation")
                    for target in targets:
                        destination = (reference.parent / unquote(urlsplit(target).path)).resolve()
                        self.assertTrue(destination.is_relative_to((tree / "share").resolve()), target)
                        self.assertTrue(destination.is_file(), target)
                    for source in sources:
                        target = f"../../../../../../suzaku/{runtime}/{source.name}"
                        self.assertIn(target, targets)
                        self.assertEqual((reference.parent / target).resolve(),
                                         tree / "share/suzaku" / runtime / source.name)

    def test_all_local_markdown_destinations_ship_in_both_layouts(self):
        DOCS.stage(ROOT, self.tree)
        deb = self.base / "deb/usr"
        shutil.copytree(self.tree / "share", deb / "share")
        for layout, tree in (("tar", self.tree), ("deb", deb)):
            with self.subTest(layout=layout):
                missing, headings = set(), {}
                for page in tree.rglob("*.md"):
                    for _, _, target in NAVIGATION["markdown_targets"](page.read_bytes()):
                        uri = urlsplit(target.decode().strip("<>"))
                        path = unquote(uri.path)
                        if uri.scheme or uri.netloc or (path and not path.endswith((".md", ".mmd"))):
                            continue
                        destination = (page.parent / path if path else page).resolve()
                        self.assertTrue(destination.is_relative_to(tree.resolve()), target)
                        if not destination.is_file():
                            missing.add(destination.relative_to(tree.resolve()).as_posix())
                        elif uri.fragment and destination.suffix == ".md":
                            if destination not in headings:
                                headings[destination] = NAVIGATION["headings"](destination.read_bytes())
                            self.assertIn(unquote(uri.fragment), headings[destination], (page.name, target))
                self.assertEqual(sorted(missing), [])

    def test_reference_payload_relocation_preserves_navigation_and_every_other_byte(self):
        pack = self.write("data/offline-packs/example.json", '{"format_version":1}\n')
        tool = self.write("sdk/offline-packs/suzaku_pack.py", "# Authored SDK fixture\n")
        example = self.write("sdk/offline-packs/example.py", "# Authored example fixture\n")
        self.write("sdk/offline-packs/private.py", "# Not a shipped SDK payload\n")
        pack_source = (
            '# Chinese pack reference\n\n'
            '[English source](../../../../data/offline-packs/README.md)\n'
            '[Languages](../../../languages.md)\n'
            '[Pack](../../../../data/offline-packs/example.json?q=one#entry)\n'
            '[asset]: <../../../../data/offline-packs/example.json#entry> "A title"\n'
            '[Missing](../../../../data/offline-packs/missing.json)\n'
            '[Other JSON](../../../functional-tensor.json)\n'
            '[Remote](https://example.test/example.json#entry) [Anchor](#here)\n'
            '```md\n[Example](../../../../data/offline-packs/example.json)\n```\n'
        )
        sdk_source = (
            '# Chinese SDK reference\n\n'
            '[English source](../../../../sdk/offline-packs/README.md)\n'
            '[Languages](../../../languages.md)\n'
            '[Tool](../../../../sdk/offline-packs/suzaku_pack.py)\n'
            '[Example](../../../../sdk/offline-packs/example.py#usage)\n'
            '[Private](../../../../sdk/offline-packs/private.py)\n'
        )
        sources = {
            "docs/zh-CN/data/offline-packs/README.md": pack_source,
            "docs/zh-CN/sdk/offline-packs/README.md": sdk_source,
        }
        for relative, text in sources.items():
            self.write(relative, text)
        other = self.write("docs/zh-CN/data/offline-packs/other.md", pack_source)
        expected = {
            "docs/zh-CN/data/offline-packs/README.md": pack_source.replace(
                '[Pack](../../../../data/offline-packs/example.json?q=one#entry)',
                '[Pack](../../../../../../suzaku/offline-packs/example.json?q=one#entry)').replace(
                '[asset]: <../../../../data/offline-packs/example.json#entry> "A title"',
                '[asset]: <../../../../../../suzaku/offline-packs/example.json#entry> "A title"'),
            "docs/zh-CN/sdk/offline-packs/README.md": sdk_source.replace(
                '[Tool](../../../../sdk/offline-packs/suzaku_pack.py)',
                '[Tool](../../../../../../suzaku/offline-pack-sdk/suzaku_pack.py)').replace(
                '[Example](../../../../sdk/offline-packs/example.py#usage)',
                '[Example](../../../../../../suzaku/offline-pack-sdk/example.py#usage)'),
        }
        self.staged()
        for source, runtime in ((pack, "offline-packs"), (tool, "offline-pack-sdk"),
                                (example, "offline-pack-sdk")):
            destination = self.tree / "share/suzaku" / runtime / source.name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, destination)
        deb = self.base / "deb/usr"
        shutil.copytree(self.tree / "share", deb / "share")
        for layout, tree in (("tar", self.tree), ("deb", deb)):
            docroot = tree / "share/doc/suzaku"
            for relative, intended in expected.items():
                with self.subTest(layout=layout, relative=relative):
                    target = docroot / relative
                    self.assertEqual(target.read_bytes(), intended.encode())
                    self.assertEqual((self.repo / relative).read_bytes(), sources[relative].encode())
                    for destination in re.findall(r"\]\(([^\s)]+)\)", intended):
                        if destination.startswith("../../../../../../suzaku/"):
                            payload = (target.parent / urlsplit(destination).path).resolve()
                            self.assertTrue(payload.is_file(), destination)
                    for navigation in ("../../../languages.md",
                                       f"../../../../{relative.split('/zh-CN/', 1)[1]}"):
                        self.assertIn(f"]({navigation})", intended)
                        self.assertTrue((target.parent / navigation).resolve().is_file())
                    target.write_bytes(sources[relative].encode())
                    with self.assertRaisesRegex(ValueError, "differs from source/layout"):
                        DOCS.verify(self.repo, tree, layout)
                    target.write_bytes(intended.replace('[Languages](../../../languages.md)\n', '').encode())
                    with self.assertRaisesRegex(ValueError, "differs from source/layout"):
                        DOCS.verify(self.repo, tree, layout)
                    target.unlink()
                    with self.assertRaisesRegex(ValueError, "Missing packaged documentation"):
                        DOCS.verify(self.repo, tree, layout)
                    target.write_bytes(intended.encode())
            self.assertEqual((docroot / other.relative_to(self.repo)).read_bytes(), other.read_bytes())
            DOCS.verify(self.repo, tree, layout)

    def test_reference_payload_relocation_does_not_follow_source_symlinks(self):
        self.write("outside.json", "not an authored pack\n")
        (self.repo / "data/offline-packs/linked.json").symlink_to(self.repo / "outside.json")
        text = '[Linked](../../../../data/offline-packs/linked.json)\n'
        relative = "docs/zh-CN/data/offline-packs/README.md"
        self.write(relative, text)
        docroot = self.staged()
        self.assertEqual((docroot / relative).read_text(), text)
        DOCS.verify(self.repo, self.tree, "tar")

    def test_companion_guides_point_to_existing_payload_layout_without_copying_programs(self):
        docroot = self.staged()
        pack_guide = docroot / "data/offline-packs/README.md"
        sdk_guide = docroot / "sdk/offline-packs/README.md"
        self.assertIn("](../../../../suzaku/offline-packs/example.json)", pack_guide.read_text())
        self.assertIn("](../../../../suzaku/offline-pack-sdk/suzaku_pack.py)", sdk_guide.read_text())
        self.assertIn("](../../../../suzaku/offline-pack-sdk/example.py)", sdk_guide.read_text())
        self.assertEqual((pack_guide.parent / "../../../../suzaku/offline-packs").resolve(),
                         self.tree / "share/suzaku/offline-packs")
        self.assertEqual((sdk_guide.parent / "../../../../suzaku/offline-pack-sdk").resolve(),
                         self.tree / "share/suzaku/offline-pack-sdk")
        self.assertFalse((sdk_guide.parent / "suzaku_pack.py").exists())

    def test_relocation_preserves_urls_fragments_titles_and_reference_links(self):
        source = (
            '[Nested](users/README.md#start) [Source](../DEVELOPMENT.md?q=one#build)\n'
            '[Space](<users/quick start.md#start> "A title")\n'
            '[Remote](https://example.test/a.md#x) [Anchor](#here) [Absolute](/tmp/a.md)\n'
            '[user]: users/README.md#start "Title"\n'
            '```md\n[Example](example.md)\n```\n'
        )
        result = DOCS.relocate_markdown(source, "share/doc/suzaku")
        self.assertEqual(result, (
            '[Nested](share/doc/suzaku/docs/users/README.md#start) '
            '[Source](share/doc/suzaku/DEVELOPMENT.md?q=one#build)\n'
            '[Space](<share/doc/suzaku/docs/users/quick start.md#start> "A title")\n'
            '[Remote](https://example.test/a.md#x) [Anchor](#here) [Absolute](/tmp/a.md)\n'
            '[user]: share/doc/suzaku/docs/users/README.md#start "Title"\n'
            '```md\n[Example](example.md)\n```\n'
        ))

    def test_unselected_source_and_personal_data_are_not_copied(self):
        self.write("src/main.rs", "not documentation\n")
        self.write("data/lexicons/resources.json", "not a selected document\n")
        self.write("home/person/preferences.json", "private\n")
        self.staged()
        copied = {path.relative_to(self.tree).as_posix() for path in self.tree.rglob("*") if path.is_file()}
        self.assertFalse(any("preferences" in name or "main.rs" in name or "resources.json" in name
                             for name in copied))

    def test_source_file_symlink_is_rejected_before_any_copy(self):
        (self.repo / "docs/linked.md").symlink_to(self.repo / "README.md")
        with self.assertRaisesRegex(ValueError, "Unexpected documentation input"):
            DOCS.stage(self.repo, self.tree)
        self.assertEqual(list(self.tree.iterdir()), [])

    def test_source_directory_symlink_is_rejected(self):
        (self.repo / "docs/linked").symlink_to(self.repo / "data", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "Unexpected documentation input"):
            DOCS.stage(self.repo, self.tree)

    def test_selected_root_symlink_is_rejected(self):
        (self.repo / "README.md").unlink()
        (self.repo / "README.md").symlink_to(self.repo / "SECURITY.md")
        with self.assertRaisesRegex(ValueError, "regular file"):
            DOCS.stage(self.repo, self.tree)

    def test_demo_does_not_admit_other_images_or_linked_captures(self):
        for relative in ("docs/users/other.png", "docs/first-draft.webp", "docs/users/first-draft.gif",
                         "docs/users/themes/other.png"):
            with self.subTest(relative=relative):
                extra = self.write(relative, "unexpected")
                with self.assertRaisesRegex(ValueError, "Unexpected documentation input"):
                    DOCS.source_documents(self.repo)
                extra.unlink()
        (self.repo / "docs/users/first-draft.png").symlink_to(self.repo / "README.md")
        with self.assertRaisesRegex(ValueError, "Unexpected documentation input"):
            DOCS.source_documents(self.repo)

    def test_linked_guides_are_an_explicit_selection(self):
        excluded = ("android/local.properties", "android/app/build/notes.md", "tests/fixture.rs",
                    ".github/workflows/ci.yml", "src/extra.md", "vendor/fontdue/README.md")
        for path in excluded:
            self.write(path, "unrelated fixture")
        root = self.staged()
        for path in DOCS.LINKED_GUIDES:
            self.assertEqual((root / path).read_bytes(), (self.repo / path).read_bytes())
        for path in excluded:
            self.assertFalse((root / path).exists(), path)
        (self.repo / "android").rename(self.repo / "moved")
        (self.repo / "android").symlink_to(self.repo / "moved", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "directory must not be a symlink"):
            DOCS.source_documents(self.repo)

    def test_only_readme_icons_are_mirrored_from_the_icon_directory(self):
        unused = self.write("src/assets/icons/other.svg", "not a README asset")
        self.assertFalse((self.staged() / unused.relative_to(self.repo)).exists())
        icon = self.repo / "src/assets/icons/suzaku-bird.svg"
        icon.unlink()
        icon.symlink_to(unused)
        with self.assertRaisesRegex(ValueError, "regular file"):
            DOCS.source_documents(self.repo)
        icon.unlink()
        icon.parent.rename(self.repo / "icons")
        icon.parent.symlink_to(self.repo / "icons", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "directory must not be a symlink"):
            DOCS.source_documents(self.repo)

    def test_unexpected_extension_and_fifo_are_rejected(self):
        script = self.write("docs/do-not-execute.py", "raise SystemExit(99)\n")
        with self.assertRaisesRegex(ValueError, "Unexpected documentation input"):
            DOCS.stage(self.repo, self.tree)
        script.unlink()
        os.mkfifo(self.repo / "docs/fifo.md")
        with self.assertRaisesRegex(ValueError, "Unexpected documentation input"):
            DOCS.stage(self.repo, self.tree)

    def test_missing_portable_guide_is_rejected_before_copy(self):
        (self.repo / "docs/translation.md").unlink()
        with self.assertRaisesRegex(ValueError, "Missing portable documentation guide"):
            DOCS.stage(self.repo, self.tree)
        self.assertEqual(list(self.tree.iterdir()), [])

    def test_document_size_and_count_limits_are_enforced(self):
        previous = DOCS.MAX_FILE_BYTES, DOCS.MAX_FILES, DOCS.MAX_TOTAL_BYTES
        self.addCleanup(lambda: self.restore_limits(previous))
        DOCS.MAX_FILE_BYTES = 1
        with self.assertRaisesRegex(ValueError, "file-size limit"):
            DOCS.stage(self.repo, self.tree)
        DOCS.MAX_FILE_BYTES = previous[0]
        DOCS.MAX_FILES = 1
        with self.assertRaisesRegex(ValueError, "file-count limit"):
            DOCS.stage(self.repo, self.tree)
        DOCS.MAX_FILES = previous[1]
        DOCS.MAX_TOTAL_BYTES = 1
        with self.assertRaisesRegex(ValueError, "total-size limit"):
            DOCS.stage(self.repo, self.tree)

    @staticmethod
    def restore_limits(previous):
        DOCS.MAX_FILE_BYTES, DOCS.MAX_FILES, DOCS.MAX_TOTAL_BYTES = previous

    def test_preexisting_files_and_destination_symlinks_are_not_overwritten(self):
        external = self.base / "outside"
        external.mkdir()
        (self.tree / "share").symlink_to(external, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "must not be a symlink"):
            DOCS.stage(self.repo, self.tree)
        self.assertEqual(list(external.iterdir()), [])
        (self.tree / "share").unlink()
        self.staged()
        with self.assertRaisesRegex(ValueError, "Refusing to overwrite"):
            DOCS.stage(self.repo, self.tree)

    def test_verification_rejects_missing_changed_extra_and_symlink_files(self):
        docroot = self.staged()
        target = docroot / "docs/users/README.md"
        original = target.read_bytes()
        target.unlink()
        with self.assertRaisesRegex(ValueError, "Missing packaged documentation"):
            DOCS.verify(self.repo, self.tree, "tar")
        target.write_bytes(b"changed\n")
        with self.assertRaisesRegex(ValueError, "differs from source/layout"):
            DOCS.verify(self.repo, self.tree, "tar")
        target.write_bytes(original)
        extra = docroot / "docs/extra.md"
        extra.write_text("unexpected\n")
        with self.assertRaisesRegex(ValueError, "missing or unexpected"):
            DOCS.verify(self.repo, self.tree, "tar")
        extra.unlink()
        target.unlink()
        target.symlink_to(self.repo / "docs/users/README.md")
        with self.assertRaisesRegex(ValueError, "regular file"):
            DOCS.verify(self.repo, self.tree, "tar")

    def test_packaging_and_both_smokes_use_the_single_document_policy(self):
        package = (ROOT / "scripts/package-linux.sh").read_text()
        smoke = (ROOT / "scripts/test-linux-package.sh").read_text()
        self.assertIn('scripts/package-docs.py stage --repo "$suzaku_package_root"', package)
        self.assertNotIn("sed -E 's@\\]", package)
        self.assertIn('package-docs.py" check', smoke)
        self.assertIn('--layout tar', smoke)
        self.assertIn('--layout deb', smoke)
        self.assertIn('test-package-docs.py"', smoke)


if __name__ == "__main__":
    unittest.main()
