# Assistant composition ownership during settings completion

Recorded 2026-12-07 on Suzaku 0.11.0/build 59, based on
`d51ac13d30e2703ac7b969ee7f0946d203f13215`. Prior uncommitted architecture and
storage-recovery changes remain intact. This is an assistant UI correction,
not a version change, release, installation or new model integration.

## Cause and boundary

The assistant opens with an asynchronous settings Load. The conversation composer
remains editable while that operation runs. Previously, synchronizing a changed
connection unconditionally cleared the view's IME preedit, even when the
conversation draft, rather than a model-settings field, owned that composition.
Storage busy transitions had the same unconditional cleanup.

This also cleared the separate `ime_active` marker used for rejected oversized
preedit. An Enter intended to confirm composition could then be interpreted as
Send or Prepare for the already committed prefix. The same lost ownership could
allow Backspace or key text into a still-composing draft. The tests do not claim
that any real user message was sent; the defect is reproduced with synthetic
input and private settings only.

The view now uses the existing `focused_model_field` owner discriminator when
cleaning preedit on connection replacement or storage busy state. A model field
still loses its own composition when its draft is replaced or editing is locked.
Conversation composition retains its text, cursor and ownership, including when
its preview was rejected. No pending text is copied between these two editors.

Explicit field/focus transitions, real IME Commit/Disabled cleanup, send limits,
configuration consent, worker backpressure and one-time native grants are
unchanged. The existing owned-key hold continues to suppress an Enter repeat
after IME Commit until the physical-key release is routed. The fix adds no
automatic send, provider call, retry, persistence field or dependency.

## Verification

Before the production change, the view group with the first three new tests
reported 36 passes and 2 failures, 403 filtered tests, and actual exit 101 in
8.901 seconds. The failing assertions retained neither conversation ownership
after a changed connection nor after a storage-busy transition. The fourth new
test was added afterward to explicitly preserve model-field busy cleanup.
No assertions beyond a failed assertion are counted as executed.

The extended [private assistant window test](../../../src/bin/panel/assistant_native_test.rs)
also failed on the original implementation: 0 passed, 1 failed, 441 filtered,
actual exit 101 in 11.277 seconds. Its first new failing assertion was
`initial settings completion must preserve conversation preedit`.

After the two ownership guards were added, all 39 view tests passed, with
403 filtered and actual exit 0 in 8.428 seconds. The four new cases each cover
both visible Unicode preedit and rejected oversized preedit. They check retained
composition and cursor, suppressed Send/Backspace, completed text, and unchanged
cleanup/edit locks for the model-settings editor.

The same extended window test passed, with 1 passed, 441 filtered and actual
exit 0 in 7.878 seconds. It starts a real settings worker against a newly created
private file, then deliberately leaves completion unpolled while a rendered
composer receives synthetic IME events. The owner subsequently accepts Load
without losing composition. The production keyboard handler suppresses Enter
and its repeat through IME Commit, retires the hold on release, and produces the
exact full-text Prepare request on a fresh Enter. That request is inspected and
removed before dispatch: the new case never creates a model runtime or sends
network traffic. The existing synthetic HTTP conversation case is unchanged.
The fixture restores its owned settings/lock preconditions before older cases.

This uses private Xvfb/D-Bus/XDG state and production event-routing functions;
the new key events are controlled handler calls, not physical keyboard/IBus
hardware acceptance. No deadline, historical assertion or ignore is relaxed.

The related-target run completed with actual exit 0 in 87.211 seconds:

```sh
cargo test --locked --all-features --lib --bin panel --bin suzaku_tool --test leselang_worker -- --test-threads=1
```

It passed 1424 tests: 944 library, 412 panel, 53 CLI and 15 controlled worker
fixtures, with 0 failures, 32 existing explicit ignores and 0 filtered tests.
This is four selected targets, not the entire repository suite. The focused
view results overlap the panel target and are not added again. The ignored
private UI tests run separately.

The complete private Linux UI gate (`LIBGL_ALWAYS_SOFTWARE=1 bash
scripts/test-linux-ci.sh ui`) exited 0 in 131.413 seconds: all 25 exact panel
cases and the startup-guard CLI case passed. The extended assistant case is
included, not counted twice. Mesa's no-DRI3 messages did not prevent the
presentation assertions. The glyph test reported a Vulkan NVIDIA adapter;
the environment flag is not a software-rendering guarantee.

Strict all-target/all-feature Clippy with `--locked -- -D warnings` exited 0
in 6.027 seconds. Formatting and whitespace checks passed. CI-routing guards
passed 23 tests, documentation guards 52, package-documentation guards 21 and
tensor guards 34. Documentation navigation, immutable archive checks and all
300 packaged audit links passed. Historical maturity scores are unchanged;
the updated tensor source digest is
`98fa8000c8129cd0725624348fe94dec95ab656dc92728d2453bcd4d3d7931d4`.

Transient logs and subprocess exit receipts are under
`/tmp/suzaku-assistant-ime.AW4QZr/`. No commit, push, release, installation,
personal configuration/service change or recurring automation was made. These
local checks do not establish remote CI, real-model quality, physical keyboard
or non-Linux runtime acceptance.
