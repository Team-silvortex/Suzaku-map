# One-step adoption undo and numbered review

Checked on 2026-12-12 against the 0.11.3 working tree based on
`1dbfcc6635d05c8d4344e7556ec691601c9f0415`. This extends the earlier
[LeseLang 0.3.7 trial](leselang-037-highlighted-candidate.md). The
[Assistant guide](../../assistant.md#quick-actions) covers the user workflow.

## Observed failures

- Adopting `hello` from `hel` and choosing the literal `hello` again by number
  lost the previous spelling. Backspace then deleted a character. A private
  IBus check reproduced the failure on the short draft. The retained long
  regression reproduced it with a full prefix on the standard shortcut profile.
  Both the number path and the companion adoption path now preserve the
  previous spelling on an unchanged choice. The completion owner replaces
  it when the spelling actually changes.
- An out-of-range candidate could be authorized, consuming a proposal before
  the native bridge rejected it. The panel now keeps the proposal and disables
  approval until its numbered row is present. The visible list and approval
  strip use the same one-based numbers. The script index remains zero-based.
- The chat length limit could cut off the end of a valid candidate read.
  A separate local transcript limit keeps the 4096-byte body and numbering.
  A regression walks the pages through row 32. The 2000-scalar model reply
  limit remains in force.

## Authority and outcomes

| Relation | Owner and evidence |
| --- | --- |
| R08 | Assistant prepares `/undo` without arguments. A current public draft and a separate single-use gesture are required. Backspace, deleting the last character and undo have distinct review labels. |
| R09 | Only the focused engine knows the previous spelling. It checks the host, input context and revision before the `U` action in a `J` request. The bridge requires a changed, nonempty seed in the matching receipt. Older hosts fail without falling back to deletion. |
| R10 | The [isolated example](../../../examples/leselang/undo-adoption.lese) restores the seed in the same run. One in-memory spelling survives reads and identical re-adoption. Later edits retire it. |
| R11 | Worker v4 still allows 32 entries per target. The local catalog uses 27, native 29 and settings 5. The draft catalogs share 24 operations. Of 37 distinct operations, 33 are eligible for Assistant proposals. |

No receipt means an uncertain outcome. Timeout or cancellation retires the
pending result without proving that the host skipped the edit. The existing
owner still drains the operation. No automatic retry or rollback is performed.
The public frame contains no undo history. A nonempty draft alone cannot
guarantee that the host has an undo available.

## Verification

- All 54 official worker tests passed, including English, Chinese and Japanese
  spellings, repeated undo and isolated runs. The worker source and build
  are the same as in the [preceding trial](leselang-037-highlighted-candidate.md).
- Nine private IBus protocol groups passed. A Chinese reading of 256 scalars
  could be restored. With 257 scalars in the stored spelling, owned undo and
  owned Backspace both refused the restore. The ordinary keyboard path could
  still use the original spelling.
- The private shortcut gate passed both profiles, including the retained
  long-draft repeat-choice regression. Source checks initially detected the
  new helper and changed number handling. The updated checks verify the
  exact changes, retain the historical hashes and reject altered undo paths.
  Nine focused Python suites passed 135 tests.
- Selected Rust targets passed 1,513 tests with 32 explicitly ignored using
  all features, and 991 with two ignored without default features. Both runs
  had zero failures or filtered tests. They overlap. Strict Clippy passed on
  all targets with all features and on the library, tool and worker fixtures
  without default features.
- All 26 private window and startup checks passed under Xvfb with Mesa.
  Synthetic panel gestures, private engine events and controlled Rust
  receipts cover separate boundaries. No personal session, physical keyboard,
  live model, installed build or remote CI run was used for this record.
