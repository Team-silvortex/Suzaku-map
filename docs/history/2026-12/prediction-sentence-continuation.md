# R03 sentence continuation

Recorded 2026-12-12 on the working tree based on Suzaku 0.11.2, build 61,
commit `ebde9a2700605dc8b96a6ff7121dba33260b2f14`. See the
[configuration guide](../../model-providers.md#continue-a-sentence-after-a-pause)
and the [functional network](../../functional-network.md).

## Behavior

Standard completion retains its 120 ms pause and short English continuation
policy. Deep mode schedules one replaceable request after 400 ms. The HTTP
deadline is a separate setting. The same provider can handle either request
without changing the model or its reasoning options. Only the user can adopt
or commit a suggestion. Text that describes a task carries no execution rights.

## Reproduction and correction

The initial HTTP checks failed on a continuation longer than six added English
words and on a schema requiring exactly two suggestions. The new task accepts
longer text within the existing scalar budget and permits abstention. A second
set of negative controls found that a one-character budget after `hel` let
`hello!` through instead of `help` when the local choice was `hello`. It also
exposed unprotected literal input in CJK mode and the short-word hint on an
unknown English word. The corrected seven HTTP tests passed on loopback.

The private IBus composition fixture adds a synthetic long reply and an
unrelated rewrite. The initial historical checks detected the added lines.
The [projection](../../../scripts/fixtures/native_partition_projection.py)
now checks the new reply, call site and exact function bytes before comparing
the prior suite to its original hashes. Mutation tests cover removed or
duplicated calls and changed assertions. All old deadlines remain in place.

## Verification scope

- One scoped Rust run covered the library, panel, CLI and 13 integration
  targets. 1,568 passed, 32 were explicitly ignored, and none failed or were
  filtered. The [protocol tests](../../../tests/draft_edits/prediction_protocol.rs) cover
  English, Chinese and Japanese candidate lists, explicit commits, disabling
  prediction during a request, stale replies and timeout fallback.
- All 26 isolated UI checks passed under Xvfb and Mesa software rendering.
  A mode-only reload preserved the draft, caret, committed context, translation
  and adoption undo while switching the same response between modes.
- The [native composition partition](../../../scripts/test-native-sync.py)
  passed in a private IBus session. The English continuation reached the
  first page. Number selection kept it editable, Backspace restored the
  original spacing, and Enter delivered the full sentence once.
- Two one-shot English CLI probes used a loopback fixture with a fixed
  2,100 ms delay. A 1,200 ms budget timed out at 1,202 ms with local rows
  intact. A 2,500 ms budget accepted the full sentence at 2,101 ms. Each
  probe made one request and left its temporary settings path absent.
  The CLI measures provider time directly and skips the typing pause.
- Strict all-target, all-feature Clippy passed. The functional tensor records
  this as regression evidence without a maturity increase.

The examples use synthetic replies. Real model latency, quotation accuracy,
the meaning of generated instructions, physical keyboard behavior, packaging
and remote CI remain unverified by this run.
