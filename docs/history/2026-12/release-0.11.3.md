# 0.11.3 source preparation — 2026-12-12

The [version notes](../../releases/0.11.3.md) cover **0.11.3 / build 62**,
based on `ebde9a2700605dc8b96a6ff7121dba33260b2f14`. This is a source-only
update. The representative download remains [0.11.0](../../releases/0.11.0.md)
and the rollback remains [0.10.6](../../releases/0.10.6.md).

## Change records

- [Sentence continuation](prediction-sentence-continuation.md) covers the
  optional longer completion mode, exact prefix checks and local fallback.
- [Completion settings](leselang-completion-settings.md) describes the initial
  proposal path and isolated settings preview.
- [Language, paging and translation](assistant-language-pages-translation.md)
  extends that preview and records the Linux host change. Use the new host
  with the new panel for draft-preserving language changes.

These development records have separate scopes. Their intermediate operation
counts and test results describe the corresponding working trees.

## Version and data integrity

The Cargo manifest, root lock entry, Android version name and code, and both
macOS version pairs changed in five files. A byte comparison with the parent
confirmed exactly eight substitutions. All 372 dependency packages and 371
registry checksums were unchanged.

The lexicon, pack and SDK directories retained all 33 files and 967,668 bytes.
The sorted SHA-256 manifest digest was
`b1579d929a0f9e1a2ca32be840597d11014442a1a910d1b649a248f74ed099d4`.
The [functional tensor](../../functional-network.md) preserved all 75 feature
IDs and 87 maturity vectors. Its preparation snapshot covers 634 registered
source and test files, with SHA-256
`2a9c0eb58511d2e977bf82135e80f15abc11de631a85c134fe801e8e7fc8488e`.
The base revision and dirty flag identify the working tree before commit.

## Post-bump verification

Rust checks use toolchain 1.95.0, locked offline dependencies, at most two
build jobs per command and serial tests. The checks below overlap.

- The first all-features run stopped after 301 passing groups. The
  [auxiliary-window fixture](../../../tests/panel_auxiliary_recovery.rs)
  could not compile the production event handler because the simulated
  panel lacked `ime_settings_sync` (E0609). The fixture now checks that
  both windows reflect a pending completion change and its subsequent
  acknowledgement after a retry. All 16 nested cases passed. No production
  code or timeout changed in this fix.
- **Split all-features regression.** The 301 completed groups passed 3,443
  tests. A second run covered the repaired group and all 31 remaining
  integration groups, with 219 passing tests. Doc-tests ran separately
  with zero examples. The 334 distinct groups match Cargo's target list.
  These runs cover 3,662 passing tests with no outstanding failures, 41
  pre-existing explicit ignores and zero filtered tests. The original
  failure remains part of this record.
- Strict all-target Clippy passed with all features and with default features
  disabled. Both runs used `-D warnings`.
- The separate headless run passed 980 tests across the library, command
  line and worker, with two explicit ignores. The macOS host target had
  no runtime tests on Linux.
- Formatting, documentation, functional tensor, workflow and native test
  checks passed. The package documentation check resolved 300 audit links.
- The isolated Linux UI gate passed all 26 tests. Private IBus custom
  shortcuts and slow settings I/O passed, including continued editing during
  a language save and cancellation of stale changes. Six additional settings
  and data recovery tests passed with isolated configurations.
- The pinned LeseLang worker passed 50 integration cases. Seven private IBus
  protocol groups passed with the Linux host.
- The full private IBus gate passed with default and inline preedit. Both
  runs covered draft-preserving language changes, stale target rejection,
  editable deep continuations, recovery and local fallback on HTTP errors.
  The separate offline pack gate passed 14 English, Chinese and Japanese
  input workflows.

These local checks do not establish live model quality, physical keyboard
behavior, personal desktop compatibility, remote CI or package acceptance.
