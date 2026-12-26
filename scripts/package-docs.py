#!/usr/bin/env python3
"""Stage and verify the static documentation layout of future Linux packages.

The docs tree copies regular .md/.mmd/.json files and the named demo and theme images.
Both READMEs use the four guardian SVGs outside that tree.
Two Chinese pack/SDK reference pages additionally relocate known payload links
to share/suzaku, preserving every other link and the repository source bytes.
Symlinks, special files and other extensions are errors, not silently omitted
inputs. Code and user-data directories are never traversed.
"""
import argparse
from dataclasses import dataclass
import os
from pathlib import Path, PurePosixPath
import posixpath
import re
import stat
from urllib.parse import quote, unquote, urlsplit, urlunsplit


ROOT_DOCUMENTS = ("README.md", "README.zh-CN.md", "SECURITY.md", "CONTRIBUTING.md", "DEVELOPMENT.md")
# Keep the published relative links intact. Never walk the Android checkout,
# test fixtures, workflow directory or dependency sources for documentation.
LINKED_GUIDES = (
    "android/README.md", "android/typing.md", "android/smart-mode.md",
    "android/assistant.md", "android/development.md", "tests/README.md",
    "src/00-Map.md", "src/01-Signal.md", "src/02-Control.md", "src/03-Resilience.md",
    "src/04-Coordination.md", "src/05-Expression.md", "src/06-IME-XR-Tablet.md",
    ".github/instructions/native-settings.instructions.md", "vendor/fontdue/NOTICE-SUZAKU.md",
)
FLAT_GUIDES = (
    "linux-packaging-data.md", "model-providers.md", "ibus-candidates.md",
    "translation.md", "interface-languages.md",
)
STATIC_SUFFIXES = frozenset((".md", ".mmd", ".json"))
# Only these captures of the synthetic GTK exercise belong in the offline guide.
GUARDIANS = ("suzaku", "baihu", "qinglong", "xuanwu")
README_MEDIA = frozenset((
    "docs/users/first-draft.png", "docs/users/first-draft.webp",
    *(f"docs/users/themes/{name}.png" for name in GUARDIANS),
))
README_ICONS = tuple(f"src/assets/icons/{name}.svg" for name in ("suzaku-bird", *GUARDIANS[1:]))
# These portable guides link only to sibling authored payloads. Their original
# runtime copies stay unchanged; doc-root mirrors point to the existing payloads.
COMPANION_GUIDES = (
    ("data/offline-packs/README.md", "../../../../suzaku/offline-packs"),
    ("sdk/offline-packs/README.md", "../../../../suzaku/offline-pack-sdk"),
)
# Only these documentation copies need source-payload links redirected. Their
# language/source navigation remains relative to the unchanged documentation tree.
REFERENCE_PAYLOAD_GUIDES = {
    "docs/zh-CN/data/offline-packs/README.md": ("data/offline-packs", "offline-packs"),
    "docs/zh-CN/sdk/offline-packs/README.md": ("sdk/offline-packs", "offline-pack-sdk"),
}
MAX_FILES = 4096
MAX_FILE_BYTES = 16 * 1024 * 1024
MAX_TOTAL_BYTES = 128 * 1024 * 1024


@dataclass(frozen=True)
class Document:
    source: Path
    relative: PurePosixPath


def regular_file(path):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode):
        raise ValueError(f"Documentation must be a regular file: {path}")
    if info.st_size > MAX_FILE_BYTES:
        raise ValueError(f"Documentation exceeds file-size limit: {path}")
    return info.st_size


def directory(path):
    if not stat.S_ISDIR(path.lstat().st_mode):
        raise ValueError(f"Documentation directory must not be a symlink or special file: {path}")


def source_documents(repo):
    """Validate the entire selection before writing any destination files."""
    repo = Path(repo)
    directory(repo)
    docs = repo / "docs"
    directory(docs)
    selected = []

    def visit(current):
        for entry in sorted(current.iterdir()):
            mode = entry.lstat().st_mode
            if stat.S_ISDIR(mode):
                visit(entry)
            elif stat.S_ISREG(mode) and (entry.suffix in STATIC_SUFFIXES or
                                        entry.relative_to(repo).as_posix() in README_MEDIA):
                selected.append(Document(entry, PurePosixPath(entry.relative_to(repo).as_posix())))
            else:
                raise ValueError(f"Unexpected documentation input: {entry}")

    visit(docs)
    for relative in ROOT_DOCUMENTS:
        selected.append(Document(repo / relative, PurePosixPath(relative)))
    # Mirror exact paths needed outside docs/ without walking the source tree.
    # The lexicon data remains compiled into the binaries.
    companions = [relative for relative, _ in COMPANION_GUIDES]
    for relative in (*README_ICONS, *LINKED_GUIDES, "data/lexicons/README.md", *companions):
        path = repo / relative
        for parent in reversed(path.parent.relative_to(repo).parents):
            directory(repo / parent)
        directory(path.parent)
        selected.append(Document(path, PurePosixPath(relative)))
    if len(selected) > MAX_FILES:
        raise ValueError("Documentation exceeds file-count limit")
    if sum(regular_file(item.source) for item in selected) > MAX_TOTAL_BYTES:
        raise ValueError("Documentation exceeds total-size limit")
    sources = {str(item.relative) for item in selected}
    for guide in FLAT_GUIDES:
        if f"docs/{guide}" not in sources:
            raise ValueError(f"Missing portable documentation guide: {guide}")
    return selected


def relocate_target(target, prefix, source_base="docs"):
    """Move a guide target from docs/ to a flat copy without changing URLs."""
    uri = urlsplit(target)
    if uri.scheme or uri.netloc or not uri.path or uri.path.startswith("/"):
        return target
    # Work on URI path text so percent escapes, query text and anchors survive.
    path = posixpath.normpath(posixpath.join(source_base, uri.path))
    relocated = posixpath.normpath(posixpath.join(prefix, path))
    return urlunsplit(("", "", relocated, uri.query, uri.fragment))


def relocate_markdown(text, prefix, source_base="docs"):
    """Relocate a complete guide, leaving fenced examples alone."""
    return rewrite_markdown_links(text, lambda target: relocate_target(target, prefix, source_base))


def rewrite_markdown_links(text, transform):
    """Transform inline/reference link targets, leaving fenced examples alone.

    This matches the repository's portable Markdown links, including angle
    destinations and optional titles; it is not a general Markdown renderer.
    """
    inline = re.compile(r"(\]\(\s*)(<[^>\n]+>|[^\s)]+)(?=[\s)])")
    reference = re.compile(r"^(\s{0,3}\[[^\]\n]+\]:\s*)(<[^>\n]+>|[^\s]+)")

    def replace(match):
        target = match[2]
        if target.startswith("<"):
            target = f"<{transform(target[1:-1])}>"
        else:
            target = transform(target)
        return match[1] + target

    result = []
    fence = None
    for line in text.splitlines(keepends=True):
        marker = re.match(r"^\s*(`{3,}|~{3,})", line)
        if marker:
            value = marker[1]
            if fence is None:
                fence = value
            elif value[0] == fence[0] and len(value) >= len(fence):
                fence = None
        elif fence is None:
            line = reference.sub(replace, inline.sub(replace, line))
        result.append(line)
    return "".join(result)


def relocate_reference_payloads(repo, relative, text):
    """Redirect existing shipped payloads only; never relocate navigation links."""
    source_directory, runtime_directory = REFERENCE_PAYLOAD_GUIDES[relative]
    source = Path(repo) / source_directory
    candidates = (source.glob("*.json") if runtime_directory == "offline-packs"
                  else (source / name for name in ("suzaku_pack.py", "example.py")))
    payloads = {
        path.relative_to(repo).as_posix(): PurePosixPath("share/suzaku") / runtime_directory / path.name
        for path in candidates if not path.is_symlink() and path.is_file()
    }
    packaged_parent = PurePosixPath("share/doc/suzaku") / PurePosixPath(relative).parent

    def transform(target):
        uri = urlsplit(target)
        if uri.scheme or uri.netloc or not uri.path or uri.path.startswith("/"):
            return target
        resolved = posixpath.normpath(posixpath.join(posixpath.dirname(relative), unquote(uri.path)))
        payload = payloads.get(resolved)
        if payload is None:
            return target
        relocated = quote(posixpath.relpath(str(payload), str(packaged_parent)), safe="/.-_~")
        return urlunsplit(("", "", relocated, uri.query, uri.fragment))

    return rewrite_markdown_links(text, transform)


def package_documents(repo, layout):
    documents = source_documents(repo)
    expected = {}
    base = PurePosixPath("share/doc/suzaku")
    for item in documents:
        data = item.source.read_bytes()
        if str(item.relative) in REFERENCE_PAYLOAD_GUIDES:
            data = relocate_reference_payloads(repo, str(item.relative), data.decode("utf-8")).encode("utf-8")
        expected[str(base / item.relative)] = data
    for relative, prefix in COMPANION_GUIDES:
        text = (Path(repo) / relative).read_text(encoding="utf-8")
        expected[str(base / relative)] = relocate_markdown(text, prefix, "").encode("utf-8")
    for guide in FLAT_GUIDES:
        text = (Path(repo) / "docs" / guide).read_text(encoding="utf-8")
        expected[str(base / guide)] = relocate_markdown(text, "").encode("utf-8")
        if layout == "tar":
            root_name = "README.md" if guide == "linux-packaging-data.md" else guide
            expected[root_name] = relocate_markdown(text, str(base)).encode("utf-8")
    return expected


def safe_destination(tree, relative, *, must_be_new):
    tree = Path(tree)
    directory(tree)
    current = tree
    parts = PurePosixPath(relative).parts
    for part in parts[:-1]:
        current = current / part
        if os.path.lexists(current):
            directory(current)
    target = tree.joinpath(*parts)
    if os.path.lexists(target):
        if must_be_new:
            raise ValueError(f"Refusing to overwrite packaged documentation: {target}")
        regular_file(target)
    elif not must_be_new:
        raise ValueError(f"Missing packaged documentation: {target}")
    return target


def stage(repo, tree):
    expected = package_documents(repo, "tar")
    destinations = [(safe_destination(tree, name, must_be_new=True), data)
                    for name, data in expected.items()]
    for destination, data in destinations:
        destination.parent.mkdir(parents=True, exist_ok=True)
        # Exclusive creation prevents silently replacing a concurrently added file.
        with destination.open("xb") as stream:
            stream.write(data)
        destination.chmod(0o644)
    return len(destinations)


def verify(repo, tree, layout):
    expected = package_documents(repo, layout)
    for name, data in expected.items():
        destination = safe_destination(tree, name, must_be_new=False)
        if destination.read_bytes() != data:
            raise ValueError(f"Packaged documentation differs from source/layout: {destination}")
    # The recursive docs tree is exact; dependencies/licenses and root metadata
    # have separate existing package checks, so do not broaden this traversal.
    docs = Path(tree) / "share/doc/suzaku/docs"
    actual = set()
    for current, directories, files in os.walk(docs, followlinks=False):
        for name in directories:
            directory(Path(current) / name)
        for name in files:
            path = Path(current) / name
            regular_file(path)
            actual.add(path.relative_to(tree).as_posix())
    intended = {name for name in expected if name.startswith("share/doc/suzaku/docs/")}
    if actual != intended:
        raise ValueError("Packaged docs tree contains missing or unexpected files")
    return len(expected)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=("stage", "check"))
    parser.add_argument("--repo", required=True, type=Path)
    parser.add_argument("--tree", required=True, type=Path)
    parser.add_argument("--layout", choices=("tar", "deb"), default="tar")
    args = parser.parse_args()
    if args.operation == "stage":
        if args.layout != "tar":
            parser.error("stage creates the tar tree; the Debian package reuses its share/ directory")
        count = stage(args.repo, args.tree)
    else:
        count = verify(args.repo, args.tree, args.layout)
    print(f"PASS: {count} static documentation files {args.operation} ({args.layout} layout).")


if __name__ == "__main__":
    main()
