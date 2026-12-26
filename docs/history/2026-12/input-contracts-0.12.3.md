# Input ownership and feature evidence in 0.12.3

26 December 2026 · [Functional network](../../functional-network.md) · [Source](https://github.com/Team-silvortex/Suzaku-map/commit/e86b7bf4b7986e7532c371383406565eb0083e91) · [Build 72 checks](release-0.12.3.md)

## Which action can still change the text?

Consider a user who starts a Pinyin conversion, presses Enter and receives
a model answer before releasing the key. In ordinary Android AI typing,
the new answer missed the press. With an active spelling and no matching
visible short first choice, the keyboard keeps the spelling. If the user
has switched fields, the old press has no authority over the new editor.

| Question | Owner and record | What would disprove the expected behavior? |
| --- | --- | --- |
| Is this still the same field? | R18 and F76, [field and restart checks](lese-keyboard-settings.md#android-checks) | A retiring page edits the next field just because the spelling matches. |
| Did the owner allow dispatch? | R22 and R24, [service and source selection](../../../android/smart-mode.md) | Saving a key sends text, or switching back to AI replays an old spelling. |
| Which answer was selectable? | R25 and F82, [everyday typing](android-everyday-input.md) | A clipped or newly arrived first choice wins on release. |
| What does choosing an ending change? | R26 and R27, [continuations](../../../android/typing.md#compare-long-continuations) and [Write](../../../android/smart-mode.md#write-a-longer-draft) | Previous sends another request, or Use in Write touches the receiving field before Insert. |
| Can a proposed change execute? | R30 and R31, [review on the phone](lese-keyboard-settings.md) and [Linux preview](../../development/leselang-integration.md) | A correction leaves the old Apply button live, or a CLI preview changes a device. |
| Is desktop selection still active? | R32 and R33, [focus return](assistant-window-handoff.md) and [long input](long-completion-0.11.9.md) | A digit silently selects an updated card after a detour through another window. |

In the source checkout, `python3 scripts/functional-tensor.py --trace F81`
shows both the keyboard source choice and the model call. Trace `R24` to
isolate the request contract. It cites R18 and R22 as prerequisites.
A relation query returns only its own evidence. This prevents a research
edge from borrowing a score through a shared feature or parent.

## What changed in the index

The [first schema v2 review](functional-network-recalibration.md) separated
contract edges from feature decomposition. This review keeps that schema.
The repository owns the detailed index. The design book describes the
user experience and the decisions still open.

| Inventory | Before this review | After |
| --- | ---: | ---: |
| Architecture domains | 10 | 10 |
| Features | 75 | 90 |
| Implementation slices | 57 | 75 |
| Populated associations | 87 | 105 |
| Maturity coordinates | 348 | 420 |
| Evidence records | 281 | 310 |
| Contract relations | 17 | 37 |

F56 remains the platform inventory. The earlier umbrella alone held
199 paths and 44 test entries. The new slices reuse the relevant files
so a field, key, model, settings or delivery question has a smaller scope.
F79 and F80 distinguish Ubuntu and Android. F81 distinguishes the Android
source switch from the provider call. The original 87 cells and 281
evidence records remain unchanged.

- **I3** requires a real route from entry through result and rejection
  within the stated scope. **I2** marks a partial boundary such as a
  receiver-controlled image, optional switching, speech or device pairing.
- **T3** identifies a relevant recorded automated run, with the original
  environment and limits. Both pairing views stay at **T2**. Isolated
  fixtures leave the full exchange between devices open.
- All new **V** entries are unknown. **O1** points to usage and build
  instructions. A working source path, an emulator and a published Linux
  asset answer separate questions.

The endpoint revision for current Suzaku code is
`e86b7bf4b7986e7532c371383406565eb0083e91`. The earlier R01–R15 and R17
entries used an older baseline or an unknown local revision. Pinning the
reviewed code changes neither the date nor the scope of an earlier run.
External Lese and platform pins stay at their recorded revisions. R16 and
R34 keep their exact historical release revisions. R36 and R37 have no
implementation pins.

## Asynchronous work and editor ownership

The six questions below apply the proposed lifecycle review to Suzaku.
They do not add a runtime interface or a maturity axis. L asks which work
is still eligible, E whether execution has ended, R when a resource can
be reused, C who can accept the result, S what effects may have escaped
and I which surface owns the next input.

| Boundary | L and I | E and R | C and S |
| --- | --- | --- | --- |
| R06, desktop assistant | Session and recipient must match. Only the focused composer owns input. | A deadline can fire with no reply. Drain the worker before reusing its slot. | The session may accept one reply. No text grant follows. A remote charge may already exist. |
| R07, desktop configuration | The pending operation owns the receipt. A later form edit stays with the user. | A window closing does not prove the storage worker stopped. Observe its completion. | A save receipt governs stored bytes. Replacing a form or cancelling a view cannot roll back a write. |
| R09, native edit | Recheck connection, target, revision and one-use grant. The native host owns preedit. | Queue admission and an actual reply are different. Retire stale operations and reconcile busy state. | Only the matching typed receipt confirms that operation. A missing receipt leaves external effects uncertain. Do not replay it. |
| R18–R20, editor and keys | Current field, generation, page and pointer series own the gesture. | No model call is needed. Retire held keys and references to a replaced surface. | The live editor accepts a replacement once. Switching keyboards is controlled by Android. |
| R24–R25, AI typing | Match task approval, source, field and spelling. The press fixes the eligible choice. | A timeout or stop revokes eligibility. The worker slot remains occupied until the completion path drains it. | Only a matching result can appear. The provider may have processed a cancelled call. |
| R26–R27, wheel and Write | Branch, original editor and context selection must match. The workspace owns its history. | Previous uses memory. Paid continuation follows R24. Closing a branch invalidates its controls. | Use changes the workspace. Insert requests one write. Saving and sending belong to the receiving app. |
| R28–R29, assistant and stickers | A turn or preview belongs to the original editor. The user selects the representation. | Speech and chat have separate lifetimes. Remote speech processing and recipient completion can remain unknown. | A transcript cannot grant an edit. A receiving app may act immediately on accepted content. No automatic text retry. |
| R30–R31, preference review | Only the current card and unmodified device revision can apply. The worker owns only a temporary revision. | A correction retires the old controls. A CLI run requires its terminal report, both EOFs and actual exit. | One local edit and a matching readback establish an applied group. Power-loss durability remains unverified. A CLI preview persists nothing. |

The desktop examples retain the [blocked worker](assistant-deadline-and-retry.md),
[composer refocus](assistant-composer-refocus.md), [explicit form reset](assistant-explicit-form-reset.md)
and [native receipt](assistant-editing-and-receipts.md) failure cases.
For Android, see [the single-flight unit cases](../../../android/app/src/test/java/dev/suzaku/android/ime/AssistantFlightTest.kt)
and [device review checks](lese-keyboard-settings.md#stale-work-and-recovery).

## Build and evidence boundaries

The [Linux Alpha receipt](../../releases/0.12.0.md#publication-receipt-2026-12-21)
binds R34 to `b3cdd1eec03988772aaab3fbbb14071a406c2b1f`, run 50738199319,
accepted artifact 17412896928 and four public files. R16 still identifies
[0.11.0](../../releases/0.11.0.md), the rollback example. Neither record
transfers to a later source commit.

R35 records [run 51925144397, attempt 1](https://github.com/Team-silvortex/Suzaku-map/actions/runs/51925144397)
on the 0.12.3 source. Linux, application workflows, package installation,
Windows, formatting and the repository scan succeeded. The
[macOS job](https://github.com/Team-silvortex/Suzaku-map/actions/runs/51925144397/job/160541354548)
was cancelled with no allocated runner and no build steps. The
[aggregate](https://github.com/Team-silvortex/Suzaku-map/actions/runs/51925144397/job/160551587766)
failed its required-job check with `desktop-check` reported as `abandoned`.
The workflow skipped accepted upload. The macOS compile outcome is unknown.
The failure remains recorded without a rerun.

### Android build 72

The [emulator runner](../../../scripts/android-emulator.py) installs the
Debug app and its test APK from the Gradle output directory. The saved
release preparation digests match the following read-only inspections.
The three app manifests report 0.12.3 / 72. The test APK has no independent
version. Signature and ZIP checks passed for all four files.

| Local build | SHA-256 | Scope |
| --- | --- | --- |
| Debug | `2cad7251497192b15a0d771f588c93a13c74d85fab0b3527e3cc3182a71ae174` | Emulator keyboard |
| Debug AndroidTest | `dcbe4f855514ecf854fa796321e1b919edf0d411d4dc7e9eb0f94d4ddb61cb4d` | Instrumentation |
| Online | `8020a0fc0812293051436e3029a01c1a3eeb4f357c7621ac4fd1c17adf41b7cc` | Personal trial, Internet declared |
| Preview | `c2af25eced5efe316e0095e50f94f2f756dd4074805861f99585abdeda3be10a` | Personal trial, no Internet permission |

The retained preparation copies with the same app filenames still identify
build 71. The paths and digests above disambiguate them. Each build 72 app
variant has the same 158 JVM cases in its saved results. The earlier
[emulator runs](release-0.12.3.md#emulator-checks) passed 110 cases on
Android 10 and 109 on Android 15. The latter skipped the opt-in theme case.
Only the Debug pair carries emulator installation evidence here.

The [Redmi K50 check](android-everyday-input.md#local-input-on-a-redmi-k50)
used build 71 in a local practice field. The [eight settings requests](lese-keyboard-settings.md#synthetic-model-checks)
used synthetic text on a workstation. None establishes live model performance
on build 72, a physical voice turn or daily use. This review adds no X or F
binding.

### LeseLang 0.5.0

The checked build 72 CLI reported 43 unique names across the local,
native, desktop settings and keyboard targets (27, 29, 5 and 7 respectively).
The read catalogs contain 10, 8, 2 and 1 tasks, each requiring `suzaku.read`.
The CLI can invoke the 13 non-native reads with an approved worker.
The 8 native entries are discoverable only from the CLI.

Desktop Assistant offers 33 proposals. The keyboard assistant offers 13,
including six in common, six keyboard preferences and the phone-only
`suzaku.completion.tune` outside the worker catalog. The app settings view
offers the six preferences. The [isolated example](../../../examples/leselang/keyboard.lese)
recorded two ordered proposals, final revision 2, `device_attached=false`
and `persisted=false`. A phone card can instead apply two to five distinct
preference slots in one reviewed edit.

## Decisions still open

R36 and R37 follow the [language pack and AI Tune proposal](../../development/lexicons.md#language-packs-and-ai-tune-product-direction).
Both carry design evidence only.

- **R36, local language packs and AI Tune.** Offer a broad base for a
  language, with optional topics. Learning would start off and require a
  separate choice for each language. Exclude private fields, raw drafts
  and rejected suggestions. The user would choose a new
  personal pack or review changes against an existing revision. Refusal,
  unaccepted output or a stale base must leave the previous pack intact.
  Test rollback before allowing an update. The current ranking cache only
  changes the order of existing choices.
- **R37, optional exchange.** An installation or a learning decision cannot
  authorize publication. A future catalog would need a separate export
  review, distribution rights, version and compatibility checks, withdrawal
  and recovery. Test that an incompatible package cannot replace a working
  one. This route must also work without personal learning.

## Reproducing the calibration

The starting working tree incorporated the [documentation reorganization](documentation-by-audience.md).
Its parent was `e86b7bf4b7986e7532c371383406565eb0083e91`, with `dirty=true`
and source digest `98a0bb7deec0a23f9b8eb233c99e8929201c7561369c2d293124869924b9171e`.
The prior note is preserved here.

> Documentation navigation and language coverage checks on the 0.12.3 source commit e86b7bf. See docs/history/2026-12/documentation-by-audience.md for the previous snapshot and verification scope. Feature scores, relationships and runtime evidence are unchanged.

The tensor digest covers unique implementation and test paths. The query
tool and its tests participate in that digest. The 206 distinct code and
test paths in the current implementation contracts and new slices matched
the parent source. Historical release receipts and the two design proposals
are evaluated separately.

```sh
python3 scripts/functional-tensor.py --check
python3 scripts/test-functional-tensor.py
python3 scripts/functional-tensor.py --trace F81
python3 scripts/functional-tensor.py --trace R30
python3 scripts/functional-tensor.py --trace R36
```

The first index check also counted repeated citations in the history table.
Scoping the check to the two lookup sections preserved the original
citations. The final checks passed both in the working tree and in an
export without build caches or Git metadata.

| Check | Result in each copy |
| --- | --- |
| Feature inventory and trace behavior | 60 passed |
| Documentation and package layout | 64 and 25 passed |
| Offline pack shipping and CI release graph | 11 and 22 passed |
| Staged Linux guides | 304 files in the tar layout and 299 in the Debian layout |

The export also resolved all 90 feature and 37 relation queries, compared
their direct evidence and prerequisites, and expanded 420 maturity
coordinates. The digest of the 1,023 registered paths for this review was
`650321412894ad71947338e9d266d064d6960bb6391f6d22219d4bf93e33c289`.
The APK inspection and CLI reads used existing outputs. No publication,
device change or new model request was part of this review.
