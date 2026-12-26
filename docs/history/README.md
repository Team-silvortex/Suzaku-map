# History and audits

English source · [简体中文参考](../zh-CN/history/README.md)

These records preserve investigations and evidence at the time they were written,
not current installation instructions. Use [documentation](../README.md) for maintained
guides and [releases](../releases/README.md) for version changes and publication receipts.
Historical sources retain their original language; new records are written in English.

## Development records

| Record | Scope |
| --- | --- |
| [2026-10 documentation reorganization](2026-10/documentation-reorganization.md) | Original migration and verification boundaries |
| [Interface localization](2026-10/interface-localization.md) | Candidate labels, model notices and tool headers |
| [Interface diagnostics](2026-10/interface-diagnostics.md) | Activation, restoration, preferences and data actions |
| [Feedback usability](2026-10/feedback-usability.md) | Settings/orb feedback, text sizes and layout |
| [Read-only report details](2026-10/report-details.md) | Paging, closing gestures and retained settings state |
| [0.10.1 preparation](2026-11/release-0.10.1.md) | Original failures and independently verified scope |
| [Model API configuration](2026-11/model-api-configuration.md) | Configuration, explicit real-model observations and narrow fixes |
| [0.10.2 acceptance and publication](2026-11/release-0.10.2.md) | Version-specific validation and release status |
| [Architecture boundaries](2026-11/architecture-boundaries.md) | Local HTTP, settings synchronization and compatibility invariants |
| [0.10.3 source release](2026-11/release-0.10.3.md) | Source-only version preparation and local checks |
| [0.10.4 source release](2026-11/release-0.10.4.md) | Input reliability and independent acceptance boundaries |
| [0.10.5 source release](2026-11/release-0.10.5.md) | Panel reliability and retained failures |
| [0.10.6 acceptance and publication](2026-11/release-0.10.6.md) | November preparation, interruption, exact remote acceptance and publication readback |
| [0.10.7 source release](2026-12/release-0.10.7.md) | Pre-version regression versus targeted post-version checks; no binary publication |
| [0.10.8 source release](2026-12/release-0.10.8.md) | Native operations, platform preview, English-default guides and source-only validation |
| [0.11.0 preparation](2026-12/release-0.11.0.md) | Independent assistant, saved configuration and version-specific acceptance boundaries |
| [LeseLang candidate metadata](2026-12/leselang-candidate-metadata.md) | Indexed typed reads, local assistant commands and independently scoped checks |
| [LeseLang consumer feedback](2026-12/leselang-consumer-feedback.md) | Reusable named task inputs, official-worker checks and scoped upstream feedback |
| [LeseLang discovery feedback, 7 December](2026-12/leselang-consumer-feedback-2026-12-07.md) | Admission vectors, upgrade checks and diagnostic requests |
| [LeseLang task limits, 13 December](2026-12/leselang-consumer-feedback-2026-12-13.md) | Five-row review, typed helpers and a standalone worker reproduction |
| [Local input and window measurements](2026-12/input-performance-0.11.6.md) | Seven rounds of measurements and regression checks on the 0.11.6-based tree |
| [0.11.7 source preparation](2026-12/release-0.11.7.md) | Provider handoff, native input, rendering and source checks |
| [Candidate window latency](2026-12/candidate-latency-0.11.7.md) | Paired GTK3 and IBus measurements for single edits, typing bursts and rapid deletion |
| [Assistant and candidate windows](2026-12/assistant-window-handoff.md) | F6, visible proposals, IBus candidate stacking, one-shot reads and draft restoration |
| [LeseLang 0.5.0](2026-12/leselang-050.md) | Worker build, upstream schema, read tasks, compiler diagnostics and Linux transport checks |
| [Long sentence completion](2026-12/long-completion-0.11.9.md) | Six synthetic OpenAI requests on the 0.11.9 baseline and working tree, plus offline checks of the visible choices and exact text |
| [0.12.2 source preparation](2026-12/release-0.12.2.md) | Smart completion, spoken revisions, local conversion and sticker delivery on Android |
| [0.12.1 source preparation](2026-12/release-0.12.1.md) | Android keyboard switching, Assistant, credentials and desktop checks |
| [0.12.0 preparation and publication](2026-12/release-0.12.0.md) | Sentence choices, Assistant handoff, LeseLang 0.5.0 and Linux verification |
| [0.11.9 source preparation](2026-12/release-0.11.9.md) | Automatic timing, model suggestions, undo and Linux input verification |
| [0.11.8 source preparation](2026-12/release-0.11.8.md) | Candidate actions, Android keyboard, Linux input and version checks |
| [Model suggestions in IBus and the independent panel](2026-12/panel-prediction-ownership-0.11.8.md) | Four OpenAI requests, duplicate dispatch, keyboard focus and editing during slow replies |
| [From cloud reply to committed text](2026-12/cloud-adoption-0.11.8.md) | Five separate OpenAI calls, two false positives and an offline GTK3 replay across English, Chinese and Japanese |
| [Cloud completion with fixed drafts](2026-12/cloud-completion-0.11.8.md) | Nine OpenAI calls on 0.11.8 and an offline comparison of typing pauses, deadlines and late replies |
| [LeseLang revision-fenced reads](2026-12/leselang-revision-fenced-reads.md) | Candidate text/metadata revision checks, preserved declarations and scoped regressions |
| [Lese admission and local disk cleanup](2026-12/architecture-and-disk.md) | Shared admission policy, package-scoped cache cleanup and retained artifacts |
| [Assistant task contract](2026-12/assistant-task-contract.md) | Independent model configuration, bounded RAM sessions and untrusted operation proposals |
| [Assistant model window](2026-12/assistant-model-window.md) | Bounded HTTP worker, independent session settings and single-operation proposal handoff |
| [Assistant configuration persistence](2026-12/assistant-persistence.md) | Independent private storage, background save/reload/confirmed-clear and preserved input boundaries |
| [Contribution notes before English-default documentation](2026-12/contributing-before-english-default.md) | Preserved detailed validation matrix, not current acceptance |
| [English-default documentation migration](2026-12/documentation-english-default.md) | Source/reference ownership, compatibility and static package-navigation checks |

## Immutable pre-reorganization sources

The 2026-10-28 reorganization archived six entry points from commit
`e3ce76e1620fd52ece28d2fe88dedd2bee0e1938`. Original claims, dates, failures
and counts remain intact; only Markdown link destinations were mechanically relocated.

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

Existing flat audit addresses remain valid for published links and package documentation.

| Topic | Representative records |
| --- | --- |
| Installation and data | [Packaging](../bug-audit-packaging-2026-09-13.md), [0.7.0 installation](../install-audit-0.7.0-2026-09-27.md), [0.8.6 installation](../install-audit-0.8.6-2026-10-11.md) |
| Drafts and candidates | [Adopted continuation](../bug-audit-adopted-continuation-2026-09-27.md), [sentence progress](../bug-audit-sentence-progress-2026-09-27.md), [bilingual core](../bug-audit-bilingual-core-2026-09-24.md) |
| Models and cancellation | [Latency](../bug-audit-model-latency-2026-09-24.md), [cancellation](../bug-audit-model-cancellation-2026-09-24.md) |
| Focus and recovery | [Cross-application input](../bug-audit-cross-apps-2026-09-23.md), [lifecycle](../bug-audit-app-lifecycle-2026-09-23.md), [service recovery](../bug-audit-service-recovery-2026-09-24.md) |
| Ergonomics and settings | [Ergonomics](../ergonomics-audit-2026-09-25.md), [shortcut focus](../bug-audit-shortcut-focus-2026-09-24.md), [settings I/O](../bug-audit-settings-io-2026-09-27.md) |

Other `bug-audit-*`, `install-audit-*` and `ci-*-followup-*` files are also historical evidence.
Put new investigations under a dated directory and link them from the owning feature evidence;
do not copy their logs into every guide.
