# History and audits

English source · [简体中文参考](../zh-CN/history/README.md)

Each record describes the build and environment that were tested. Use
[documentation](../README.md) for current instructions and [releases](../releases/README.md)
for publication receipts. Earlier sources retain their original language.
Write new records in English.

[By feature](#development-records) · [By version](#version-checks) · [Early investigations](#issue-investigations) · [Frozen sources](#immutable-pre-reorganization-sources)

## Development records

| Area | Investigations and measurements |
| --- | --- |
| Model and keyboard | [Nine local requests, Pinyin corrections and wheel previews](2026-12/android-typing-replay.md) |
| Hybrid typing | [Mobile choices, desktop alternatives and replay in Android and IBus](2026-12/android-hybrid.md) |
| Android editing | [Keeping the right spelling after a restart](2026-12/android-composition.md) · [Which profiles run](2026-12/android-composition.md#catching-a-broken-test-plan-before-a-guest-starts) |
| Android dictation | [Reviewing the last line and returning to the original spelling](2026-12/keyboard-readback.md) · [Hybrid with a pause](2026-12/keyboard-readback.md#one-reading-or-two) |
| Reading and editing | [Control visibility, partial edits and scope of the next round](2026-12/reading-and-resuming.md) · [Reflow, rapid return and delayed editor reports](2026-12/in-flight-edits.md) |
| Android suggestions | [Expanded choices, Pinyin steps and immediate undo](2026-12/android-expanded-candidates.md) |
| Android | [Keyboard modules and test groups](2026-12/android-iteration.md) · [Keyboard touch and recovery](2026-12/android-ergonomics.md) · [K50 live input and local initials](2026-12/android-live-input.md) · [Assistant entry and dictation on the K50](2026-12/android-voice-entry.md) · [First use and rotation](2026-12/android-trials.md) · [Everyday typing](2026-12/android-everyday-input.md) · [Spoken and typed settings](2026-12/lese-keyboard-settings.md) |
| Desktop input | [Window and input measurements](2026-12/input-performance-0.11.6.md) · [GTK3 and IBus latency](2026-12/candidate-latency-0.11.7.md) · [F6 and draft handoff](2026-12/assistant-window-handoff.md) |
| Assistant setup | [Task contract](2026-12/assistant-task-contract.md) · [Model window](2026-12/assistant-model-window.md) · [Persistence](2026-12/assistant-persistence.md) · [Storage recovery](2026-12/assistant-storage-recovery.md) |
| Assistant editing | [Same-field focus](2026-12/assistant-composer-refocus.md) · [Composition during settings changes](2026-12/assistant-composition-ownership.md) · [Form replacement](2026-12/assistant-explicit-form-reset.md) |
| Assistant operations | [Operation review](2026-12/assistant-operation-preparation.md) · [Editing and receipts](2026-12/assistant-editing-and-receipts.md) · [Timeouts and retries](2026-12/assistant-deadline-and-retry.md) |
| Assistant choices | [Candidate availability](2026-12/assistant-candidate-busy.md) · [Languages, pages and translation](2026-12/assistant-language-pages-translation.md) |
| Model setup | [API configuration](2026-11/model-api-configuration.md) · [Fixed drafts and timing](2026-12/cloud-completion-0.11.8.md) · [Adoption and GTK3 replay](2026-12/cloud-adoption-0.11.8.md) |
| Sentence completion | [Continuation](2026-12/prediction-sentence-continuation.md) · [IBus and panel dispatch](2026-12/panel-prediction-ownership-0.11.8.md) · [Long sentences](2026-12/long-completion-0.11.9.md) |
| LeseLang compatibility | [Upstream refresh](2026-12/leselang-upstream-refresh.md) · [0.3.7 highlighted choices](2026-12/leselang-037-highlighted-candidate.md) · [0.5.0 worker and schema](2026-12/leselang-050.md) · [0.5.1 worker comparison](2026-12/leselang-051.md) · [0.5.2 scalar worker comparison](2026-12/leselang-052.md) |
| LeseLang operations | [Candidate metadata](2026-12/leselang-candidate-metadata.md) · [Revision checks](2026-12/leselang-revision-fenced-reads.md) · [Undo and review](2026-12/leselang-undo-adoption.md) · [Completion settings](2026-12/leselang-completion-settings.md) |
| LeseLang feedback | [Named inputs](2026-12/leselang-consumer-feedback.md) · [Discovery](2026-12/leselang-consumer-feedback-2026-12-07.md) · [Task limits](2026-12/leselang-consumer-feedback-2026-12-13.md) |
| Interface | [Localization](2026-10/interface-localization.md) · [Diagnostics](2026-10/interface-diagnostics.md) · [Settings and floating button](2026-10/feedback-usability.md) · [Read-only reports](2026-10/report-details.md) |
| Architecture | [0.12.3 input contracts and evidence](2026-12/input-contracts-0.12.3.md) · [HTTP and IPC](2026-11/architecture-boundaries.md) · [Feature map](2026-12/functional-network-recalibration.md) · [Admission and disk use](2026-12/architecture-and-disk.md) · [Test and UI organization](2026-12/project-maintenance.md) |
| Documentation | [Reader guides and language coverage](2026-12/documentation-by-audience.md) · [October migration](2026-10/documentation-reorganization.md) · [Earlier validation matrix](2026-12/contributing-before-english-default.md) · [English source guides](2026-12/documentation-english-default.md) |

## Version checks

Each entry describes the checks for that version. Use the
[release index](../releases/README.md) to find published downloads.

| Record | Scope |
| --- | --- |
| [0.12.6 source preparation](2026-12/release-0.12.6.md) | Partial Pinyin choices, Hybrid suggestions, desktop candidate lists and LeseLang 0.5.2 |
| [0.12.5 source preparation](2026-12/release-0.12.5.md) | Android keyboard recovery, touch typing, local Pinyin corrections and candidate previews |
| [0.12.4 source preparation](2026-12/release-0.12.4.md) | Android typing and dictation, local Pinyin initials, LeseLang 0.5.1 and the documentation index |
| [0.12.3 source preparation](2026-12/release-0.12.3.md) | Android candidate sources, Lese keyboard settings, assistant history and regression coverage |
| [0.12.2 source preparation](2026-12/release-0.12.2.md) | Smart completion, spoken revisions, local conversion and sticker delivery on Android |
| [0.12.1 source preparation](2026-12/release-0.12.1.md) | Android keyboard switching, Assistant, credentials and desktop checks |
| [0.12.0 preparation and publication](2026-12/release-0.12.0.md) | Sentence choices, Assistant handoff, LeseLang 0.5.0 and Linux verification |
| [0.11.9 source preparation](2026-12/release-0.11.9.md) | Automatic timing, model suggestions, undo and Linux input verification |
| [0.11.8 source preparation](2026-12/release-0.11.8.md) | Candidate actions, Android keyboard, Linux input and version checks |
| [0.11.7 source preparation](2026-12/release-0.11.7.md) | Provider handoff, native input, rendering and source checks |
| [0.11.6 source preparation](2026-12/release-0.11.6.md) | Guardian themes, selection and undo |
| [0.11.5 source preparation](2026-12/release-0.11.5.md) | Shortcut timing and the Linux CI investigation |
| [0.11.4 source preparation](2026-12/release-0.11.4.md) | Editing, write receipts and disk use |
| [0.11.3 source preparation](2026-12/release-0.11.3.md) | Sentence continuation and candidate review |
| [0.11.2 source preparation](2026-12/release-0.11.2.md) | Assistant interaction and the functional contract index |
| [0.11.1 source preparation](2026-12/release-0.11.1.md) | Assistant reliability and Lese compatibility |
| [0.11.0 preparation](2026-12/release-0.11.0.md) | Independent assistant, saved configuration and version-specific acceptance boundaries |
| [0.10.8 source release](2026-12/release-0.10.8.md) | Native operations, platform preview, English-default guides and source-only validation |
| [0.10.7 source release](2026-12/release-0.10.7.md) | Regression scope before and after the version change |
| [0.10.6 acceptance and publication](2026-11/release-0.10.6.md) | November preparation, interruption, exact remote acceptance and publication readback |
| [0.10.5 source release](2026-11/release-0.10.5.md) | Panel reliability and retained failures |
| [0.10.4 source release](2026-11/release-0.10.4.md) | Input reliability and independent acceptance boundaries |
| [0.10.3 source release](2026-11/release-0.10.3.md) | Source-only version preparation and local checks |
| [0.10.2 acceptance and publication](2026-11/release-0.10.2.md) | Version-specific validation and release status |
| [0.10.1 preparation](2026-11/release-0.10.1.md) | Original failures and independently verified scope |

## Immutable pre-reorganization sources

The 2026-10-28 reorganization archived six entry points from commit
`e3ce76e1620fd52ece28d2fe88dedd2bee0e1938`. Original claims, dates, failures
and counts remain intact. For test paths that subsequently moved, use
[the current fixture index](../../tests/README.md#paths-in-the-october-archive).

- [Project overview](2026-10/pre-reorganization/project-readme.md)
- [Development log](2026-10/pre-reorganization/development.md)
- [Lexicon expansion log](2026-10/pre-reorganization/lexicons.md)
- [Functional network](2026-10/pre-reorganization/functional-network.md)
- [Graph](2026-10/pre-reorganization/functional-network.mmd) and [tensor](2026-10/pre-reorganization/functional-tensor.json)
- [Source hashes and reversible relocation ledger](2026-10/pre-reorganization/manifest.json)

Historical evidence points to these snapshots rather than shortened current guides.
“Current,” “uncommitted” and “pending” refer to their original record.
Do not combine partial retries or different processes into a full passing run.
Temporary directories may disappear; later success does not erase an earlier failure.

## Issue investigations

Numbers identify the original September 2026 investigation rounds. These
records keep their flat addresses for published links and offline packages.

| Area | Investigation round |
| --- | --- |
| Overview | [1 Workflow audit](../bug-audit-2026-09-13.md) · [8 Startup and retry](../bug-audit-lifecycle-2026-09-13.md) · [9 Waking the panel](../bug-audit-wakeup-2026-09-13.md) |
| Tools | [2 Insertion](../bug-audit-tools-2026-09-13.md) · [10 Adoption gestures](../bug-audit-tool-gestures-2026-09-23.md) · [11 Translation cancellation](../bug-audit-translation-2026-09-23.md) · [12 Continuing after insertion](../bug-audit-insertion-followup-2026-09-23.md) |
| Preferences and data | [3 Confirmation](../bug-audit-settings-2026-09-13.md) · [4 Backup and locks](../bug-audit-data-2026-09-13.md) · [15 Unchanged settings](../bug-audit-noop-controls-2026-09-23.md) · [48 Saving during input](../bug-audit-settings-io-2026-09-27.md) |
| Candidate selection | [7 Adoption and undo](../bug-audit-completion-2026-09-13.md) · [13 Native actions](../bug-audit-native-actions-2026-09-23.md) · [14 Literal text](../bug-audit-literal-selection-2026-09-23.md) · [28 Numbered clicks](../bug-audit-ordinal-click-2026-09-23.md) |
| Target and ownership | [16 Engine teardown](../bug-audit-engine-destruction-2026-09-23.md) · [18 Field types](../bug-audit-content-type-2026-09-23.md) · [19 Language changes](../bug-audit-language-target-2026-09-23.md) · [20 In-flight cancellation](../bug-audit-cancel-target-2026-09-23.md) |
| Commit and context | [17 Consecutive commits](../bug-audit-commit-context-2026-09-23.md) · [21 External targets](../bug-audit-commit-target-2026-09-23.md) · [22 Draft limits](../bug-audit-draft-limits-2026-09-23.md) |
| Applications | [23 GTK preedit](../bug-audit-gtk-apps-2026-09-23.md) · [24 Browsers and Qt](../bug-audit-cross-apps-2026-09-23.md) · [25 Cross-app fixes](../bug-audit-cross-app-fixes-2026-09-23.md) · [40 GTK save](../bug-audit-editor-save-2026-09-24.md) |
| Focus and keys | [26 Native popup](../bug-audit-native-popup-2026-09-23.md) · [27 Editor lifetime](../bug-audit-app-lifecycle-2026-09-23.md) · [32 Physical layouts](../bug-audit-keyboard-layouts-2026-09-24.md) · [38 Repeated shortcuts](../bug-audit-shortcut-repeat-2026-09-24.md) · [39 Focus and key release](../bug-audit-shortcut-focus-2026-09-24.md) |
| Recovery | [29 IBus restart](../bug-audit-bus-restart-2026-09-24.md) · [30 Service recovery](../bug-audit-service-recovery-2026-09-24.md) · [31 Source restoration](../bug-audit-engine-recovery-2026-09-24.md) |
| Models | [6 Configuration](../bug-audit-model-2026-09-13.md) · [33 Browsers and local models](../bug-audit-browser-model-2026-09-24.md) · [34 Latency](../bug-audit-model-latency-2026-09-24.md) · [35 Cancellation](../bug-audit-model-cancellation-2026-09-24.md) · [49 Preference merging](../bug-audit-preference-model-2026-09-27.md) |
| English and Chinese | [36 Bilingual input](../bug-audit-bilingual-core-2026-09-24.md) · [41 Next words](../bug-audit-english-next-word-2026-09-24.md) · [51 English context](../bug-audit-english-context-2026-09-28.md) |
| Pinyin | [37 Literal boundaries](../bug-audit-chinese-literal-boundaries-2026-09-24.md) · [42 Tones and punctuation](../bug-audit-pinyin-tone-punctuation-2026-09-24.md) · [43 Prefix spacing](../bug-audit-model-prefix-spacing-2026-09-25.md) · [44 Long drafts](../bug-audit-long-pinyin-continuation-2026-09-25.md) |
| Continuation | [45 Local tail window](../bug-audit-long-draft-window-2026-09-25.md) · [46 After a choice](../bug-audit-adopted-continuation-2026-09-27.md) · [47 Shorter drafts](../bug-audit-continuation-threshold-2026-09-27.md) · [50 Sentence progress](../bug-audit-sentence-progress-2026-09-27.md) |
| Distribution | [5 Packaging and registration](../bug-audit-packaging-2026-09-13.md) |

Related field checks cover [ergonomics](../ergonomics-audit-2026-09-25.md),
[0.7.0 activation in CI](../ci-activation-followup-2026-09-27.md) and
local installs of [0.7.0](../install-audit-0.7.0-2026-09-27.md) and
[0.8.6](../install-audit-0.8.6-2026-10-11.md).

Put new records in a dated directory and link them here and from the
relevant feature. Keep detailed logs in one place.
