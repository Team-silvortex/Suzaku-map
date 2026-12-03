# LeseLang candidate metadata coverage

Recorded 2026-12-03 on the working tree based on
`6877427c7fe3a9d2da3b95fb874817efddba0fe7` (0.10.8/build58).
This is scoped development evidence, not a new release or personal installation
acceptance. The [integration guide](../../development/leselang-integration.md)
owns current behavior.

## Added coverage and retained boundaries

The shared typed registry has 24 operations. The isolated and native targets each
expose 21, retaining their different three-operation subsets. The three additions
are indexed `suzaku.candidates.kind`, `.source`, and `.weight` reads. They require
only `suzaku.read`; their sole parameter is a canonical zero-based integer index.
They neither edit nor advance the draft revision. Empty or out-of-range indices
fail explicitly. Native reads use the current validated frame, without IPC.

The deterministic local assistant adds `/revision`, `/count`, `/selected`, `/mode`,
`/kind N`, `/source N`, and `/weight N`. Indexed commands retain the existing
canonical one-based UI range 1–32. Each proposal still needs its own presented,
single-use grant; reads carry no revision argument, while grants remain bound to
the observed target and revision. The original six quick buttons are unchanged.

Metadata preserves `unknown` types and actual local/model sources rather than
classifying text or reading decorated labels. Weight is the owner's existing
rounded, clamped ranking value from 0 to 100, not probability or a cross-target
normalization. Synthetic model-source frames are not real-model acceptance.
Separate native reads do not promise an atomic snapshot across owner updates.

All four declaration fields and the order of each target's original eighteen
operations are frozen. SHA256 of their canonical JSON arrays, captured before
implementation, remains:

| Target | Original declaration prefix SHA256 |
| --- | --- |
| Isolated | `41c407714d2a629a5f1dbd37aa1c301c3709f3c64f911fe0fb443e5bb4a61e37` |
| Native | `487abbd5e9c7d83e3308c36cdec6f469152b286cf147a2df21890b9f16197f08` |

Native language switching remains unavailable: its existing owner path can
persist settings and change context, unlike the current same-context edit
receipt. This work does not weaken that receipt, infer rendered pagination from
engine indices, or add settings, packs, cloud control, model planning, native CLI
scripts, system commits, or computer control.

## Failures retained before passing verification

The new semantic tests were run against the old implementation first. The
metadata-filtered library run passed five cases and failed seven; the matching
panel command case failed. A separate assistant run passed 53, failed four and
explicitly ignored one private-window case. These groups overlap and must not be
summed as independent coverage.

Official-worker interoperability kept all original 26 methods passing. The six
new methods failed, producing 30 failure entries because of subtests; these were
not 30 separate methods. New expectations remained unchanged after implementing
the operations. Discovery counts changed only for the three additive entries.

The first post-implementation focused library run passed 73 and failed ten
private-socket fixtures with sandbox `Operation not permitted`. The initial
broader run then found a wrong module import in the newly extended GPU fixture.
The import was corrected, and the complete affected-target run was restarted
with private socket support. No runtime assertion, deadline, grant, or receipt
check was relaxed; partial results were not assembled into a passing total.

## Independent passing runs

All Rust commands used Rust 1.95.0, the locked offline dependencies, serial tests,
and at most two Cargo build jobs. The complete all-feature affected-target run
finished with actual exit 0:

| Target | Passed | Failed | Explicitly ignored | Filtered |
| --- | --- | --- | --- | --- |
| Library | 834 | 0 | 2 | 0 |
| Panel | 375 | 0 | 29 | 0 |
| CLI | 38 | 0 | 0 | 0 |
| Controlled worker fixtures | 7 | 0 | 0 | 0 |

These four selected targets total 1,254 passes and 31 explicit ignores, not a
whole-repository regression. Strict all-target/all-feature Clippy with
`-D warnings` independently passed (43.36 seconds).

The separately built all-feature CLI passed the complete 32-method official
worker interoperability suite. The evaluator stayed pinned to LeseLang commit
`1122a926b1aa80973dc526dc17180d39ff1fa577`; its selected binary SHA256 was
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.
This tests the real compiler/evaluator and isolated host, not native attachment
or a model. The original controlled worker fixtures remain separate evidence.

The independent complete private UI gate passed all 25 cases (24 panel fixtures
and one startup/single-instance fixture), with actual exit 0 in 119.51 seconds.
The extended assistant case rendered real GPU windows and exercised production
`PanelApp` event routing. A presented grant read the synthetic draft, then seven
separate presented grants read revision, count, selection, mode and metadata.
Results reached the assistant conversation; the authoritative frame and main
editing state stayed unchanged. This is not pixel-level acceptance of result
text, physical-keyboard testing, or real application focus. No `J` edit or model
call was sent. The ordinary panel ignores above do not count as UI passes.

The GPU-free build independently passed all 83 Lese library tests (700 unrelated
library tests filtered), all 38 CLI tests, all seven controlled worker fixtures,
and the complete 32-method official-worker suite. Strict GPU-free all-target
Clippy with `-D warnings` passed in 34.93 seconds. This library run was focused,
not a complete headless-library regression.

The final test-only change aligned the conversation observer's compile guard
with its sole Linux fixture, avoiding a new unused helper on other desktops.
It changed no Linux runtime implementation or test expectation. Afterwards,
the complete assistant-filtered panel group passed 57 with one explicit ignore
and 346 unrelated cases filtered; strict all-target/all-feature Clippy passed
again (5.53 seconds). A fresh private assistant fixture separately passed with
the original 90-second deadline, including all eight one-shot reads.

Documentation, package-documentation and tensor fixture suites independently
passed 52, 21 and 34 tests. Read-only navigation, source-tree package audit links,
formatting and tensor checks passed. The package-link checker initially received
no required root argument and returned usage; an independent invocation with
the source root passed 300 links. This is not a newly built installation package.
All 218 old evidence objects and all 80 maturity vectors/limits remain intact;
only the Lese cell adds this record, without raising scores. Current English
guidance and this dated record remain separate from old release evidence.

Command receipts and logs are under `/tmp/suzaku-lese-metadata.cHgHZt/` and may
disappear. No personal input services, user configuration, platform accounts,
credentials or real-model requests were used. No install, commit, push, tag,
Release or scheduled task was created by this iteration.
