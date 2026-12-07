# Assistant explicit settings-form replacement

Recorded 2026-12-07, source baseline
`90b15fd6f98d9b47d9669931c8c98601da2acf60`, version **0.11.1 / build 60**.
This uncommitted follow-up addresses relation R07 in the
[functional network](../../functional-network.md). It preserves the preceding
network recalibration and [R06 deadline correction](assistant-deadline-and-retry.md),
without treating their older results as acceptance of these changed bytes.

## Defect and correction

Ordinary configuration polling deliberately avoids replacing unapplied model
fields when the applied connection is unchanged. However, **Use input connection**
relied on that same synchronization path: copying an already-applied connection
reported success while leaving a different, unapplied model field visible.
Reload or Clear on an already-empty configuration had the same problem.

The view now distinguishes explicit form replacement from ordinary configuration
synchronization. Copy replaces the form with the validated applied input
connection. Reload and confirmed Clear immediately replace it with the disabled
default; a successful Load subsequently supplies the saved connection. These
explicit replacements work even when configuration equality would otherwise
make synchronization a no-op. Unchanged background polling still preserves edits.

Replacement retires model-field composition, clear confirmation and stale
presented/pressed targets. It preserves the separate unsent chat draft, including
active or rejected chat-owned composition. Existing consent, enablement,
single-flight storage and acknowledgment rules remain unchanged. Applying the
same connection does not create a model runtime or send a model request. Reload
and Clear retain their existing conversation/proposal retirement behavior.

Production changes are in the [view](../../../src/bin/panel/assistant_view.rs)
and [settings action owner](../../../src/bin/panel/assistant_window.rs).
The [private native test](../../../src/bin/panel/assistant_native_test.rs)
uses actual presented controls and production IME/pointer handlers, with a
synthetic input connection and a private configuration directory.

## Reproduction evidence

The new native fixture ran before the production correction and failed with
exit 101: 0 passed, 1 failed, 444 filtered. The exact failure was
`explicit identity copy must replace unapplied fields even when config is unchanged`.
The fixture copied connection A, edited the visible model to A-unapplied, copied
A again, and waited for the storage result. It still observed the unapplied
field. Cases after this first failure are not claimed as executed by the red run.

The private environment uses fresh XDG paths, D-Bus and Xvfb, with Mesa llvmpipe
explicitly selected and confirmed in adapter logs. It does not attach the user's
IBus, configuration, tray or native input target. Its existing conversation case
uses synthetic loopback HTTP, not a real model service.

## Verification record

After the correction, the unchanged native regression fixture passed in a new
private profile: 1 passed, 0 failed, 447 filtered, exit 0; 4.43 seconds excluding
compilation. It reached all new scenarios: same-identity copy replaces unapplied
fields, chat-owned composition survives copying, and default-to-default Reload
and confirmed Clear remove unapplied edits. Main editing state remains unchanged;
the configuration scenarios construct no model runtime.

Three new CPU tests cover all fields, scope/protocol, accepted and rejected
model-field preedit, chat-owned preedit, clear confirmation and stale press
invalidation. The existing ordinary-sync test now also verifies preservation of
unapplied field composition and the chat draft through equal-state, busy-only
and enablement-only synchronization. None of its prior assertions were removed.

An independent complete two-target run exited 0:

```sh
CARGO_BUILD_JOBS=2 cargo test --locked --offline --all-features --lib --bin panel -- --test-threads=1
```

It passed **1,364** tests: 946 library and 418 panel, with 0 failures, 32 existing
explicit ignores and 0 filtered tests. Execution took 72.41 and 12.27 seconds
respectively, excluding compilation. The opted-in native test above is separate;
neither result is a whole-repository or complete private-UI-gate claim.

Strict all-target/all-feature Clippy (`--locked --offline -- -D warnings`)
completed with exit 0 in 8.41 seconds. Formatting and diff-whitespace checks
passed. The registered-source digest was unchanged before and after verification.

Static guards passed 50 tensor, 52 documentation, 21 package-documentation and
11 offline-pack shipping tests. Documentation validation passed with 17 entries,
516 local links, 593 moved-page backlinks and 1,272 language-page links; all 300
packaged audit links resolve. Independent read-only review found no actionable
issue in the form-reset changes or regressions.

The tensor now has 252 scoped evidence records and still 17 relations. Original
inventory records, evidence, cells and semantics remain unchanged. Its registered
source/test union remains 631 files, with digest
`42559fc22b3b4100ad761c99f2af74b2721d335dc686316a5b3b425837cadf96`.
R07's changed UI producer revision is null; the unchanged store/worker remains
at the baseline revision. Older dated records keep their own digests and scope.

Logs and the original failure receipt are in
`/tmp/suzaku-assistant-form-reset.Eo2QH0/`.

No version change, commit, push, installation, release, Space write or recurring
automation is part of this work. No maturity score is raised. Synthetic handlers
and private software rendering do not establish physical-keyboard, personal
IBus, native Wayland, hardware-GPU, real-model, package or remote-CI acceptance.
