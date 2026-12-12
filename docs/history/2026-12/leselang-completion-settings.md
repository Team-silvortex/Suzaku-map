# Completion settings in Lese and the Linux panel

Recorded 2026-12-12 on the working tree based on 0.11.2, build 61,
`ebde9a2700605dc8b96a6ff7121dba33260b2f14`. This extends the earlier
[sentence continuation work](prediction-sentence-continuation.md).

## Scope

- R08 covers the [assistant review](../../assistant.md#review-input-completion-on-linux).
  The owner supplies a settings revision. Preparing a proposal, pressing Enter
  or opening the review from the candidate strip cannot change a setting.
  A fresh click authorizes the displayed operation once. A changed mode,
  a replacement proposal or an unfinished composition prevents a stale click.
- R09 keeps the native input authority separate. The assistant and the
  [Model settings tab](../../model-providers.md#continue-a-sentence-after-a-pause)
  use the same input settings writer. An actual change requests only
  `llm_completion_mode`. The input host confirms it before the prediction mode
  changes. A missing receipt cannot turn a cached snapshot into a success.
- R10 and R11 cover the [Lese targets](../../development/leselang-integration.md).
  The [sample](../../../examples/leselang/completion-mode.lese) runs on
  independent in-memory settings. The draft and native targets retain 25
  operations each, with 22 shared. The settings target adds three, for 31
  distinct operations. The assistant can propose 27. The owner keeps control
  of the settings revision.

## Checks and limitations

The pinned worker from LeseLang `a7be15b66108fbfe9a6a914cec03f6fb213ae173`
had SHA-256 `8726aae0118e3e9db82981ff1b76387682b640e9a60c175f0028d2adab41b0bb`.
The first 49-case run passed every case but returned a failure because the
runner still required exactly 48. The updated runner requires 49 and passed
with exit code zero. Seven private IBus protocol groups also passed.

The initial restricted process could not open local test sockets. A separate
run with loopback and private sockets enabled tested the library, panel, CLI
and 15 integration targets. It passed 1,612 tests with 32 explicit ignores.
The separate 26-case Linux UI gate passed. The private window fixture used a simulated
settings receiver to verify an unchanged read, a successful change, a failed
change and preservation of draft and candidates. The settings scene tests
checked eight interface languages at widths of 420, 620 and 960 pixels.

The isolated Linux IBus composition suite also passed, including deep-mode
reload, local fallback, rejection of rewrites, numeric selection, undo and
exact commit. Strict Clippy passed for all targets and features and for the
library, CLI and worker test with default features disabled.

No physical keyboard, personal desktop, remote CI, installed release or real
model was used for acceptance. These results do not measure model latency or
quotation accuracy. The existing maturity scores remain unchanged.
