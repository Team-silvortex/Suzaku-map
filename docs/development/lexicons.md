# Maintain lexicons and offline packs

English source · [简体中文参考](../zh-CN/development/lexicons.md) · [Developer handbook](README.md)

Linux keeps local candidates available during prediction. On Android, switching
from [AI to Local](../../android/smart-mode.md#try-a-sentence) preserves the spelling.
See [built-in counts](../../data/lexicons/README.md) and [optional topics](../../data/offline-packs/README.md).

## Locate the implementation

- [lexicon.rs](../../src/lexicon.rs) defines resource formats, validation, embedded data and active snapshots.
- [en.json](../../data/lexicons/en.json), [zh-Hans.json](../../data/lexicons/zh-Hans.json) and [ja.json](../../data/lexicons/ja.json) contain built-in data.
- [english.rs](../../src/languages/english.rs), [chinese.rs](../../src/languages/chinese.rs) and [japanese.rs](../../src/languages/japanese.rs) implement indexing, matching and conversion.
- [The packs module](../../src/lexicon/packs.rs) implements pack formats, registries, merging and startup snapshots.
- [The pack SDK](../../sdk/offline-packs/README.md) uses the Python standard library to author data.

Source and test links require a source checkout.

## Language packs and AI Tune (product direction)

**Proposed only.** Today the keyboard uses built-in data and optional v1 packs.
It does not learn from AI replies or publish vocabulary. One official offline
download per language could bundle several independently bounded topic layers.

With explicit consent, AI Tune could learn from accepted choices offline.
For `shijian` a personal pack might favor 实践 in a discussion of theory and
时间 when scheduling meetings, without storing prompts or retraining a model.

| User goal | Everyday control | Optional detail |
| --- | --- | --- |
| Start typing | Choose a language | Inspect topics, terminology and versions |
| Improve local suggestions | Explicitly enable AI Tune for a language | Choose which accepted expressions can contribute and adjust their weights |
| Save a change | Create a personal pack or update a named local pack | Review additions, replacements and conflicts, compare revisions or restore the previous one |
| Share a pack | Prepare a separate edition for publication | Review every included entry, attribution, license and visibility before uploading |

Learning starts off. Sign-in, AI completion and downloads never authorize learning, overwrites or publication.
Exclude private fields, drafts and rejected suggestions. Separate local feedback from exportable data.
Pausing or clearing learning must preserve approved packs. Local input must work offline and after logout.

Manual controls and [Lese operations](leselang-integration.md) should share checks, previews and permissions.
Show the equivalent setting and target version. Recheck any change during review and keep the original recoverable.
“Make a Chinese work pack and keep my current one” should preview a new pack. Cancelling changes nothing.
A future marketplace needs separate publication approval beyond the [planned catalog](silvortex-service-integration.md).

## Author a v1 resource

Resources are UTF-8 JSON with required `format_version: 1` and `language` fields.
Omitted top-level arrays default to empty. Unknown fields or versions, incorrect types,
duplicate layer IDs or contexts, surrounding whitespace and control characters fail
validation instead of being silently discarded. This example is an independent English
resource; it must not become a 65th layer in the built-in English file:

```json
{
  "format_version": 1,
  "language": "en",
  "word_layers": [{
    "id": "example",
    "words": ["hello", "world"],
    "next_words": [["hello", ["world"]]],
    "sentences": ["hello world."]
  }],
  "phrase_endings": [["hello", ["world"]]]
}
```

`word_layers` supplies word forms, next-word choices and full sentences in array order.
The layer `id` identifies data only. English projects each layer's `words`, `next_words`
choices and sentence words into its index; a form's first position affects its base weight.
Each `phrase_endings` row is `[context, [suffixes...]]`, not a list of full sentences.

Chinese and Japanese use `readings` and `continuations`:

```json
{
  "format_version": 1,
  "language": "zh-Hans",
  "readings": [{
    "reading": "xi'an",
    "text": "西安",
    "kind": "word",
    "require_separators": true
  }],
  "continuations": [["西安", ["西安我们下次一起去。"]]]
}
```

`kind` is required and must be `word` or `sentence`; do not infer it from specific text.
Chinese uses lowercase Pinyin with ASCII apostrophes between syllables and `v` for ü.
Japanese resources use full Hiragana readings, not Romaji. `require_separators` defaults
to `false` and is interpreted by the converter; Japanese packs do not support it.
Every continuation value is a full sentence beginning with the literal context.

### Chinese whole readings and initials

Use the [whole-phrase layer](../../data/lexicons/zh-Hans-phrases.json) for exact spellings that outrank shorter pieces.
It adds no decoder segments. Base readings and enabled packs still control incremental completion.

Write `wu'yu'ze'gang` so the [index](../../src/languages/chinese/whole.rs) can derive `wyzg`.
Use 3–12 syllables with one Han character each. Mandatory separators exclude a reading.
Initials apply only to a complete lowercase input without a normal full or prefix match.

Keep the correct reading in the catalog. The [touch keyboard](../../android/development.md#input-boundaries)
checks adjacent swaps only after ordinary lookup runs out of choices. A new homophone
can intentionally remove a suggestion. Do not add a second entry for the typo.

Run `cargo test --lib languages::chinese::whole` and the vocabulary and pack suites below.
Check both readings, the literal spelling and the position of longer continuations.
Android shares the decoder but does not load the Linux user's installed packs.

## Preserve ordering and compatibility

Array order is part of the data contract. Do not alphabetize entries or automatically
deduplicate historical word forms: repeated forms can anchor weights. Homophones may
have different text, but the same reading/text pair cannot be repeated. A context cannot
be redeclared across layers. Extend it explicitly while protecting the existing value order.

English already has 64 built-in layers, the per-resource limit. Reuse a suitable existing
layer and check that sentence projection adds only intended forms and preserves every
old form's first position. The current normalized English index has 6,216 forms. Append
Chinese/Japanese readings at the end, preserving existing homophone order, kinds and
separator flags.

Routine additions preserve old content, order and scores. Do not rerecord fingerprints,
frozen vectors or strict reverse transformations to make a regression pass. Explain any
intentional correction to old entries separately and add a test that fails before the fix.
Matching windows, decoding beam widths and candidate-page limits are implementation
budgets; vocabulary growth does not justify increasing them.

## Respect data budgets

| Object | Limit |
| --- | --- |
| One built-in resource | 2 MiB, 64 layers, 4,096 characters per text |
| One offline pack | 256 KiB, 8 layers, 1–2,048 indexing units |
| Installed registry | 16 packs including disabled packs, 4 MiB |
| Enabled extensions per language | 4,096 indexing units |
| Runtime aggregate per language | At most 192 layers: 64 source layers plus 16 packs of at most 8 layers |

Indexing units measure conservative work, including sentence projections. They are not
unique word counts, net additions or visible candidates. A catalog of 25 packs exceeds
the installation quota and does not imply all packs have native application or personal
desktop acceptance. [Pack validation](../../src/lexicon/packs/format.rs) and
[catalog merging](../../src/lexicon/packs/catalog.rs) enforce the constraints.

## Add vocabulary

1. Define the scenario, language and intended word/sentence candidates. Check existing readings, contexts, alternatives and conflicts.
2. Use original content the project can distribute. Exclude personal input history, accounts, live information and restricted third-party corpora.
3. Append data or extend explicit contexts while preserving order. Distinguish declared records, deduplicated forms and indexing units.
4. Add fixed input/expected-candidate cases for short prefixes, partial words/readings, complete readings, long drafts, literal whitespace and punctuation.
5. Verify visible and reachable candidates, adoption, undo, Space continuation and exact commit; text appearing somewhere in an array is insufficient.
6. Prove old content/order with historical fingerprints or strict reverse transformations, then run relevant quality suites and the full regression gate.
7. Update current counts or catalog entries and relevant release notes. Keep batch-by-batch history in the historical records.

## Run vocabulary regressions

Run from the repository root:

```sh
cargo test --locked --all-features --test lexicon_resources -- --test-threads=1
cargo test --locked --all-features --test daily_english --test daily_chinese --test daily_japanese --test daily_compatibility -- --test-threads=1
cargo test --locked --all-features --test english_completion_quality --test chinese_completion_quality --test offline_vocabulary_quality -- --test-threads=1
cargo test --locked --all-features --test fallback_vocabulary --test long_draft_completion -- --test-threads=1
cargo test --locked --all-features --test offline_packs --test offline_pack_quality -- --test-threads=1
cargo test --locked --all-features --test work_clarification_dialogue --test day_coordination_followup -- --test-threads=1
python3 -B scripts/test-offline-pack-shipping.py
```

Daily cases share four test executables. To run one former target, use its module
name as a filter, for example `cargo test --test daily_english daily_care_english::`.
For `--exact`, include the module prefix. Register new case files in their suite's
`main.rs` and the [functional tensor](../functional-tensor.json). Keep fixtures that
relaunch themselves or change process-wide pack settings as standalone targets.

These are common entry points, not an exhaustive inventory. Run each added batch's
integration suite while retaining frozen baselines; use the [full testing workflow](testing.md)
for a release. `bash scripts/test-linux-ci.sh ibus` and
`bash scripts/test-linux-apps.sh vocabulary` add private native/application checks without
operating a personal input method. Synthetic provider failures do not establish real
network or large-model quality.

## Load packs and startup snapshots

Built-in data changes require recompilation. Packs are separate data files with explicit
CLI install, enable, disable, replace and remove operations. Hosts and panels load and
freeze their snapshots at startup. Finish or cancel the draft, exit normally and restart
both processes to load a new combination. `Lexicon::from_json` only parses data; it does
not read personal settings, replace a runtime snapshot or connect to a model.

Extensions append while preserving built-in layers, homophone order and weights.
Identical entries are skipped; conflicts are rejected. Startup isolates individual damaged
pack records; an invalid whole registry falls back to built-in data and records an error.
Library consumers initialize explicitly through `packs::initialize`; initialization cannot
be repeated after the first query.

See the [pack SDK](../../sdk/offline-packs/README.md) and [Linux data guide](../linux-packaging-data.md)
for usage. The [pre-reorganization record](../history/2026-10/pre-reorganization/lexicons.md)
preserves earlier investigations and counts; those values are historical.
