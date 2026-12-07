# Native assistant completion and candidate availability

Recorded 2026-12-07 on Suzaku 0.11.0/build 59, based on
`d51ac13d30e2703ac7b969ee7f0946d203f13215`. Existing uncommitted Lese compatibility
and shared operation-preparation work is retained. This increment separates
local queue presentation from authoritative host-frame admission; it is not a
release or installation.

## Reproduced failure

An assistant edit makes `native_candidates_busy()` true. A subscription can
install the resulting revision while the edit is pending, caching that busy
value in `NativeCandidatePage`. When the same-revision receipt arrives later,
the assistant drains its queue, but the panel correctly declines to reinstall
an equal revision. Candidate cards and page controls then remain disabled until
another frame refresh. Rejection, cancellation and timeout can drain without a
new frame at all. Dispatch also previously left the rendered busy projection
stale until a frame arrived.

The new private UI regression failed against the original runtime with
`SubscriptionFirst: drained assistant left native candidates disabled`:
0 passed, 1 failed, 432 filtered, actual process exit 101 (10.430 seconds).
That first failure is not evidence that every later scenario ran on old code.

## Architecture boundary

- [`poll_assistant_native`](../../../src/bin/panel/assistant.rs) keeps receipt
  admission on the existing revision/identity checks, then separately reconciles
  queue occupancy. Pending-state changes request redraw even when the status
  label is unchanged and no receipt frame is installed.
- [`sync_native_candidate_busy`](../../../src/bin/panel/native_sync.rs) changes
  only the existing native page's derived `busy` bit. It does nothing outside
  native ownership or when the value is already correct. It preserves every
  other native busy reason, candidate identity, page position and draft.
- A dedicated [interaction invalidator](../../../src/bin/panel/controller.rs)
  retires cached/presented scene targets, assistant-strip grants and old
  candidate/page mouse or touch presses. It does not finish handwriting, clear
  scroll state, reconfigure prediction or terminate unrelated drags.

The first implementation used the general geometry invalidator. Review found
that it calls `finish_handwriting_stroke`, which performs recognition and model
reconfiguration. An added regression actually failed before replacing that
call: `busy-only candidate refresh must not finish an active handwriting stroke`,
0 passed, 1 failed, 432 filtered, exit 101 (11.542 seconds). The final narrow
invalidation passed the same assertions. Existing geometry-change behavior was
not changed.

## Regression scope

The [new private test](../../../src/bin/panel/assistant_completion_native_test.rs)
uses the real panel owner and native session against a synthetic Unix `J`
endpoint. It covers subscription-before-receipt, receipt-first without a subscription,
rejection, cancellation, real timeout, an already-unconfirmed status and a
stale receipt behind a newer frame. The timeout fixture withholds its response
for 400 ms after observing the exact request; the production 350 ms absolute
deadline is unchanged. Cancellation/timeout do not prove no effect occurred.
There is no retry or rollback.

Each completion must restore rendered candidate/page targets when appropriate,
retain the expected frame/draft, and leave idle repeated polls idempotent.
A separate existing native action keeps the aggregate busy barrier in place.
An active synthetic handwriting stroke retains its samples, pointer ownership,
recognition generation and displayed results across a busy-only transition.
Old candidate/page mouse and touch presses are retired and cannot send on
release. Two GPU-free tests cover page/selection boundaries, idempotence and
absence of a page in the local editor.

The final targeted UI command exited 0 in 10.909 seconds: 1 passed, 0 failed,
432 unrelated tests filtered. That one test contains the seven completion
scenarios plus the busy-barrier, active-ink and stale-press checks; these are not
reported as separate test counts. Mesa emitted a no-DRI3 informational warning;
window rendering and all target assertions completed successfully.

The test is registered as an exact required entry in the existing private
Linux UI gate. It never calls the application's live subscription/tray startup,
attaches to the personal IBus host, injects keys or calls a model. Only private
Xvfb, D-Bus, XDG state and synthetic IPC are used.

## Gate integration and verification

The complete existing private UI command exited 0 in 138.641 seconds:

```sh
LIBGL_ALWAYS_SOFTWARE=1 bash scripts/test-linux-ci.sh ui
```

It executed 25 exact required panel tests and the separate startup-guard CLI
test, each with one pass and no failures. The new completion test is included,
not added again to that count. All original cases, private-state isolation and
90-second per-case deadlines remain. `LIBGL_ALWAYS_SOFTWARE` is a requested
environment setting, not proof of the selected Vulkan adapter: the glyph test
reported the NVIDIA adapter. These are isolated surfaces, not personal desktop
or physical-input acceptance.

Adding the required CI entry initially broke seven of 19 historical routing
guards (actual exit 1). A new exact-entry projection now precedes the unchanged
older assistant projection. Four additive guard tests reject missing, duplicate,
renamed, moved, reordered or changed-neighbor entries; historical fingerprints
and old limits remain unchanged. All 23 routing guards pass (exit 0), as do the
related native-model (20), held-language (18), custom-language (13), boundary
(15), continuation (16) and long-input (11) groups. This is local CI-script
validation, not a completed remote CI run.

The related-target regression command completed independently with actual exit
0 in 80.374 seconds:

```sh
cargo test --locked --all-features --lib --bin panel --bin suzaku_tool --test leselang_worker -- --test-threads=1
```

| Selected target | Passed | Failed | Explicit ignores | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Library | 944 | 0 | 2 | 0 |
| Panel | 403 | 0 | 30 | 0 |
| CLI | 53 | 0 | 0 | 0 |
| Controlled worker fixtures | 15 | 0 | 0 | 0 |
| Total | 1415 | 0 | 32 | 0 |

The new UI test is one of the 32 explicit ignores in that ordinary invocation
and is exercised separately by the complete UI gate above. These four targets
are not the entire project test suite or a new upstream-worker/real-model run.

Strict all-target/all-feature Clippy (`--locked -- -D warnings`) exited 0 in
6.697 seconds. Formatting, `bash -n` and whitespace checks passed. ShellCheck
was not installed and is not claimed as run. Documentation guards passed 52
tests, package-documentation guards 21, and tensor guards 34; navigation,
translation references, the immutable archive and 300 packaged audit links
also passed. The tensor retains previous maturity scores and now binds source
digest `e88591b0c9d43a1fe50e3062df0a6b0b423c7c3297e27702259491f29abacdbf`.

Transient red/green logs are under `/tmp/suzaku-assistant-busy.swkb8Z/`.
No dependency, vocabulary, pack, SDK, version metadata, personal configuration,
commit, push, release or recurring task is changed by this increment. Earlier
acceptance records retain their own source identities and scopes.
