# Functional network and maturity index

English source · [简体中文参考](zh-CN/functional-network.md)

Use this index to find a capability's owner, implementation, contract relationships and verification gaps. [functional-tensor.json](functional-tensor.json) holds maturity coordinates, typed relations and scoped evidence. The [architecture guide](development/architecture.md) explains module boundaries, and the [testing guide](development/testing.md) explains runtime checks.

This English guide provides the canonical schema-v2 interpretation; the Chinese reference retains the earlier inventory. The tensor retains legacy-language labels and evidence strings for traceability; stable A, F, implementation and R IDs connect it to the English descriptions here. Translation does not change scores or historical evidence.

The [R03 sentence continuation snapshot](history/2026-12/prediction-sentence-continuation.md) records working-tree changes based on [0.11.2 / build 61](history/2026-12/release-0.11.2.md) at `ebde9a2700605dc8b96a6ff7121dba33260b2f14`. Its source digest covers registered implementation and test files. The [0.12.0 publication receipt](releases/0.12.0.md) covers build 69 from `b3cdd1eec03988772aaab3fbbb14071a406c2b1f`. [0.11.0](releases/0.11.0.md) is the direct rollback. The R16 example in the tensor retains its original 0.11.0 evidence. Older runs and snapshots remain in the [network archive](history/2026-10/pre-reorganization/functional-network.md) and [historical tensor](history/2026-10/pre-reorganization/functional-tensor.json).

See [interface languages](interface-languages.md) for eight-language UI behavior. Historical coverage is recorded in [localization](history/2026-10/interface-localization.md), [input diagnostics](history/2026-10/interface-diagnostics.md), [feedback usability](history/2026-10/feedback-usability.md), and [report details](history/2026-10/report-details.md). More translations or automation do not automatically raise maturity scores.

The [completion settings record](history/2026-12/leselang-completion-settings.md)
and [assistant workflow checks](history/2026-12/assistant-language-pages-translation.md)
extend R08–R11 with isolated previews, per-action review, draft-preserving
language changes and page selection. Maturity scores remain unchanged.

The [assistant editing and acknowledgement checks](history/2026-12/assistant-editing-and-receipts.md)
cover R06–R08 on the 0.11.3-based working tree. They distinguish a presented
editor from a pending redraw and a settings readback from a write receipt.

The [LeseLang 0.5.0 checks](history/2026-12/leselang-050.md) cover R10–R11. See also [keyboard proposals and Android review](history/2026-12/lese-keyboard-settings.md).
A fixed read verifies its steps and returned value. Optional diagnosis and
timing share the task deadline. [Earlier adoption checks](history/2026-12/leselang-037-highlighted-candidate.md)
cover editable drafts and native ownership on R08–R11.

The [adoption undo checks](history/2026-12/leselang-undo-adoption.md)
cover independent one-step undo on isolated drafts and native IBus,
one-based candidate review, and the full paginated read result. The native
host owns the previous spelling and decides whether it can still be restored.

### Follow a candidate across surfaces

Use the [first row on page two](ibus-candidates.md#candidate-display-and-focus) to compare the panel, IBus and Assistant. Follow `paging` to the drawing and settings tests. A partial page should identify only visible slots. Keep the active page keys visible until the host confirms a new binding and keep rows read-only during a pending edit. The [0.11.6 input checks](history/2026-12/input-performance-0.11.6.md) cover preview confirmation after resizing, local candidate latency in three languages, font fallback, repeated atlas overflow, idle worker wakeups, first frames, memory after repeated window closes, out-of-order focus events and glyph reuse across language switches. The [sixth pass](history/2026-12/input-performance-0.11.6.md#sixth-pass-on-prediction-and-reconnection) follows queued edits through IBus reconnection and checks which numbered choices survive a language or prediction change.

### Keep local choices available during prediction

Follow [prediction status](model-providers.md#read-prediction-status) through R03 and R05. In a version 1 subscription, the optional `prediction` field can refresh the title of the same public draft without advancing its revision, moving a click target or acknowledging an edit. Missing or unknown status leaves the draft usable.

Test timeouts, late replies, focus changes and a mode switch after an explicit choice. During [provider changes](history/2026-12/input-performance-0.11.6.md#seventh-pass-on-prediction-workers-and-sustained-input), local choices must remain usable and only the latest eligible draft may run next. The independent editor requires the selected card to be visible before adopting it with a number or Space. Record the source snapshot and outstanding desktop checks separately.

### Review an assistant action

Test [F6 between editors](assistant.md#switch-windows-and-resume-a-draft) with the caret mid-word and from numbered cards. Deliver focus to the destination first. Late commits and assistant preedit must leave the original draft and caret intact. Check [overlapping windows](history/2026-12/assistant-window-handoff.md) under JWM and Mutter. Verify the click target after a move or resize and check the first key without sending a second event to wake the window. A new public draft must show candidates above its editor while the editor keeps keyboard focus.

Follow [Assistant settings](assistant.md#configure-and-save) through R06–R08. Reload the configuration, prepare `/draft` during the read and check that the new proposal survives the receipt. Compare an unapplied edit with a successful save and a failed write. For [one-time authorization](assistant.md#converse-and-review-proposals), resize the candidate panel while pressing the button. Only the fully displayed action on the same target can execute.

## Current capability index

The tensor contains 10 architecture domains, 75 features, 57 implementation slices, and 87 populated associations. Each association has four maturity slots, producing 348 COO records, not 348 separate features. Feature IDs remain stable; several architectures and implementations can contribute to one feature. Schema v2 adds contract relationships without promoting the previous 81 maturity vectors; six new scoped associations use `[2,2,null,null]`. The [recalibration record](history/2026-12/functional-network-recalibration.md) records the change and structural verification without new runtime acceptance.

Subsequent scoped corrections cover [R06 deadline and keyboard retry admission](history/2026-12/assistant-deadline-and-retry.md), [R06 same-composer IME ownership](history/2026-12/assistant-composer-refocus.md), and [R07 explicit settings-form replacement](history/2026-12/assistant-explicit-form-reset.md). They add runtime evidence without changing scores. Endpoint revisions changed in the pre-commit preparation snapshot remain null rather than borrowing the baseline commit as an identity for modified code.

### Reading the four axes

`T[a, f, i, m] = 0..4 | null` indexes architecture, feature, implementation, and maturity dimension. JSON groups records by `(a,f,i)` with `m=[I,T,V,O]`. Implementations identify platform scope, source, and tests; associations carry limitations and evidence.

| Dimension | Assessment | Interpretation |
| --- | --- | --- |
| I Implementation | Connected interfaces, real paths, and failure handling | A source-level path is not complete product acceptance |
| T Automated regression | Static/unit entry points through recorded focused runs | A past run covers its date, code, and test scope only |
| V Real environment acceptance | Platforms, applications, devices, and sustained use | All current cells are `null`; isolated tests do not establish user acceptance |
| O Delivery readiness | Build, maintenance, artifacts, upgrade, and rollback | Exact-version receipts do not automatically cover every implementation slice |

Scores are human ordinal assessments, not probabilities or completion percentages. Do not average them or use I/T to offset V/O gaps. Missing coordinates mean unlisted or inapplicable, not zero. `null` at an existing coordinate means unknown, not failure. Schema v2 retains the limits against I4, T4, V>0 and O≥3: its relationship records do not validate exact-snapshot acceptance. Publishing a release does not raise scores automatically.

### Relationships, evidence and selected work

Feature `parents` describe decomposition. An `R` relation instead identifies a producer and consumer, their source revisions, contract/version, state owner, grant owner and completion condition. Its `implemented`, `preview` or `planned` state describes that scoped boundary; it is not a maturity score or permission to execute it. `hard`, `soft` and `research` distinguish the declared dependency kind.

Evidence bindings are typed, not ordered levels: D design; I implementation; R regression; A artifact (versioned bytes, build and minimal use); X joint verification (pinned real producer/consumer, positive and negative cases); F field verification (independent real user/device acceptance). Each binding names an existing evidence record and its exact supported scope. Historical records retain their original revisions, failures and limits; a current source relation does not make an old run current. This vocabulary follows the draft Development Tensor convention; it does not claim that TS-ARCH-001 is ratified.

`prerequisites` form a separate, acyclic planning dependency graph; runtime routes may contain loops. Gaps and `next_gate` describe what evidence would resolve uncertainty. They do not select or authorize the next task. A concrete work plan must select an outcome, its causal prerequisites and verification gate; it cannot be obtained by sorting scores or treating every missing item as immediate work. Owner, reviewer, last verification date and ADR references make decisions traceable; unknown assignments remain unknown.

### Architecture slices

| Architecture | Responsibility | Typical features |
| --- | --- | --- |
| A01 Linux native input and host | Events, input-purpose routing, drafts, commits, host confirmation | F08–F15, F42, F69 |
| A02 Engine, state, and candidate policy | Composition, mixing, budgets, preferences, shortcuts | F20–F21, F65–F66, F68–F69 |
| A03 Languages and offline lexicons | EN/ZH/JA, bounded long drafts, lexicons, packs | F15–F19, F57–F59, F64, F67 |
| A04 Models and asynchronous tasks | Configuration/consent, discovery, cancellation, validation, fallback and separate assistant transport | F22–F28, F34, F71, F74 |
| A05 IPC and companion consistency | Snapshots, actions, ACKs, target revisions, display leases and typed native receipts | F14, F29–F30, F65, F72 |
| A06 Panel interactions and tools | Standalone editing, handwriting, speech, result adoption, isolated Lese workflows, assistant preparation and explicit worker discovery | F31–F35, F70–F71, F75 |
| A07 Presentation, windows, and localization | Windows, appearance, pagination, placement, bottom layout | F05, F13, F36–F41, F60–F62 |
| A08 Configuration, data, and persistence | Asynchronous saves, paths, backup, restore, locks and independent assistant storage | F42–F49, F71 |
| A09 Lifecycle, operations, and delivery | Single instance, activation/release, exit, diagnostics, distribution and platform identity preview | F01–F04, F06–F07, F50–F53, F73 |
| A10 Platform adapters | IMK, TSF, Android, automatic layout policy | F54–F56, F63 |

<a id="当前-rust-模块与职责"></a>

## Rust modules and ownership

The application is one Rust crate, with an explicit LeseLang entry point that can launch a separate evaluator process. [lib.rs](../src/lib.rs) is the library entry. The early [concept map](../src/00-Map.md) does not map one-to-one onto the current tree.

| Module | Ownership | Boundary |
| --- | --- | --- |
| [ime](../src/ime.rs) | Composition, candidates, adoption/commit, prediction worker, preference wiring | Generating a candidate does not commit to the system |
| [languages](../src/languages/mod.rs) | Three-language decoding, word/phrase completion, local long drafts | Uses frozen lexicons; does not own HTTP model implementation |
| [lexicon](../src/lexicon.rs) / [packs](../src/lexicon/packs.rs) | Ordered data, pack management, startup snapshots | No executable packs or pack I/O on the key path |
| [prediction](../src/prediction/mod.rs) | Versioned predictions, cancellation, budgets | Returns complete draft replacements, not commit commands |
| [model](../src/model.rs) | Local/cloud deployment, discovery, HTTP providers | Uses the prediction protocol; prompts/policies retain language rules |
| [assistant](../src/assistant.rs) | Separate configuration, RAM conversation, bounded worker/HTTP adapter and untrusted proposals | [Assistant window](assistant.md); independent consent and one-time native grants, no automatic execution or real-model acceptance |
| [translation](../src/languages/translation.rs) | Explicit translation protocol, worker, output validation | Separate from input prediction |
| [ime_host](../src/ime_host.rs) | Host sessions, FFI, assembly, Linux preference lifecycle | Other hosts do not inherit Linux acceptance |
| [platform](../src/platform/mod.rs) / [IBus bridge](../src/linux/ibus_engine_bridge.c) | System events, privacy, IPC, output, adapters | Platform implementations are not fully interchangeable |
| [panel](../src/bin/panel.rs) / [GPU](../src/ime/gpu/mod.rs) | Native mirror, standalone editing, tools, presentation | Panel and host have separate engine instances |
| [preferences](../src/preferences.rs) / [data](../src/data.rs) | Frequency, file worker, configuration backup, safe file operations | Preferences, personal packs, and backups are distinct data sets |
| [shared_services](../src/shared_services.rs) | In-memory cloud session gate and task wrappers | [Preparation](development/silvortex-service-interface.md), with no production login or task-provider wiring |
| [leselang](../src/leselang.rs) | LeseLang 0.5.0 scalar v4, [portable task catalogs](../src/leselang/interface.rs), isolated scripts and a typed native bridge | [Explicit integration](development/leselang-integration.md); [admission and execution stay separate](development/architecture.md#lese-operation-admission-and-execution), CLI scripts stay isolated, and panel commands require a one-time native grant |

`suzaku_map::model` is the canonical model API. `languages::model` is a compatibility re-export; private [model/legacy.rs](../src/model/legacy.rs) supports the old association interface and English factory. `model/translation.rs` implements HTTP translation. Shared deployment does not merge the prediction and translation task contracts.

[Model services](model-providers.md) covers offline cloud preflight, explicit one-shot requests, and protocol profiles. The [API configuration record](history/2026-11/model-api-configuration.md) records an official English request, its scope and latency, explicit low-reasoning profiles, and Sol/Astra three-language checks. A sample within a 5000 ms budget does not establish default interactive latency, general quality, or everyday host acceptance. Later narrow fixes cover untyped Japanese noun extensions and in-flight cloud cancellation.

Settings guidance and `model guide` share eight-language read-only instructions. `model paths` reads no files. Only explicit `model check --credentials` checks current-process credential format; it does not inspect host credentials or keyrings. `model setup` provides offline terminal configuration, previews before explicit save, and rejects concurrent changes. It grants no consent, reads no secret values, and calls no service. Host credential injection and tray reload remain separate; this is not a graphical field editor.

Standalone-panel model status comes from its own prediction state and redraws after failures even if candidates stay the same. The IBus tray shows host snapshots on demand. Local reweighting of the same text is not a new AI result, and private-context Disabled is not Waiting for input. Model refresh invalidates old panel presentation; numeric adoption and Enter wait for valid rendering and do not queue replay. Enter uses an explicit selection when present, otherwise the primary candidate. Failed sends preserve the draft rather than sending a different candidate.

Standalone-panel D/R debug signals synchronize candidates and presentation without replaying drafts or cancelling translation. Repeated calibrated signals preserve state; native contexts receive no replacement. Initial calibration and active-plugin changes still require refresh rather than inferring no change from equal snapshots.

Offline packs remain under `lexicon::packs`: `format` validates, `catalog` merges, `store` manages registry transactions, and `runtime` freezes process snapshots. The optional catalog has 25 packs: EN 8, ZH 8, JA 9. At most 16 may be installed, including disabled packs. Browsing is not installation. Host and panel each require a normal restart to load changes. See [offline packs](../data/offline-packs/README.md) and the [SDK](../sdk/offline-packs/README.md).

[Cargo features](../Cargo.toml) use `default = []` and `linux-ibus → gpu`; [build.rs](../build.rs) compiles platform bridges. The library and offline tools support `--no-default-features`. Shared font, theme, and speech state do not depend on rendering, with compatible GPU re-exports. CI retains `--all-features` gates and additionally checks GPU-free builds. This does not establish native runtime acceptance or a split into independent crates.

## Runtime routes

The main cycle is input events → continuous draft → local candidates → optional model additions → adopt and continue, or explicitly commit. Local candidates are synchronous, not loaded only after network failure. Model results must pass request correlation, cancellation, protected-text, and budget checks. The host owns native drafts; the panel owns standalone drafts. Display leases coordinate presentation without transferring draft ownership.

The overview shows the main state owners and contracts, not every module or call. Solid arrows show implemented conditional routes; their labels retain explicit enablement, consent and grant requirements. Dotted arrows are preparation boundaries inside the disconnected Silvortex preview. They do not connect it to an installed provider factory or grant assistant permission. The [standalone graph](functional-network.mmd) is identical to the embedded graph; relation records provide the detailed lookup.

```mermaid
flowchart TB
    subgraph INPUT["Input and presentation: separate draft owners"]
        APP["Target application / physical keyboard"]
        HOST["IBus host: focus, privacy, native draft"]
        CORE["Host engine: EN/ZH/JA local candidates and ranking"]
        CAND["Full candidates: budgets, indices, adoption and commit"]
        PANEL["Panel mirror: revision actions and rendered display lease"]
        LOCAL["Standalone panel: separate engine and draft"]
        DATA["Frozen startup lexicons and bounded preferences"]
    end
    HTTP["Local or explicitly authorized cloud HTTP; separate task contracts"]
    subgraph ASSISTANT["Assistant: independent conversation and authority"]
        CONFIG["Assistant connection, policy and consent"]
        STORE["Separate assistant.json and storage worker"]
        CHAT["RAM conversation and bounded model worker"]
        PROPOSAL["Prepared one-operation proposal; no authority"]
        GRANT["Presented one-time native grant"]
        NATIVE["Native owner: frame reads, edit queue and typed receipts"]
    end
    subgraph LESE["Explicit Linux Lese workflow"]
        CLI["Scripts or fixed read tasks with explicit grants"]
        CHECK["Worker features and catalog capacity"]
        WORKER["Trusted scalar v4 worker, one task per process"]
        ISOLATED["Isolated draft or settings preview with shared admission"]
    end
    subgraph PREVIEW["Silvortex preview: no application factory wiring or assistant permission"]
        IDENTITY["Registered LAN identity/login helpers"]
        GATE["Session gate and separate prediction/translation consent"]
        WIRE["Task wire/HTTPS helpers and read-only commissioning"]
    end

    APP -->|Events and input purpose| HOST
    HOST -->|Public current draft| CORE
    DATA -->|Process-local snapshot and preference policy| CORE
    DATA -->|Independent process snapshot| LOCAL
    CORE -->|Synchronous local results| CAND
    CORE -->|Optional PredictionProvider request| HTTP
    HTTP -->|Validated replacement; current request and revision| CORE
    CAND -->|Adopt and continue editing| HOST
    CAND -->|Explicit full-payload commit request| HOST
    HOST -->|Commit text; application save is separate| APP
    HOST -->|Public snapshots through per-user IPC| PANEL
    PANEL -->|Revision-bound actions; display-only lease| HOST
    PANEL -->|Enter standalone editing| LOCAL
    LOCAL -->|Optional prediction; separate worker| HTTP
    HTTP -->|Validated result for the standalone revision| LOCAL
    LOCAL -->|Explicit send with target confirmation| HOST
    CONFIG -->|Independent enablement and recipient consent| CHAT
    CONFIG -->|Explicit save| STORE
    STORE -->|Load or durability receipt| CONFIG
    CHAT -->|Assistant task; explicit messages only| HTTP
    HTTP -->|Validated reply and untrusted proposal| CHAT
    CHAT -->|Local command or model proposal| PROPOSAL
    PROPOSAL -->|Preview literal operation| GRANT
    PANEL -->|Displayed host, context, revision and fresh gesture| GRANT
    GRANT -->|One capability once| NATIVE
    NATIVE -->|Typed non-Commit J edit| HOST
    HOST -->|Authoritative receipt on the same connection| NATIVE
    NATIVE -->|Drain completion and reconcile candidate busy state| PANEL
    CLI -->|worker-check or requested extension, no task data| CHECK
    CLI -->|run or invoke under one deadline| WORKER
    WORKER -->|Catalog requests checked against grants and revision| ISOLATED
    ISOLATED -->|Scalar operation result| WORKER
    WORKER -->|Final report, EOF and actual exit success| CLI
    IDENTITY -.->|Preview boundary; login grants no task consent| GATE
    GATE -.->|Preview task wrappers; production binding pending| WIRE
```

Numeric selection and Space adopt or continue editing. Enter or the primary candidate button requests a commit. The host sends full text, never reconstructed truncated labels. Enqueueing, ACKs, typed native receipts and model results do not establish that the target application saved the text. Focus, privacy, disconnects and revision changes revoke stale work and grants; display leases never transfer draft ownership.

Assistant storage, model execution and native operations have separate workers, deadlines and completion conditions. Closing clears RAM conversation and proposals while process-owned model/storage workers remain; cancelled work can remain busy until drained. Its `assistant.json`, sensitive preference fingerprints and installed packs are separate data sets, all excluded from the IME/panel configuration backup. Lese CLI runs own isolated drafts; worker discovery proves compatibility only. Neither path automatically attaches scripts to native input.

### Contract relation lookup

The 17 relations cover these boundaries. The JSON records the exact endpoints, source revisions, contract paths, scoped evidence and remaining gate. R12/R13 are preview relations; the other 15 are implemented within their declared scope, without implying current acceptance. No X or F evidence is claimed by this recalibration.

| Relations | Boundary and completion condition |
| --- | --- |
| R01–R02 | Input admission and local candidates: host owns the native draft; language output enters the current candidate policy |
| R03–R04 | Optional prediction and privacy revocation: validate the original request, context and result before presentation; old work cannot cross a privacy boundary |
| R05 | Native presentation lease: a successfully rendered revision coordinates display only |
| R06–R07 | Assistant session/transport and separate storage: model replies and file durability have different owners, deadlines and receipts |
| R08–R09 | Assistant review covers input language, completion and translation setup. Native edits and page selection require a separate one-use grant and a typed receipt on the same connection |
| R10–R11 | Isolated Lese execution and explicit worker discovery: script completion requires report/EOF/exit; compatibility discovery supplies no execution authority |
| R12–R13 | Platform identity and task gateway preview: login, capability consent and provider installation are separate; no assistant gateway permission exists |
| R14–R15 | Preference persistence and frozen pack snapshots: clear needs its exact receipt; installed pack changes take effect on each process restart |
| R16 | Exact-revision delivery/publication: release receipts belong to their exact artifacts and do not qualify later source changes |
| R17 | Explicit commit: full text follows the host's commit path; application saving remains outside host confirmation |

## Feature groups and implementation entry points

The table covers F01–F75. Groups are navigation aids, not a one-to-one mapping to the architecture axis. Query `--slice F<number>` for exact implementation scope, scores and evidence. F70 retains its original isolated-workflow assessment; F72 now identifies native ownership separately. F71 retains its historical assistant-window cell and adds independent transport and storage associations. These new source/regression assessments establish no real-model, personal-input or delivery acceptance.

| Group | Feature | Entry and boundary |
| --- | --- | --- |
| Startup and lifecycle | F01 Single-instance startup | [instance](../src/bin/panel/instance.rs); repeated launch raises the existing instance |
| | F02 Host service coordination | [service](../src/bin/panel/input_method_service.rs); manages registered services only |
| | F03 Activate and remember prior IME | [input_method](../src/bin/panel/input_method.rs); switch and confirm after readiness |
| | F04 Release and restore prior IME | Same module; respect manual user switches |
| | F05 Hide, collapse, close to tray | [windowing](../src/bin/panel/windowing.rs); hiding does not commit |
| | F06 Safe exit and host stop | [service](../src/bin/panel/input_method_service.rs); report restore/stop failures |
| | F07 Layered diagnostics | [suzaku_tool](../src/bin/suzaku_tool.rs); registration files do not prove readiness |
| Native input and drafts | F08 Events and input-purpose routing | [IBus bridge](../src/linux/ibus_engine_bridge.c); passwords and similar purposes bypass composition |
| | F09 Compose and dead keys | [Compose](../src/linux/ibus_compose.inc.c); unfinished sequences do not enter models |
| | F10 Continuous raw draft | [Host](../src/ime_host.rs) and [editor events](../src/ime/editor.rs) · spaces and punctuation preserve the draft |
| | F11 Navigation, selection, adoption | [engine](../src/ime/core_engine.rs); page-relative numbers, separate literal-number path |
| | F12 One-step adoption undo and clear | [IBus bridge](../src/linux/ibus_engine_bridge.c); no undo of application-received text |
| | F13 Exact full-candidate commit | [host](../src/ime_host.rs); decorations and shortened labels stay out of text |
| | F14 Target, focus, privacy isolation | [native_sync](../src/bin/panel/native_sync.rs); old actions cannot cross targets |
| Languages and candidates | F15 Input language registration/switch | [languages](../src/languages/mod.rs); input, UI, and translation languages are independent |
| | F16 English prefix completion | [english](../src/languages/english.rs); finite lexicon and protected input |
| | F17 English next word and phrase | Same module; fixed contexts, not general grammar analysis |
| | F18 Chinese pinyin and converted-prefix continuation | [chinese](../src/languages/chinese.rs); finite pinyin data and continuation |
| | F19 Japanese romaji/kana conversion | [japanese](../src/languages/japanese.rs); no complete morphological analyzer |
| | F20 Word/phrase mixing, weights, sources | [candidate_mix](../src/ime/candidate_mix.rs); IBus maximum 12, six per page |
| | F21 Signal degradation and confirmation | [core_engine](../src/ime/core_engine.rs); no established XR hardware integration |
| Models and tasks | F22 Model settings and cloud consent | [Model](../src/model.rs) · [Ubuntu keyring](model-providers.md#ubuntu-keyring) · [offline pairing](model-providers.md#offline-pairing). Saving or importing a credential leaves cloud consent unchanged. |
| | F23 Local model discovery | [runtime](../src/model/runtime.rs); discovery does not prove timely generation |
| | F24 Model status and explicit probes | [model CLI](../src/bin/suzaku_tool/model.rs); status differs from a real request |
| | F25 Explicit local warmup | Same module; user-triggered |
| | F26 Debounce and stale-task cancellation | [One replaceable request](../src/ime/prediction.rs) with [automatic or fixed timing](model-providers.md#choose-how-long-to-wait). The [standalone editor](history/2026-12/panel-prediction-ownership-0.11.8.md) owns generation. Immediate undo can [reuse a settled list](../src/ime/core_engine.rs). |
| | F27 Output validation and merge | The [protocol](../src/prediction/mod.rs) and [draft policy](../src/prediction/policy.rs) bound the prefix and added text. [CJK adoption](../src/ime/adoption.rs) protects the chosen spelling. Review quotations before committing. |
| | F28 Failure, disablement, privacy fallback | [Transport](../src/model/transport.rs) failures and [punctuation-only deep replies](history/2026-12/cloud-adoption-0.11.8.md) keep local input available. |
| Panel and tools | F29 Native mirror and system fallback | [display lease](../src/bin/panel/native_presentation.rs); invalid leases restore system display |
| | F30 On-screen typing and ACK barrier | [native_typing](../src/bin/panel/native_typing.rs); await the complete host result |
| | F31 Standalone editing and confirmed send | [controller](../src/bin/panel/controller.rs); preserve draft on failure |
| | F32 Limited handwriting and adoption | [handwriting](../src/bin/panel/handwriting.rs); not general OCR |
| | F33 Speech and transcription adoption | [Linux bridge](../src/linux/speech_bridge.c); Linux remains simulated |
| | F34 Eight-language model translation | [translation](../src/languages/translation.rs); requires a model, no offline lexicon translation |
| | F35 Tool adoption, cancellation, invalidation | [tool control](../src/bin/panel/translation.rs); adoption is not commit |
| Presentation and settings | F36 Scaling and window adaptation | [windowing](../src/bin/panel/windowing.rs); geometry and hit testing stay synchronized |
| | F37 Background drag and edge snapping | [controller](../src/bin/panel/controller.rs); controls are not drag backgrounds |
| | F38 Suzaku and other themes | [Guardian icons](../src/ime/gpu/guardians.rs) · [Linux theme mode](users/README.md#panel-and-tray) · [Android day and night choices](../android/typing.md#keyboard-themes) |
| | F39 Text clarity and font fallback | [font_raster](../src/bin/panel/font_raster.rs); depends on system fonts |
| | F40 Settings layout and decorations | [settings_scene](../src/ime/gpu/settings_scene.rs); retain an app close control |
| | F41 Eight-language UI | [ui](../src/ui.rs); static resources, not draft translation |
| | F42 Multi-entry settings synchronization | [prediction_settings](../src/bin/panel/prediction_settings.rs); refresh is not a save ACK |
| Data and recovery | F43 XDG paths and data status | [paths](../src/data/paths.rs); no input-data/model-directory scan |
| | F44 Settings save and model reload | [control](../src/ime_host/control.rs); revalidate after asynchronous I/O |
| | F45 Allowlisted configuration backup | [backup](../src/data/backup.rs); no text, weights, or secret values |
| | F46 Backup validation and restore preview | Same module; bare restore only previews |
| | F47 Restore and failure recovery | Same module; two files are not a power-loss-atomic transaction |
| | F48 Open data directory | [data](../src/data.rs); return path on failure without restarting the file manager |
| | F49 Runtime and maintenance locks | [files](../src/data/files.rs); no lock stealing or killing personal processes |
| Delivery and other platforms | F50 Linux package build | [Package contents](../scripts/package-linux.sh) exclude models and personal data. [Local retention](../scripts/local-artifacts.py) is a separate manual operation. |
| | F51 Package content and links | [package checks](../scripts/test-linux-package.sh); SHA256 is not an origin signature |
| | F52 Install, register, upgrade, remove | [registration](../src/platform/linux_ime_command.rs); installation does not activate |
| | F53 Layered CI and release gates | [CI](../.github/workflows/ci.yml); exact commits and scoped acceptance |
| | F54 Experimental macOS IMK | [macOS](../src/platform/macos_ime.rs); separate native acceptance required |
| | F55 Windows TSF placeholder | [Windows](../src/platform/windows_ime.rs); no complete native commit path |
| | F56 Experimental Android IME | [Android keyboard](../android/README.md) · [offline editor](../src/ime/editor.rs) · [shared session](../src/ime/offline.rs) · [Conversion when suggestions are disabled](../android/typing.md#when-an-app-turns-off-suggestions) · [K50 and emulator checks](../android/../docs/history/2026-12/android-trials.md#conversion-checks-on-2026-12-24) · [Everyday input checks](history/2026-12/android-everyday-input.md). Both [trial packages](../android/#personal-preview-and-model-credentials) support local commands and [keyboard switching](../android/typing.md#switching-keyboards-and-moving-the-bubble). Only the online Android trial can request [smart continuations](../android/smart-mode.md#smart-mode-with-your-own-api-key) and send an [assistant message](../android/assistant.md#keyboard-assistant). Each task has an independent [service and grant](../android/smart-mode.md#use-different-services-for-typing-and-chat). Reviewed assistant proposals can change an enabled [typing level](../android/smart-mode.md#choose-a-typing-level). [Write](../android/smart-mode.md#write-a-longer-draft) keeps a draft in memory until you insert it or leave the field. The [gesture guide](../android/smart-mode.md#how-many-gestures) covers common paths and longer setup flows. The [wheel](../android/typing.md#compare-long-continuations) reviews local and model results. On an AI suggestion, **Continue** extends just the selected branch. [Spoken revisions](../android/assistant.md#write-and-revise-by-voice) use the chat grant. [Stickers and emoji](../android/assistant.md#stickers-and-emoji) work locally in both builds. |
| Offline packs | F57 Pack contract and small SDK | [SDK](../sdk/offline-packs/suzaku_pack.py); data only |
| | F58 Pack installation and registry transactions | [pack CLI](../src/bin/suzaku_tool/pack.rs); explicit enablement and atomic persistence |
| | F59 Frozen startup extensions | [packs/runtime](../src/lexicon/packs/runtime.rs); restart each process |
| Cross-cutting capabilities | F60 Native paging and six-slot actions | [candidate scene](../src/ime/gpu/panel_scene_native_candidates_block.rs); actual page-relative indices |
| | F61 Caret following and screen avoidance | [native_position](../src/bin/panel/native_position.rs) uses full monitor bounds. See [candidate resizing and latency](history/2026-12/candidate-latency-0.11.7.md). |
| | F62 Bottom screen layout | [bottom_layout](../src/bin/panel/bottom_layout.rs); overlay without system-reserved space |
| | F63 Platform detection and automatic layout | [panel_layout](../src/platform/panel_layout.rs); manual override wins |
| | F64 Local long-draft continuation | [Bounded conversion](../src/languages/draft.rs) preserves the original prefix. Japanese requires an explicit choice followed by a new reading of up to 256 characters. |
| | F65 Candidate bytes and index consistency | [companion](../src/ime/companion.rs); trim actual lists, not labels alone |
| | F66 Preference frequency, decay, clearing | [preferences](../src/preferences.rs); reweight existing candidates only |
| | F67 Lexicon and algorithm separation | [lexicon](../src/lexicon.rs); finite fallback, not model-quality evidence |
| | F68 Ergonomic shortcuts and chords | [Shortcuts](shortcuts.md) follow focus. In the [independent editor](shortcuts.md#independent-panel-candidates), press ↓ to reach numbered choices. |
| | F69 Preference persistence and restore | [persistence](../src/ime_host/persistence.rs); Linux persists by default; other hosts remain in memory |
| LeseLang | F70 Isolated drafts and settings | [Read tasks](development/leselang-integration.md#call-a-read-only-task-by-id) validate each step. Four targets cover 43 distinct operations. [Keyboard scripts](../examples/leselang/keyboard.lese) produce an isolated preview. Native input requires separate approval. |
| Assistant | F71 Model-neutral conversation and proposal tasks | [Desktop](development/architecture.md#assistant-conversation-and-model-configuration) supports 33 proposals. [Android](../android/assistant.md#keyboard-settings-with-the-assistant) supports 13, including six local preferences. The two share six. Real-model and Silvortex assistant acceptance is pending. |
| Native operations | F72 Native Lese ownership and receipts | [native session](../src/leselang/native_session.rs); `leselang_native` owns one queued edit, an absolute deadline and receipt acceptance; cancellation leaves effects unconfirmed |
| Platform preview | F73 Platform identity/login preview | [identity and login](development/silvortex-lan-handoff.md); `platform_identity_preview` has explicit registration and identity helpers; production login and host/panel wiring remain pending |
| | F74 Platform task consent/gateway preview | [service boundary](development/silvortex-service-interface.md); `shared_gate` separates session, prediction/translation consent and task wire contracts; no assistant permission or installed provider selection |
| Worker discovery | F75 Explicit worker compatibility discovery | [Worker check](development/leselang-integration.md#check-an-explicitly-selected-worker) checks capabilities without a script or grant. [Optional features](development/leselang-integration.md#request-compiler-reasons-or-timing) require a compatible reply. |

## Shared risks and verification boundaries

| Intersection | Check together |
| --- | --- |
| Focus, privacy, asynchronous work | Old results, gestures, and queued keys cannot enter a new field; PRIVATE exposes no mirror/prediction |
| Drafts, candidates, final text | Adoption, commit, ACK, and application save are separate; preserve literal prefixes and full payloads |
| Mirror, pagination, display lease | Page indices match the current revision; unrendered/invalid leases cannot suppress system candidates |
| Settings, tray, restore | Apply after persistence confirmation; stale state cannot overwrite new choices; failures retain recoverable state |
| Window and hit testing | Update geometry and click regions together after scale, DPI, collapse, drag, and candidate changes |
| Preferences and locks | Fingerprints remain sensitive; verify ownership, fork, clearing, and shutdown separately |
| Installation and runtime | Check package files, registration, startup preference, and runtime locks separately |

See [known limitations](known-limitations.md). Linux X11 and GNOME/XWayland coverage does not establish native Wayland, Fcitx, or arbitrary desktop compatibility. Eight-language UI/translation does not provide eight input methods. Finite lexicons, handwriting, and simulated speech do not establish general language or recognition capability. Android has an explicit clipboard drawer; desktop selected-text/clipboard boundaries do not describe the whole repository.

## Verification entry points

The [testing guide](development/testing.md) specifies commands, dependencies, and isolation. A test file's existence does not prove a pass; consult the corresponding version or audit record.

| Layer | Entry | Coverage |
| --- | --- | --- |
| Engine, languages, protocols | [tests](../tests), module tests | Candidates, prefixes, adoption/undo, budgets, cancellation |
| Native IBus and panel | [test-linux-ci.sh](../scripts/test-linux-ci.sh) | Private D-Bus/Xvfb events, mirrors, leases, UI |
| Applications and recovery | [test-linux-apps.sh](../scripts/test-linux-apps.sh) | GTK, browsers, Qt, editors, focus, restart |
| User services | [test-linux-service.sh](../scripts/test-linux-service.sh) | Real user manager in containers, retry, stop |
| Packs and SDK | [offline_packs](../tests/offline_packs.rs), [shipping checks](../scripts/test-offline-pack-shipping.py) | Data, registry, frozen snapshots, package contents |
| Configuration and preferences | [data CLI](../tests/data_management_cli.rs), [fork-lock regression](../tests/preference_lock_fork.rs) | Isolated files, restore, locks, fallback |
| Linux distribution | [package checks](../scripts/test-linux-package.sh), [install checks](../scripts/test-linux-install.sh) | Archives, manifests, clean install/upgrade/removal |
| Model quality | [Live tests](../scripts/test-linux-model-live.py) and [long sentence comparison](history/2026-12/long-completion-0.11.9.md) | Check generation and adoption with provider calls. Replay delays and alternate selections offline. |

## Querying and maintenance

Run from the repository root:

```bash
python3 scripts/functional-tensor.py --check
python3 scripts/functional-tensor.py --slice F60
python3 scripts/functional-tensor.py --slice A05
python3 scripts/functional-tensor.py --slice chinese
python3 scripts/functional-tensor.py --relations
python3 scripts/functional-tensor.py --relation R09
python3 scripts/functional-tensor.py --coo
python3 scripts/test-functional-tensor.py
```

`--check` validates coordinates, evidence, relationships and the digest of declared files. [Repository tests](../scripts/test-functional-tensor.py) also check registration of sources, build inputs, tools, fixtures and [test suites](../tests/README.md). Review the changes before updating `snapshot.source_sha256` with `--digest`. Product acceptance, Git status and scoring need separate review. See the [maintenance record](history/2026-12/project-maintenance.md) for the prior note.

Keep feature IDs stable. Record failures and scoped checks in [history](history/README.md) and publication details in [release records](releases/README.md). Preserve the [original network](history/2026-10/pre-reorganization/functional-network.md).
