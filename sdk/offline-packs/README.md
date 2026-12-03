# Author offline lexicon packs with the SDK

The SDK needs Python **3.10+** and its standard library, with no pip packages, model or
network access. Python is not bundled and is needed only for authoring; consuming the
generated JSON does not require it. The selected Suzaku tool performs authoritative
format, language and budget validation. The SDK does not implement another input converter.

- [suzaku_pack.py](suzaku_pack.py) provides `PackBuilder` and validates/reserializes existing JSON.
- [example.py](example.py) builds an original Chinese gardening example, not a professional gardening dictionary.

Distribute data only. Do not include scripts, dynamic libraries, personal input records
or third-party material you cannot redistribute.

## Choose the tool and SDK paths

Choose the command for your environment: source root, extracted binary tar root or an
installed `.deb`. The destination must not exist and its parent must already exist.
Write in a directory you own, rather than a read-only system directory.

```sh
# Source checkout: obtain the tool using the project build instructions first.
python3 sdk/offline-packs/example.py ./garden.json ./target/debug/suzaku_tool

# Binary tar package: run from the extracted package root.
python3 share/suzaku/offline-pack-sdk/example.py ./garden.json ./bin/suzaku_tool

# Installed .deb: run in a writable working directory without sudo.
python3 /usr/share/suzaku/offline-pack-sdk/example.py ./garden.json /usr/bin/suzaku-tool
```

These are alternatives; do not run all three against the same output. The API and CLI
default to `suzaku_tool`, while the `.deb` installs `suzaku-tool`. Pass an exact path to
avoid selecting an old tool from `PATH`.

To validate authored UTF-8 JSON and serialize it into a new distribution file:

```sh
python3 /usr/share/suzaku/offline-pack-sdk/suzaku_pack.py ./authored.json ./distribution.json --tool /usr/bin/suzaku-tool
/usr/bin/suzaku-tool pack inspect ./distribution.json
```

`pack inspect` reads the manifest, declared-record statistics and validation result;
older tools can use `pack validate`. Counts are not deduplicated additions and
`indexing_units` only measures the resource budget. Validation does not establish trust,
licensing, signatures or compatibility with the enabled pack combination.

## Use the Python API

Import `PackBuilder` from the sibling module, or copy that module into your own script
directory. Calls append arrays in order. Order affects candidate priority; do not sort
historical entries.

| Method | Purpose |
| --- | --- |
| `PackBuilder(...)` | Set ID, language, name, description, topics, authors and license; version defaults to `1.0.0` |
| `words(layer, words, next_words=..., sentences=...)` | Add English forms, next-word choices and full sentences |
| `reading(reading, text, kind="word", require_separators=False)` | Add Chinese syllable-delimited Pinyin or Japanese Hiragana and target text |
| `continuation(context, *sentences)` | Add Chinese/Japanese full sentences, each beginning with the context |
| `phrase_ending(context, *endings)` | Add English suffixes rather than full sentences |
| `build(destination, tool=...)` | Validate and write a new file; does not install or enable it |

Pass a list, tuple or generator for `topics`, `authors`, `words` and `sentences`, even for
one item; a bare string is rejected. `next_words` takes a collection of
`(context, [choices])` pairs, for example `[("good", ["morning", "evening"])]`, with a
collection for each choices value. In contrast, `continuation(context, "sentence one",
"sentence two")` and `phrase_ending(context, "ending one", "ending two")` take individual
text arguments; expand an existing list with `*values`.

A pack targets exactly one of `en`, `zh-Hans` or `ja`. New language tags do not supply new
converters. Organize related topics together and distribute language variants separately.
Chinese uses lowercase syllable-delimited Pinyin such as `yu'miao'pan`, with an ASCII
apostrophe and `v` for ü. Japanese readings are Hiragana, such as `しおり`, not Romaji.
`require_separators` is Chinese-only. English forms are explicit and sentences are complete;
Chinese/Japanese continuations contain the full sentence rather than just its ending.
Methods incompatible with the chosen language fail validation during `build`.

## Publish a file and install it separately

The SDK creates a private temporary file beside the destination and invokes the selected
tool's `pack validate` with a 30-second timeout. Successful validation publishes atomically
without overwriting. Existing output, a missing/failed validator or a timeout leaves the
destination unchanged and does not publish a partial file. Prepare the parent directory
first. This is not a cross-file transaction; it does not sign, distribute online or register
a personal pack.

To try the result, explicitly run `pack install FILE`. New packs are enabled by default;
the same ID requires `--replace`. Installation/enabling checks enabled-pack conflicts.
`pack list`/`pack preview` describe the next process startup; exit and restart both the
host and panel normally to load changes.

One pack allows **256 KiB, 8 layers and 1–2,048 indexing units**. Enabled extensions allow
4,096 units per language. The registry allows 16 installed packs including disabled ones
and uses at most 4 MiB. The runtime aggregate allows at most 192 layers per language
(64 source layers plus 16 packs of at most 8 layers). A larger optional catalog
does not increase installation capacity. Authoring or isolated validation does not reserve
an installation slot. Use the current tool's validation result; file size does not establish
candidate coverage or quality.
