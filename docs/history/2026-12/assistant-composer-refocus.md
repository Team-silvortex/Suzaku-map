# Assistant same-field focus and IME ownership

Recorded 2026-12-07, source baseline
`90b15fd6f98d9b47d9669931c8c98601da2acf60`, version **0.11.1 / build 60**.
This is an uncommitted R06 conversation-owner follow-up in the
[functional network](../../functional-network.md), not a release or a new model
integration. Earlier deadline and settings-form changes remain intact.

## Reproduced defect

Clicking the already-active chat composer called `focus_composer`, which
unconditionally cleared its preedit and composition marker. The input owner
had not changed, and the window still allowed IME input. Enter could therefore
create a Send intent before the input method committed its composition.

The new CPU regression failed before correction: 0 passed, 1 failed, exit 101,
449 filtered. The accepted-preedit case lost its active composition marker.
An independent private native regression also failed: 0 passed, 1 failed,
exit 101, 449 filtered, 3.39 seconds excluding compilation. After a presented
same-composer click, the real key handler produced an unexpected request on
Enter. The fixture intercepted and discarded it before owner dispatch; no
provider was constructed and no conversation text was sent by that scenario.
Later cases behind each first failure are not claimed as reached in the red runs.

## Narrow correction

The [view](../../../src/bin/panel/assistant_view.rs) now clears preedit in
`focus_composer` only when leaving a model-settings field. Re-selecting the same
composer preserves both visible preedit and ownership of an oversized rejected
preedit. Clear-confirmation reset and geometry invalidation still occur.
Actual field transitions, focus loss, Commit/Disabled and explicit settings
replacement retain their existing cleanup paths.

Two CPU tests cover same-field preservation and model-field-to-composer cleanup.
The [native helper](../../../src/bin/panel/assistant_native_test.rs) uses actual
presented clicks, production IME handlers and key routing. It tests accepted
and rejected composition, verifies unchanged draft/history/proposal/status and
no constructed model runtime, then confirms that an IME Commit followed by a
held Enter repeat does not send. Its assertions and fixture were unchanged
between the native red and green runs.

The corrected private native test passed: 1 passed, 0 failed, 449 filtered,
exit 0, 4.59 seconds excluding compilation. It also retains the existing
synthetic HTTP, settings, cancellation and one-shot proposal checks. The private
profile uses Xvfb, D-Bus, fresh XDG directories and Mesa llvmpipe, confirmed in
the adapter log. No personal IBus service, native edit, tray or real model call
is started.

## Verification scope

The independent complete panel target ran with
`CARGO_BUILD_JOBS=2 cargo test --locked --offline --all-features --bin panel -- --test-threads=1`:
**420 passed, 0 failed, 30 existing explicit ignores, 0 filtered**, exit 0,
8.80 seconds excluding compilation. This includes both new CPU tests. The
opted-in private native test above is separate; neither result is a whole-project
or complete private-UI-gate run. The prior library run is not counted again.

Strict all-target/all-feature Clippy (`--locked --offline -- -D warnings`)
passed with exit 0 in 5.69 seconds. Formatting and whitespace checks passed.
Static guards passed 50 tensor, 52 documentation, 21 package-documentation and
11 offline-pack shipping tests. Documentation validation passed with 17 entries,
517 local links, 594 moved-page backlinks and 1,274 language-page links; all 300
packaged audit links resolved. Independent read-only review found no actionable
issue in the patch or its regressions.

The tensor now contains 253 evidence records and still 17 relations. A baseline
comparison confirms the original inventory, cells, evidence and semantics are
unchanged. No earlier result or score is rewritten to cover this correction.
Transient logs are in `/tmp/suzaku-assistant-refocus.sHU2Xs/`.

The registered source/test digest is
`77b9c96cb7b25373bd172c72e1100134a3f76cade7492b4f6c7860c868c7ec6e`.
This indexes the existing 631 registered files, not whole-repository bytes or
an artifact. Changed endpoint revisions remain null; older records keep their
own digests and results. No maturity scores, version, dependency, vocabulary,
installation, release, remote CI, Space page or automation are changed.

This is synthetic event-handler and software-rendering acceptance, not physical
keyboard, personal IBus, native Wayland, hardware-GPU or real-model acceptance.
In particular, occlusion/compositor event ordering was not validated by this
same-field regression and remains a separate boundary to investigate.
