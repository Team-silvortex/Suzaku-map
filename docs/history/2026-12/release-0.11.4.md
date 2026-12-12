# 0.11.4 source preparation — 2026-12-12

The [version notes](../../releases/0.11.4.md) cover **0.11.4 / build 63**
based on `1dbfcc6635d05c8d4344e7556ec691601c9f0415`. This source update
keeps [0.11.0](../../releases/0.11.0.md) as the representative download
and [0.10.6](../../releases/0.10.6.md) as the rollback.

## Development records

- [Editor ownership and write acknowledgements](assistant-editing-and-receipts.md)
  describes the compact window and completion settings regressions.
- [LeseLang 0.3.7](leselang-037-highlighted-candidate.md) identifies the
  worker source and covers adoption of the highlighted candidate.
- [One-step undo](leselang-undo-adoption.md) records the previous spelling,
  unchanged choices, numbered review and the native request limits.

The records above describe their respective pre-bump working trees. The
registry now has 37 operations and 33 Assistant proposals. Only the focused
host can restore a spelling from a native draft.

## Architecture and disk use

The English, Chinese, Japanese and compatibility suites share checks inside
four executables. The migration retained all 934 case names and bodies after
normalizing relative resource paths. Tests that relaunch themselves still
have independent executables. A repository check compares suite declarations
against fixture files and the functional inventory. The six original documents
in the October archive still reproduce their original hashes after reversing
the link updates.

Four drawing paths share a scrolling text iterator. Identity responses now
use the existing recursive JSON parser after the same byte limits are applied.

A local packaging comparison on the preceding 0.11.3 working tree used the
same four Cargo executables for both runs. Removing unnecessary symbols reduced
their combined size from 42,929,824 to 33,161,064 bytes. Build IDs, dynamic
symbols, dependencies and shared payloads matched. Separate and combined
builds produced identical archives and checksum files. These figures describe
that experiment only. No 0.11.4 download is being published.

## Version and inventory checks

The Cargo manifest and root lock entry, both macOS property lists and the
Android version fields contain exactly eight version substitutions. All
372 dependency entries and 371 checksums are unchanged. The 33 lexicon,
pack and SDK files retain the previous sorted SHA-256 manifest digest
`b1579d929a0f9e1a2ca32be840597d11014442a1a910d1b649a248f74ed099d4`.

The [functional tensor](../../functional-network.md) preserves all 75
feature IDs and 87 maturity vectors. The snapshot covers 654 implementation
and test paths with SHA-256
`c5443cdceb04529af583e3b0ed8defafd7a609fb5a4bc857c5e58b79c9b031be`.
The head and dirty flag describe preparation before committing.

## Local verification

Rust 1.95.0 used the locked dependencies offline, up to two build jobs per
command and serial test execution. Separate checks below have overlapping
coverage.

- Strict Clippy passed on all targets, both with all features and with default
  features disabled. Formatting and 419 static checks passed, including
  fixture registration, document history and native workflow checks.
- Without default features, the library, CLI and worker fixtures passed
  991 tests with two explicit ignores. The macOS host had zero runtime
  cases on Linux.
- The pinned LeseLang 0.3.7 worker passed 54 integration checks with each
  CLI build. Nine protocol groups passed against an isolated IBus engine.
- All 26 isolated UI and startup checks passed. The private shortcut and
  slow settings tests covered editable drafts and cancellation of stale actions.
- The all-features regression exited successfully in one run. All 198 result
  groups matched the Cargo inventory, including 186 integration targets and
  the documentation group. There were **3,688 passes, zero failures, 41 explicit
  ignores and zero filtered tests**. The four daily suites passed 304 English,
  316 Chinese, 266 Japanese and 48 compatibility cases. The auxiliary-window
  recovery target passed in the same run.
- The complete private IBus checks passed with both default and inline
  preedit. Fourteen offline pack workflows and six separate settings and data
  recovery cases also passed.

These checks covered local builds and isolated sessions. They did not test
a personal desktop, a physical keyboard, a live model or a 0.11.4 installation.
Remote CI status is separate from these pre-commit results.
