#!/usr/bin/env python3
"""Read-only navigation, bounded-entry and reversible-history checks (stdlib)."""
import argparse
import hashlib
import json
from pathlib import Path
import posixpath
import re
import unicodedata
from urllib.parse import quote, unquote, urlsplit, urlunsplit


ARCHIVE = "docs/history/2026-10/pre-reorganization"
SOURCE_COMMIT = "e3ce76e1620fd52ece28d2fe88dedd2bee0e1938"
# Immutable source bytes, independent of the editable archive manifest.
SOURCES = {
    "README.md": ("project-readme.md", "542a4ac6267c7b12463c5c77c03d336519949b7a0e169929cbcd67493a64c3ff"),
    "DEVELOPMENT.md": ("development.md", "625eae98b838772202de04fe829b56d2c31c6a884c46154600776517340147a6"),
    "data/lexicons/README.md": ("lexicons.md", "bc348ea9db049c07f5a24be6ef1b26926fddd7526aeceb408d7e55172df4112e"),
    "docs/functional-network.md": ("functional-network.md", "d2d4702eb583e97866e41f059cb912df4395f10b849e2c02996633e3de5e9fc5"),
    "docs/functional-network.mmd": ("functional-network.mmd", "574f42231591fa6720370cdbfa5357f4e6a27e2591d5e9b29e50cc124ed3eb66"),
    "docs/functional-tensor.json": ("functional-tensor.json", "2587e382220c0e633f4c61bd29baaf8b7150e5e489d5a3235da6175fde09085a"),
}
MAPPING = {source: f"{ARCHIVE}/{value[0]}" for source, value in SOURCES.items()}
READER_GUIDES = ("users/README.md", "advanced/README.md", "development/README.md")
LANGUAGE_ROOTS = (("README.md", "docs"), ("README.zh-CN.md", "docs/zh-CN"))
ENTRY_LIMITS = {
    "README.md": 120, "README.zh-CN.md": 120, "CONTRIBUTING.md": 120,
    "DEVELOPMENT.md": 120, "data/lexicons/README.md": 120,
    **{f"{tree}/{guide}": 120 for _, tree in LANGUAGE_ROOTS for guide in ("README.md", *READER_GUIDES)},
    "docs/users/getting-started.md": 200,
    "docs/development/architecture.md": 200, "docs/development/testing.md": 200,
    "docs/development/lexicons.md": 200, "docs/development/documentation.md": 120,
    "docs/history/README.md": 120, "docs/releases/README.md": 120, "docs/languages.md": 120,
    "docs/functional-network.md": 350, "android/README.md": 120, "tests/README.md": 120,
}
MAX_BYTES = 16 * 1024 * 1024

# Current English pages cannot silently disappear from the language manifest.
CURRENT_DOCUMENTS = frozenset({
    "tests/README.md",
    "android/README.md",
    "android/typing.md",
    "android/smart-mode.md",
    "android/assistant.md",
    "android/development.md",
    "README.md",
    "DEVELOPMENT.md",
    "docs/README.md",
    "docs/users/README.md",
    "docs/advanced/README.md",
    "docs/users/getting-started.md",
    "docs/ibus-candidates.md",
    "docs/shortcuts.md",
    "docs/model-providers.md",
    "docs/translation.md",
    "docs/interface-languages.md",
    "docs/linux-packaging-data.md",
    "docs/development/README.md",
    "docs/development/architecture.md",
    "docs/development/testing.md",
    "docs/development/lexicons.md",
    "docs/development/documentation.md",
    "docs/development/leselang-integration.md",
    "docs/development/silvortex-service-integration.md",
    "docs/development/silvortex-service-interface.md",
    "docs/development/silvortex-lan-handoff.md",
    "docs/functional-network.md",
    "docs/history/README.md",
    "docs/releases/README.md",
    "data/lexicons/README.md",
    "data/offline-packs/README.md",
    "sdk/offline-packs/README.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "docs/privacy.md",
    "docs/known-limitations.md",
    "docs/languages.md",
})
PORTABLE_CATALOGS = frozenset({
    "data/offline-packs/README.md", "sdk/offline-packs/README.md",
})
# Incoming fragments from existing guides survive the English migration.
LEGACY_FRAGMENTS = {
    "docs/functional-network.md": ("当前-rust-模块与职责",),
    "docs/ibus-candidates.md": (
        "中英日常写作词库",
        "中英词库扩充0692026-09-27",
        "偏好文件持久化088",
        "偏好频率缓存",
        "居家生活兜底词库未发布2026-10-02",
        "数字生活兜底词库未发布2026-10-02",
        "日常办事兜底词库未发布2026-10-02",
        "本机实装词库验收",
        "模型不可用时的本地兜底词库",
        "词库数据与实现分层",
    ),
    "docs/shortcuts.md": (
        "独立面板候选键盘操作",
    ),
    "docs/linux-packaging-data.md": (
        "从-080-开始的发布要求",
        "候选偏好文件",
        "原生候选分页与光标定位2026-10-03",
        "离线词库包与制包-sdk",
    ),
}



def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_file(root, relative):
    path = root / relative
    require(not path.is_symlink() and path.is_file(), f"Missing regular file: {relative}")
    require(path.resolve().is_relative_to(root.resolve()), f"Path escapes root: {relative}")
    require(path.stat().st_size <= MAX_BYTES, f"Oversized document: {relative}")
    return path.read_bytes()


def markdown_targets(raw):
    """Repository Markdown inline/reference destinations, excluding fenced examples.

    Byte offsets are used by the archive ledger. This is deliberately not a
    Markdown renderer: targets containing spaces use the standard angle syntax.
    """
    offset, fence = 0, None
    for line in raw.splitlines(keepends=True):
        marker = re.match(rb"^\s*(`{3,}|~{3,})", line)
        if marker:
            if fence is None:
                fence = marker[1]
            elif marker[1][:1] == fence[:1] and len(marker[1]) >= len(fence):
                fence = None
        elif fence is None:
            for match in re.finditer(rb"\]\((<[^>\n]+>|[^\s)]+)", line):
                yield offset + match.start(1), offset + match.end(1), match[1]
            match = re.match(rb"^ {0,3}\[[^\]\n]+\]:\s*(<[^>\n]+>|[^\s]+)", line)
            if match:
                yield offset + match.start(1), offset + match.end(1), match[1]
        offset += len(line)


def daily_test_moves(root):
    """Reconstruct only the moves recorded by the frozen archive ledger."""
    moves = {}
    for suite in ("daily_english", "daily_chinese", "daily_japanese", "daily_compatibility"):
        for fixture in (root / "tests" / suite).glob("daily_*.rs"):
            original = f"tests/{fixture.name}"
            require(original not in moves and not (root / original).exists(),
                    f"Ambiguous daily fixture: {original}")
            moves[original] = fixture.relative_to(root).as_posix()
    return moves


def relocate(raw, source, destination, test_moves=None):
    """Reproduce the historical migration, permitting link-target changes only."""
    result, ledger, cursor = bytearray(), [], 0
    for start, end, target in sorted(markdown_targets(raw)):
        require(start >= cursor, "Overlapping Markdown destinations")
        angled = target.startswith(b"<") and target.endswith(b">")
        uri = urlsplit((target[1:-1] if angled else target).decode("utf-8"))
        replacement = target
        if not uri.scheme and not uri.netloc and uri.path and not uri.path.startswith("/"):
            path = posixpath.normpath(posixpath.join(posixpath.dirname(source), unquote(uri.path)))
            if path != ".." and not path.startswith("../"):
                if test_moves:
                    path = test_moves.get(path, path)
                path = posixpath.relpath(MAPPING.get(path, path), posixpath.dirname(destination))
                replacement = urlunsplit(("", "", quote(path, safe="/.-_~"), uri.query, uri.fragment)).encode()
                if angled:
                    replacement = b"<" + replacement + b">"
        result.extend(raw[cursor:start])
        if replacement != target:
            ledger.append({"at": len(result), "old": target.decode(), "new": replacement.decode()})
        result.extend(replacement)
        cursor = end
    result.extend(raw[cursor:])
    return bytes(result), ledger


def verify_record(row, archived, test_moves=None):
    require(len(archived) == row["archive_bytes"], "Archive byte count differs")
    require(hashlib.sha256(archived).hexdigest() == row["archive_sha256"], "Archive hash differs")
    ledger = row["link_rewrites"]
    require(isinstance(ledger, list) and len(ledger) <= 5000, "Invalid archive ledger")
    end = 0
    for item in ledger:
        require(set(item) == {"at", "old", "new"}, "Invalid ledger fields")
        require(type(item["at"]) is int and isinstance(item["old"], str)
                and isinstance(item["new"], str), "Invalid ledger types")
        start, new = item["at"], item["new"].encode()
        require(start >= end and new and archived[start:start + len(new)] == new,
                "Invalid or overlapping archive offset")
        end = start + len(new)
    restored = archived
    for item in reversed(ledger):
        start, new = item["at"], item["new"].encode()
        restored = restored[:start] + item["old"].encode() + restored[start + len(new):]
    require(len(restored) == row["source_bytes"], "Original byte count differs")
    require(hashlib.sha256(restored).hexdigest() == row["source_sha256"], "Original hash differs")
    if row["original_path"].endswith(".md"):
        expected, changes = relocate(restored, row["original_path"], row["archive_path"], test_moves)
    else:
        expected, changes = restored, []
    require(expected == archived and changes == ledger, "Changes extend beyond relocated link targets")
    return restored


def check_archive(root):
    manifest = json.loads(read_file(root, f"{ARCHIVE}/manifest.json"))
    require(manifest["format"] == 1 and manifest["source_commit"] == SOURCE_COMMIT
            and manifest["date"] == "2026-10-28", "Archive provenance differs")
    records = manifest["documents"]
    require(isinstance(records, list) and len(records) == len(SOURCES), "Archive document count differs")
    seen, count = set(), 0
    test_moves = daily_test_moves(root)
    for row in records:
        source = row["original_path"]
        require(source in SOURCES and source not in seen, "Unexpected or duplicate archive source")
        seen.add(source)
        require(row["archive_path"] == MAPPING[source]
                and row["source_sha256"] == SOURCES[source][1], "Frozen archive source differs")
        verify_record(row, read_file(root, row["archive_path"]), test_moves)
        count += len(row["link_rewrites"])
    return len(records), count


def headings(raw):
    """GFM-style Unicode heading IDs, duplicate suffixes and explicit HTML IDs."""
    result, used, fence = set(), set(), None
    for line in raw.decode("utf-8").splitlines():
        marker = re.match(r"^\s*(`{3,}|~{3,})", line)
        if marker:
            if fence is None:
                fence = marker[1]
            elif marker[1][0] == fence[0] and len(marker[1]) >= len(fence):
                fence = None
            continue
        if fence:
            continue
        result.update(re.findall(r'<[^>]+\b(?:id|name)=["\']([^"\']+)["\']', line))
        match = re.match(r"^ {0,3}#{1,6}\s+(.+?)\s*#*\s*$", line)
        if not match:
            continue
        text = re.sub(r"<[^>]*>", "", match[1]).strip().lower()
        text = re.sub(r"!?\[([^\]]+)\]\([^)]*\)", r"\1", text)
        slug = "".join(char for char in text if char in "-_ " or unicodedata.category(char)[0] in "LN")
        slug = slug.replace(" ", "-")
        candidate, number = slug, 0
        while candidate in used:
            number += 1
            candidate = f"{slug}-{number}"
        used.add(candidate)
        result.add(candidate)
    return result


def check_links(root, relative, raw=None):
    raw = read_file(root, relative) if raw is None else raw
    count, cache = 0, {}
    for start, _, target in markdown_targets(raw):
        text = target.decode().strip("<>")
        uri = urlsplit(text)
        if uri.scheme or uri.netloc:
            continue
        line = raw[:start].count(b"\n") + 1
        label = f"{relative}:{line} -> {text}"
        path = (root / relative).parent / unquote(uri.path) if uri.path else root / relative
        require(not uri.path.startswith("/") and path.resolve().is_relative_to(root.resolve()),
                f"Non-relative link: {label}")
        require(path.exists(), f"Missing link: {label}")
        if path.is_dir():
            index = path / "README.md"
            # Source-directory links are valid GitHub navigation without an
            # index. A fragment, however, must resolve to an actual document.
            require(not uri.fragment or index.is_file(), f"Directory fragment has no README: {label}")
            if index.is_file():
                path = index
        if uri.fragment and path.suffix.lower() == ".md":
            if path not in cache:
                cache[path] = headings(read_file(root, path.relative_to(root)))
            require(unquote(uri.fragment) in cache[path], f"Missing heading: {label}")
        count += 1
    return count


def check_release_index(root):
    notes = {path.relative_to(root).as_posix() for path in (root / "docs/releases").glob("*.md")
             if path.name != "README.md"}
    for _, tree in LANGUAGE_ROOTS:
        index = f"{tree}/releases/README.md"
        missing = notes.difference(local_paths(read_file(root, index), index))
        require(not missing, f"Release notes missing from index {index}: {sorted(missing)}")


def check_first_run_downloads(root):
    """Follow the release index's primary and rollback tags, independent of Cargo."""
    releases = "https://github.com/Team-silvortex/Suzaku-map/releases"
    tag_prefix = f"{releases}/tag/v"

    def links(raw):
        return [target.decode().strip("<>") for _, _, target in markdown_targets(raw)]

    def versions(urls):
        return [url.removeprefix(tag_prefix) for url in urls if url.startswith(tag_prefix)][:2]

    published = versions(links(read_file(root, "docs/releases/README.md")))
    require(len(set(published)) == 2
            and all(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) for version in published),
            "Expected distinct primary and rollback releases")
    current = published[0]
    package = f"suzaku_{current}_amd64.deb"
    files = (package, f"{package}.sha256")
    receipt = read_file(root, f"docs/releases/{current}.md").decode()
    require(all(f"`{name}`" in receipt for name in files), f"Missing release asset names: {current}")
    expected = {f"{releases}/download/v{current}/{name}" for name in files}
    for path in ("docs/zh-CN/releases/README.md", "README.md", "README.zh-CN.md",
                 "docs/users/getting-started.md", "docs/zh-CN/users/getting-started.md"):
        raw = read_file(root, path)
        urls = links(raw)
        require(versions(urls) == published, f"Primary or rollback release differs: {path}")
        if path == "docs/zh-CN/releases/README.md":
            continue
        downloads = {url for url in urls if "/releases/download/" in url}
        require(downloads == expected, f"Expected the published .deb and checksum: {path}")
        if path.endswith("getting-started.md"):
            lines = [line.strip() for line in raw.decode().splitlines()]
            installs = [(prev, line) for prev, line in zip(lines, lines[1:]) if line.startswith("sudo apt ")]
            require(installs == [(f"sha256sum -c {package}.sha256 &&", f"sudo apt install ./{package}")],
                    f"Check the checksum before installing the published .deb: {path}")


def check_moved_backlinks(root):
    """Check incoming anchors from older guides, not only the short new entries.

    The six earlier relocation targets and current English sources retain
    incoming fragments from older guides. Frozen snapshots keep their defects.
    """
    moved, count = set(MAPPING) | set(MAPPING.values()) | set(CURRENT_DOCUMENTS), 0
    pages = set(root.glob("*.md")) | set((root / "docs").rglob("*.md"))
    pages.update((root / "android").glob("*.md"))
    pages.update((root / "tests").glob("*.md"))
    pages.update(root / path for path in ("data/lexicons/README.md", "data/offline-packs/README.md",
                                         "sdk/offline-packs/README.md", "src/00-Map.md"))
    for page in sorted(pages):
        relative = page.relative_to(root).as_posix()
        if relative.startswith(f"{ARCHIVE}/"):
            continue
        for _, _, target in markdown_targets(read_file(root, relative)):
            uri = urlsplit(target.decode().strip("<>"))
            path = posixpath.normpath(posixpath.join(posixpath.dirname(relative), unquote(uri.path)))
            if not uri.scheme and not uri.netloc and path in moved:
                count += check_links(root, relative, b"[moved target](" + target + b")")
    return count


def unique_fields(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"Duplicate manifest field: {key}")
        result[key] = value
    return result


def document_path(root, value):
    require(isinstance(value, str) and value and "\\" not in value and "\x00" not in value,
            "Invalid document path")
    uri = urlsplit(value)
    require(not value.startswith("/") and posixpath.normpath(value) == value
            and all(part not in (".", "..") for part in value.split("/"))
            and not (uri.scheme or uri.netloc or uri.query or uri.fragment)
            and unquote(value) == value and value.endswith(".md"), f"Unsafe document path: {value}")
    cursor = root
    for part in value.split("/"):
        cursor = cursor / part
        require(not cursor.is_symlink(), f"Symlink in document path: {value}")
    return read_file(root, value)


def local_paths(raw, source):
    """Resolve local Markdown targets relative to their own page."""
    for _, _, target in markdown_targets(raw):
        uri = urlsplit(target.decode().strip("<>"))
        if not uri.scheme and not uri.netloc and uri.path:
            yield posixpath.normpath(posixpath.join(posixpath.dirname(source), unquote(uri.path)))


def links_to(raw, source, destination):
    return destination in local_paths(raw, source)


def check_reader_routes(root):
    """Both entry points must reach all three guides in the reader's language."""
    for home, tree in LANGUAGE_ROOTS:
        index = f"{tree}/README.md"
        guides = [f"{tree}/{guide}" for guide in READER_GUIDES]
        for entry in (home, index):
            targets = set(local_paths(read_file(root, entry), entry))
            for guide in guides:
                require(guide in targets, f"Missing reader route: {entry} -> {guide}")
        for guide in guides:
            require(links_to(read_file(root, guide), guide, index),
                    f"Missing documentation index backlink: {guide} -> {index}")


def check_language_manifest(root):
    manifest = json.loads(read_file(root, "docs/documentation.json"), object_pairs_hook=unique_fields)
    require(isinstance(manifest, dict) and set(manifest) == {
        "format", "default_language", "historical_language_policy", "translations", "pages", "legacy_fragments",
    }, "Invalid language manifest fields")
    require(type(manifest["format"]) is int and manifest["format"] == 1, "Invalid language manifest format")
    require(manifest["default_language"] == "en", "Current documentation must default to English")
    require(manifest["historical_language_policy"] == "preserve-original", "Historical language policy differs")
    require(manifest["translations"] == {"zh-CN": {"label": "简体中文", "status": "reference"}},
            "Invalid translation language/status declaration")
    pages = manifest["pages"]
    require(isinstance(pages, list) and 1 <= len(pages) <= 128, "Invalid current-page count")
    originals, references, pairs = {}, {}, []
    for row in pages:
        require(isinstance(row, dict) and set(row) in ({"source", "translations"},
                {"source", "translations", "navigation"}), "Invalid current-page fields")
        source = row["source"]
        raw = document_path(root, source)
        require(source not in originals and not source.startswith("docs/zh-CN/")
                and source != "README.zh-CN.md", f"Duplicate or localized English source: {source}")
        title = raw.decode("utf-8").splitlines()[0] if raw else ""
        require(re.fullmatch(r"# [\x20-\x7e]+", title) is not None and re.search(r"[A-Za-z]", title),
                f"English source requires an English H1: {source}")
        originals[source] = raw
        translations = row["translations"]
        require(isinstance(translations, dict) and set(translations) <= set(manifest["translations"]),
                f"Undeclared translation language: {source}")
        catalog = row.get("navigation")
        require("navigation" not in row or (catalog == "catalog" and source in PORTABLE_CATALOGS),
                f"Invalid catalog-navigation exception: {source}")
        require(source not in PORTABLE_CATALOGS or catalog == "catalog",
                f"Portable guide must use catalog navigation: {source}")
        for language, reference in translations.items():
            translated = document_path(root, reference)
            require(reference == f"README.{language}.md" or reference.startswith(f"docs/{language}/"),
                    f"Translation outside language tree: {reference}")
            require(reference not in references, f"Duplicate translation: {reference}")
            references[reference] = translated
            pairs.append((source, reference, catalog))
    require(CURRENT_DOCUMENTS <= set(originals),
            f"Required English sources missing: {sorted(CURRENT_DOCUMENTS - set(originals))}")
    require(not set(originals) & set(references), "English source reused as translation")
    declared = manifest["legacy_fragments"]
    require(isinstance(declared, dict), "Invalid legacy fragment map")
    for source, anchors in declared.items():
        require(source in originals and isinstance(anchors, list) and len(anchors) <= 128
                and all(isinstance(anchor, str) and anchor for anchor in anchors), "Invalid legacy fragments")
        require(len(set(anchors)) == len(anchors) and set(anchors) <= headings(originals[source]),
                f"Missing or duplicate legacy fragment: {source}")
    for source, anchors in LEGACY_FRAGMENTS.items():
        require(source in declared and set(anchors) <= set(declared[source]),
                f"Required legacy fragments omitted: {source}")
    catalog_path = "docs/languages.md"
    missing = set(originals) - {catalog_path} - {source for source, _, _ in pairs}
    require(not missing, f"Missing Chinese references: {sorted(missing)}")
    catalog_targets = set(local_paths(originals[catalog_path], catalog_path))
    for source, reference, catalog in pairs:
        require(source in catalog_targets and reference in catalog_targets,
                f"Language pair missing from catalog: {source}")
        if catalog != "catalog":
            require(links_to(originals[source], source, reference), f"Missing reference navigation: {source}")
        require(links_to(references[reference], reference, source), f"Missing English-source backlink: {reference}")
    actual = {path.relative_to(root).as_posix() for path in (root / "docs/zh-CN").rglob("*.md")}
    if (root / "README.zh-CN.md").exists():
        actual.add("README.zh-CN.md")
    require(actual == set(references), f"Unregistered or missing language pages: {sorted(actual ^ set(references))}")
    links = sum(check_links(root, path, raw) for path, raw in {**originals, **references}.items())
    return len(originals), len(pairs), links


def check(root):
    links = 0
    for relative, limit in ENTRY_LIMITS.items():
        raw = read_file(root, relative)
        require(len(raw.splitlines()) <= limit, f"Entry exceeds {limit} lines: {relative}")
        require(not re.search(rb"<!--\s*[^>\n]*:start\s*-->", raw), f"Batch log in current entry: {relative}")
        links += check_links(root, relative, raw)
    check_release_index(root)
    check_first_run_downloads(root)
    check_reader_routes(root)
    sources, pairs, language_links = check_language_manifest(root)
    backlinks = check_moved_backlinks(root)
    documents, rewrites = check_archive(root)
    return (f"PASS: {len(ENTRY_LIMITS)} entries, {links} local links, {backlinks} moved-page backlinks; "
            f"{sources} English originals, {pairs} Chinese reference pairs, {language_links} language-page links; "
            f"{documents} exact historical sources, {rewrites} reversible link relocations")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args(argv)
    try:
        print(check(args.root.resolve()))
    except (ValueError, OSError, KeyError, TypeError) as error:
        parser.exit(1, f"Documentation check failed: {error}\n")


if __name__ == "__main__":
    main()
