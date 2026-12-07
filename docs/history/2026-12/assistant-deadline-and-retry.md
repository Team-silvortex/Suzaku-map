# Assistant deadline reporting and keyboard retry admission

Recorded 2026-12-07, source baseline
`90b15fd6f98d9b47d9669931c8c98601da2acf60`, version **0.11.1 / build 60**.
This is a working-tree follow-up to relation R06 in the
[functional network](../../functional-network.md), not a new release. The prior
network recalibration changes remain intact.

## Reproduced defects

The model worker distinguished pending acceptance from physical worker occupancy,
but an empty completion channel returned immediately without checking the task
deadline. A blocked provider or factory could therefore leave the window waiting
past the original deadline. Late replies were already rejected on completion;
the defect was delayed timeout reporting, not acceptance of stale model output.

The view disabled pointer Send while the worker was busy, but keyboard Prepare
had a different admission path. After cancellation, Enter reached the runtime's
Busy rejection and replaced the cancellation/unknown-billing notice with
`Assistant request pending`. When the retired worker subsequently drained with
no accepted response, nothing corrected that persistent status. Close/reopen
could produce the same misleading retry state.

## Changes and boundaries

- An owner poll with no completion checks the still-pending lease. Expiry reports
  Timeout once, retires acceptance and signals cancellation, without freeing the
  physical worker slot. A later success or failure only drains the slot. Cancel,
  clear or a changed recipient cannot receive a new timeout from retired work.
- Send rendering and keyboard Prepare share one eligibility predicate. Busy
  conversation retries, empty drafts and active IME composition do not dispatch
  a new request. The existing unsent draft and retirement notice are retained.
  Slash commands remain local and usable while model work drains. Settings Enter
  continues to apply settings, subject to composition and the storage busy lock.
- No task is automatically retried, no extra worker is spawned, and cancellation
  or timeout does not establish that a provider did not execute or bill a request.
  Input prediction, native grants and the main editor's draft remain independent.

Production changes are confined to the
[worker](../../../src/assistant/worker.rs) and
[view admission](../../../src/bin/panel/assistant_view.rs). The extended
[private window regression](../../../src/bin/panel/assistant_native_test.rs)
uses a channel-blocked injected factory for Cancel, close/reopen and Timeout;
it never constructs a real provider for these cases. The existing synthetic
loopback HTTP conversation test remains part of that same window test.

## Verification record

Before the corresponding production fixes:

- Worker tests: 12 passed, 2 failed, exit 101. Both failures required a Timeout
  before releasing the blocked adapter/factory. The adapter was released before
  asserting, so the failure did not depend on background cleanup timeouts.
- New Prepare eligibility tests: 0 passed, 3 failed, exit 101. Rejected keyboard
  intents still returned `Some(Prepare)` while the pointer control was disabled.
- Private assistant window: 0 passed, 1 failed, exit 101. After Cancel and Enter,
  the actual status was `Assistant request pending`, not the expected cancelled
  notice. The synthetic factory had already drained before this assertion.
  Later scenarios behind that first failure are not claimed as executed.

After the worker fix, its 14 tests passed. A separately scoped assistant library
run passed 86 tests, including synthetic HTTP transport and configuration/storage
checks. These focused results overlap subsequent regression targets; they are
not additive whole-project counts.

An independent two-target run then completed with exit 0:

```sh
CARGO_BUILD_JOBS=2 cargo test --locked --offline --all-features --lib --bin panel -- --test-threads=1
```

It passed **1,361** tests: 946 library and 415 panel, with 0 failures, 32 existing
explicit ignores and 0 filtered tests. Library execution took 75.65 seconds and
panel execution 8.70 seconds, excluding compilation. This is the complete suite
for those two targets, not the entire repository or all private UI gates.

The separately opted-in exact test
`assistant_native_test::native_assistant_isolated_composer_and_single_use_proposals`
passed (1 passed, 0 failed, 444 filtered; exit 0, 4.23 seconds excluding build).
Its new Cancel, close/reopen and blocked-factory Timeout cases preserve the
retirement status and composer through Enter retries and stale completion drain.
They assert no second factory, no accepted history/proposal and unchanged main
editor state. Existing composition, settings and synthetic HTTP checks remain.

Strict all-target/all-feature Clippy (`--locked --offline -- -D warnings`) passed
with exit 0 in 39.66 seconds. Formatting and whitespace checks passed. The static
guard groups passed 50 tensor, 52 documentation, 21 package-documentation and
11 offline-pack shipping tests; all 300 packaged audit links resolved. These
checks do not upgrade runtime, package or publication maturity.

The private graphics environment uses fresh XDG paths, D-Bus and Xvfb, with Mesa
llvmpipe explicitly selected and confirmed in the adapter log. Production event
handlers receive synthetic keyboard/IME events; this is not physical keyboard,
personal IBus, native Wayland or hardware-GPU acceptance. No real cloud request
or user-service operation is part of this work.

The registered source/test digest is
`b3a3698d6acf94622eb96ca52c1cd5ed689d8213a87d6c44e0b4eda654917025`.
R06's endpoint revisions are null because the implementation is uncommitted;
the baseline SHA above does not identify these changed bytes. The preceding
recalibration record retains its own earlier digest and static-only scope.

Transient logs and original failure receipts are in
`/tmp/suzaku-assistant-deadline.5htQTL/`. No commit, push, installation, version
change, release or recurring automation is performed. Maturity scores remain
unchanged; local results do not establish remote CI or real-model acceptance.
