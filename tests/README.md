# Rust integration tests

[简体中文参考](../docs/zh-CN/tests/README.md) · [Build and test](../docs/development/testing.md) · [Architecture](../docs/development/architecture.md) · [Android instrumentation](../android/development.md#validate-with-an-isolated-emulator)

Cargo builds one executable per top-level test file or subdirectory with a
`main.rs`. Put related in-process fixtures beside the entry point and add a
`mod` declaration there. Keep a separate target when a test relaunches its
own executable, sets process-wide state that cannot be reset, or needs an
independent process for another reason.

## Find a suite

| Target | Coverage |
| --- | --- |
| [draft_edits](draft_edits/main.rs) | Editor lifetime, history, pending edits and provider results |
| [english_context](english_context/main.rs) | Spacing, protected context and long drafts |
| [pinyin](pinyin/main.rs) | Chinese readings, partial syllables and continuation order |
| [romaji](romaji/main.rs) | Japanese readings, completion boundaries and release tails |
| [ime_engine](ime_engine/main.rs) | Engine behavior, GPU scenes and UI alignment |
| [panel_layout](panel_layout/main.rs) | Panel geometry, settings, text fit, themes and labels |
| [daily_english](daily_english/main.rs) · [daily_chinese](daily_chinese/main.rs) · [daily_japanese](daily_japanese/main.rs) | Daily vocabulary by language |
| [daily_compatibility](daily_compatibility/main.rs) | Frozen ordering, historical fingerprints and cross-language replay |

## Run a focused check

From the project root, select a target and then a module or case. If a former
`--test` name is now a module, use its filename stem followed by `::`.
Check the list before interpreting the result. An empty filter match can exit
successfully without running any tests.

```sh
cargo test --locked --all-features --test pinyin -- --list
cargo test --locked --all-features --test pinyin chinese_reading_boundaries:: -- --test-threads=1
cargo test --locked --all-features --test ime_engine --test panel_layout -- --test-threads=1
```

For a new module, register the entry point and the file as test evidence in
[the functional tensor](../docs/functional-network.md). Run
`python3 -B scripts/test-functional-tensor.py` to catch missing modules and
accidentally compiling an integration target twice. See
[lexicon maintenance](../docs/development/lexicons.md#run-vocabulary-regressions)
for data ordering and [the full gates](../docs/development/testing.md#run-the-rust-gates)
before release.

## Paths in the October archive

The [frozen guides](../docs/history/README.md#immutable-pre-reorganization-sources)
retain the paths used at the time. These are the current locations of the
referenced files that moved in December. The filenames are unchanged.

- [`ime_engine_core.rs`](ime_engine/ime_engine_core.rs) in `ime_engine`
- [`ime_engine_ui_alignment.rs`](ime_engine/ime_engine_ui_alignment.rs) in `ime_engine`
- [`ime_panel_content_fit.rs`](panel_layout/ime_panel_content_fit.rs) in `panel_layout`
- [`ime_panel_drag_regions.rs`](panel_layout/ime_panel_drag_regions.rs) in `panel_layout`
- [`ime_panel_theme.rs`](panel_layout/ime_panel_theme.rs) in `panel_layout`
- [`ime_translation_ui.rs`](panel_layout/ime_translation_ui.rs) in `panel_layout`
- [`ui_localization.rs`](panel_layout/ui_localization.rs) in `panel_layout`
- [`chinese_function_words.rs`](pinyin/chinese_function_words.rs) in `pinyin`
- [`chinese_mixed_boundary.rs`](pinyin/chinese_mixed_boundary.rs) in `pinyin`
- [`chinese_partial_continuation.rs`](pinyin/chinese_partial_continuation.rs) in `pinyin`
- [`chinese_partial_sentence_probe.rs`](pinyin/chinese_partial_sentence_probe.rs) in `pinyin`
- [`chinese_prefix_priority.rs`](pinyin/chinese_prefix_priority.rs) in `pinyin`
- [`chinese_sentence_continuation.rs`](pinyin/chinese_sentence_continuation.rs) in `pinyin`
- [`japanese_completion_backfill.rs`](romaji/japanese_completion_backfill.rs) in `romaji`
- [`japanese_completion_boundaries.rs`](romaji/japanese_completion_boundaries.rs) in `romaji`
- [`release_japanese_tail.rs`](romaji/release_japanese_tail.rs) in `romaji`
