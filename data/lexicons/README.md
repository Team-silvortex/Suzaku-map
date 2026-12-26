# Suzaku embedded lexicons

English source · [简体中文参考](../../docs/zh-CN/data/lexicons/README.md)

These ordered resources provide local English completion, Chinese Pinyin and Japanese
Romaji candidates when a model is unavailable. Language implementations handle conversion,
ranking and matching; the data is independent of LLaMA or any other model service.

## Current resources

The source tree contains these built-in resources, excluding optional packs and personal
candidate preferences:

| Language | File | Forms or readings | Contexts | Full candidate sentences |
| --- | --- | ---: | ---: | ---: |
| English | [en.json](en.json) | 6,216 normalized indexed forms | 968 | 1,900 |
| Simplified Chinese | [zh-Hans.json](zh-Hans.json) | 3,442 reading records | 959 | 1,916 |
| Chinese whole phrases | [zh-Hans-phrases.json](zh-Hans-phrases.json) | 24 complete readings | 0 | 0 |
| Japanese | [ja.json](ja.json) | 638 reading records | 447 | 893 |

The English count deduplicates forms projected from words, next-word choices and sentences;
it is not the sum of `words` array lengths. Chinese/Japanese counts are reading records,
not distinct characters; different texts with the same reading retain their order.
These finite original presets do not constitute a full dictionary, automatic correction
or coverage of arbitrary sentences.

The [Chinese decoder](../../src/languages/chinese/whole.rs) derives 1,873
initial spellings from 1,948 aligned readings across both Chinese resources.
The 68 ambiguous spellings keep multiple choices. Write full syllables in
the data so full Pinyin and initials share the same text and order. The
whole-phrase layer matches complete readings only. It supplies no partial
prefixes or segments for composing other words.

## Resource format and order

Resources are UTF-8 JSON with required `format_version: 1` and `language` fields.
Omitted top-level arrays default to empty. An independent English resource looks like this:

```json
{
  "format_version": 1,
  "language": "en",
  "word_layers": [{
    "id": "example",
    "words": ["hello", "world"],
    "next_words": [["hello", ["world"]]],
    "sentences": ["hello world."]
  }]
}
```

- English `word_layers` stores explicit forms, next-word contexts and full sentences; `phrase_endings` stores suffixes separately.
- Chinese/Japanese `readings` requires `reading`, `text` and `kind` (`word` or `sentence`), with optional `require_separators`.
- Chinese uses ASCII apostrophes between Pinyin syllables, such as `xi'an`; Japanese stores Hiragana, such as `にほんご`, rather than Romaji.
- `continuations` contains `[context, [full sentences...]]`; each sentence starts with the context instead of containing only a suffix.
- Layer, reading, context and value order affects priority. Do not alphabetize, remove historical weight anchors or rerecord fingerprints.

English already uses the 64-layer resource limit. Extend a suitable existing layer rather
than adding a 65th. Preserve old forms' first index positions and Chinese/Japanese
homophone order, kinds and separator flags. [lexicon.rs](../../src/lexicon.rs) validates
the format; [lexicon maintenance](../../docs/development/lexicons.md) defines the full workflow.

## Load and extend the data

`include_str!` embeds the JSON at compile time. First use validates and caches it, so data
changes require recompilation. Input processing neither reads these files nor connects to
the network. Extending an existing language does not change the model protocol; adding a
language tag alone does not implement or register a converter.

The [optional pack catalog](../offline-packs/README.md) contains 25 collections. See the
[development rules](../../docs/development/lexicons.md) for format, installation budgets
and conflicts, and the [small SDK](../../sdk/offline-packs/README.md) for authoring tools.
After pack changes, exit normally and restart host and panel. Pack management does not
replace an active draft or automatically install the whole catalog.

Source and test links in this guide require a source checkout. Packaged documentation
includes this guide, while the built-in JSON remains embedded in the binaries.

## Verify changes

[Resource contract tests](../../tests/lexicon_resources.rs) protect formats and historical
order. [Lexicon maintenance](../../docs/development/lexicons.md) lists quality tests and
private native checks. Verify actual candidate visibility, adoption, undo, continuation and
exact commit; updating a total-count assertion alone is insufficient.

The [pre-reorganization record](../../docs/history/2026-10/pre-reorganization/lexicons.md)
preserves original batch notes and older counts. Version changes belong in
[release records](../../docs/releases/README.md).
