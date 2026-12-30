# Functional network and maturity index

English source · [简体中文参考](zh-CN/functional-network.md)

Find the [owner](development/architecture.md), follow a route and [choose a test](development/testing.md). [Setup](development/README.md) · [Features](#feature-groups-and-implementation-entry-points) · [Modules](#rust-modules-and-ownership) · [Contracts](#contract-relation-lookup) · [Queries](#querying-and-maintenance)
Both languages refer to the same [tensor](functional-tensor.json). Start with the affected action, then check its owner and [recorded environment](#scope-of-earlier-checks). For example, `--trace F81` finds the source switch and request worker. `--trace R24` shows the cancellation rule and its evidence.

## Trace a change

### Android keyboard and assistant

| Starting point | Implementation or check |
| --- | --- |
| R18 · A field switches to direct input | Compare [field policy](../android/typing.md#when-an-app-turns-off-suggestions) with [K50 and emulator checks](history/2026-12/android-trials.md#conversion-checks-on-2026-12-24). |
| R19, R21–R23 · The user switches keyboards or services | Verify [switching](../android/typing.md#switching-keyboards-and-moving-the-bubble) in both [trials](../android/README.md#personal-preview-and-model-credentials). Online [typing](../android/smart-mode.md#smart-mode-with-your-own-api-key) and [chat](../android/assistant.md#keyboard-assistant) each need a [service and grant](../android/smart-mode.md#use-different-services-for-typing-and-chat). |
| R24–R27 · A long result is selected | The [wheel](../android/typing.md#compare-long-continuations) previews both sources. **Continue** follows one AI branch. [Write](../android/smart-mode.md#write-a-longer-draft) holds text in memory. Compare insertion and field changes with [everyday input checks](history/2026-12/android-everyday-input.md). |
| R28–R31 · An assistant action is proposed | Both builds have local commands and [stickers](../android/assistant.md#stickers-and-emoji). [Spoken revisions](../android/assistant.md#write-and-revise-by-voice) require chat. Check the [gesture count](../android/smart-mode.md#how-many-gestures) for a [typing level](../android/smart-mode.md#choose-a-typing-level) or [settings group](history/2026-12/lese-keyboard-settings.md). |
| R38–R40 · A tap works but the next step is unclear | [Check the visible control and continued draft](history/2026-12/reading-and-resuming.md) on the surface in use. In a [short input window](history/2026-12/in-flight-edits.md#short-input-windows), check the whole space bar after opening Commands. Trace R41 alone for the [proposed handoff](development/writing-decisions.md#handing-a-revision-back-to-the-assistant). |

### Follow a candidate across surfaces

Use the [first row on page two](ibus-candidates.md#candidate-display-and-focus) to compare the panel, IBus and Assistant. Follow `paging` to the drawing and settings tests. A partial page should identify only visible slots. Keep the active page keys visible until the host confirms a new binding and keep rows read-only during a pending edit. The [0.11.6 input checks](history/2026-12/input-performance-0.11.6.md) cover preview confirmation after resizing, local candidate latency in three languages, font fallback, repeated atlas overflow, idle worker wakeups, first frames, memory after repeated window closes, out-of-order focus events and glyph reuse across language switches. The [sixth pass](history/2026-12/input-performance-0.11.6.md#sixth-pass-on-prediction-and-reconnection) follows queued edits through IBus reconnection and checks which numbered choices survive a language or prediction change.

### Keep local choices available during prediction

Linux keeps local choices visible while predicting. [Android](../android/smart-mode.md#hybrid-suggestions) keeps the spelling when switching sources. Optional Hybrid reserves the first space for AI beside immediate local choices. Follow [prediction status](model-providers.md#read-prediction-status) through R03 and R05. In a version 1 subscription, the optional `prediction` field can refresh the title of the same public draft without advancing its revision, moving a click target or acknowledging an edit. Missing or unknown status leaves the draft usable.

Test timeouts, late replies, focus changes and a mode switch after an explicit choice. During [provider changes](history/2026-12/input-performance-0.11.6.md#seventh-pass-on-prediction-workers-and-sustained-input), local choices must remain usable and only the latest eligible draft may run next. The independent editor requires the selected card to be visible before adopting it with a number or Space. Record the source snapshot and outstanding desktop checks separately.

### Review an assistant action

Test [F6 between editors](assistant.md#switch-windows-and-resume-a-draft) with the caret mid-word and from numbered cards. Deliver focus to the destination first. Late commits and assistant preedit must leave the original draft and caret intact. Check [overlapping windows](history/2026-12/assistant-window-handoff.md) under JWM and Mutter. Verify the click target after a move or resize and check the first key without sending a second event to wake the window. A new public draft must show candidates above its editor while the editor keeps keyboard focus.

Follow [Assistant settings](assistant.md#configure-and-save) through R06–R08. Reload the configuration, prepare `/draft` during the read and check that the new proposal survives the receipt. Compare an unapplied edit with a successful save and a failed write. For [one-time authorization](assistant.md#converse-and-review-proposals), resize the candidate panel while pressing the button. Only the fully displayed action on the same target can execute.

## Current capability index

The tensor contains 10 architecture domains, 92 features, 78 implementation slices, and 109 populated associations. Each association has four maturity slots, producing 436 COO records, not 436 separate features. The [initial v2 review](history/2026-12/functional-network-recalibration.md) separated contracts from scores. The [0.12.3 review](history/2026-12/input-contracts-0.12.3.md) preserves all 87 earlier associations and adds 18 scoped views. The [29 December review](history/2026-12/reading-and-resuming.md) retains those 105 assessments and adds four views of visible controls and partial edits. The 334 evidence records include [Hybrid and 37 live generations](history/2026-12/android-hybrid.md), [offline partial choices and Stop gestures](history/2026-12/android-hybrid.md#keeping-a-partial-choice-when-the-keyboard-changes), [expanded suggestions and Pinyin selection](history/2026-12/android-expanded-candidates.md), the [local model replay and Pinyin corrections](history/2026-12/android-typing-replay.md), [touch and recovery checks](history/2026-12/android-ergonomics.md), the [LeseLang 0.5.2 comparison](history/2026-12/leselang-052.md), [K50 model and local typing trials](history/2026-12/android-live-input.md), historical results and design proposals.

Read the [lifecycle table](history/2026-12/input-contracts-0.12.3.md#asynchronous-work-and-editor-ownership) alongside the original [R06 deadline](history/2026-12/assistant-deadline-and-retry.md), [R06 focus](history/2026-12/assistant-composer-refocus.md) and [R07 settings reset](history/2026-12/assistant-explicit-form-reset.md) cases. Cancelling a result can leave a worker busy. A write may have taken effect before its receipt arrives.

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
| A04 Models and asynchronous tasks | Configuration/consent, discovery, cancellation, validation, fallback and separate assistant transport | F22–F28, F34, F71, F74, F81, F90 |
| A05 IPC and companion consistency | Snapshots, actions, ACKs, target revisions, display leases and typed native receipts | F14, F29–F30, F65, F72 |
| A06 Panel interactions and tools | Standalone editing, handwriting, speech, result adoption, isolated Lese workflows, assistant preparation and explicit worker discovery | F31–F35, F70–F71, F75, F88–F89 |
| A07 Presentation, windows, and localization | Windows, appearance, candidate browsing, placement, bottom layout | F05, F13, F36–F41, F60–F62, F91 |
| A08 Configuration, data, and persistence | Asynchronous saves, paths, backup, restore, locks and independent assistant storage | F42–F49, F71, F79–F80 |
| A09 Lifecycle, operations, and delivery | Single instance, activation/release, exit, diagnostics, distribution and platform identity preview | F01–F04, F06–F07, F50–F53, F73 |
| A10 Platform adapters | IMK, TSF, Android, automatic layout policy | F54–F56, F63, F76–F78, F81–F87, F91–F92 |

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
| [leselang](../src/leselang.rs) | LeseLang 0.5.2 scalar v4, [portable task catalogs](../src/leselang/interface.rs), isolated scripts and a typed native bridge | [Explicit integration](development/leselang-integration.md); [admission and execution stay separate](development/architecture.md#lese-operation-admission-and-execution), CLI scripts stay isolated, and panel commands require a one-time native grant |

`suzaku_map::model` is the canonical model API. `languages::model` is a compatibility re-export; private [model/legacy.rs](../src/model/legacy.rs) supports the old association interface and English factory. `model/translation.rs` implements HTTP translation. Shared deployment does not merge the prediction and translation task contracts.

[Model services](model-providers.md) covers offline cloud preflight, explicit one-shot requests, and protocol profiles. The [API configuration record](history/2026-11/model-api-configuration.md) records an official English request, its scope and latency, explicit low-reasoning profiles, and Sol/Astra three-language checks. A sample within a 5000 ms budget does not establish default interactive latency, general quality, or everyday host acceptance. Later narrow fixes cover untyped Japanese noun extensions and in-flight cloud cancellation.

Settings guidance and `model guide` share eight-language read-only instructions. `model paths` reads no files. Only explicit `model check --credentials` checks current-process credential format; it does not inspect host credentials or keyrings. `model setup` provides offline terminal configuration, previews before explicit save, and rejects concurrent changes. It grants no consent, reads no secret values, and calls no service. Host credential injection and tray reload remain separate; this is not a graphical field editor.

Standalone-panel model status comes from its own prediction state and redraws after failures even if candidates stay the same. The IBus tray shows host snapshots on demand. Local reweighting of the same text is not a new AI result, and private-context Disabled is not Waiting for input. Model refresh invalidates old panel presentation; numeric adoption and Enter wait for valid rendering and do not queue replay. Enter uses an explicit selection when present, otherwise the primary candidate. Failed sends preserve the draft rather than sending a different candidate.

Standalone-panel D/R debug signals synchronize candidates and presentation without replaying drafts or cancelling translation. Repeated calibrated signals preserve state; native contexts receive no replacement. Initial calibration and active-plugin changes still require refresh rather than inferring no change from equal snapshots.

Offline packs remain under `lexicon::packs`: `format` validates, `catalog` merges, `store` manages registry transactions, and `runtime` freezes process snapshots. The optional catalog has 25 packs: EN 8, ZH 8, JA 9. At most 16 may be installed, including disabled packs. Browsing is not installation. Host and panel each require a normal restart to load changes. See [offline packs](../data/offline-packs/README.md) and the [SDK](../sdk/offline-packs/README.md).

[Cargo features](../Cargo.toml) use `default = []` and `linux-ibus → gpu`; [build.rs](../build.rs) compiles platform bridges. The library and offline tools support `--no-default-features`. Shared font, theme, and speech state do not depend on rendering, with compatible GPU re-exports. CI retains `--all-features` gates and additionally checks GPU-free builds. This does not establish native runtime acceptance or a split into independent crates.

## Runtime routes

Linux shows local choices immediately and can add a validated model result. Android defaults to separate sources and offers Hybrid for ordinary typing. A local conversion, an approved model request and a decision to insert text have different owners. The [standalone graph](functional-network.mmd) matches the diagram below. Dotted arrows mark the disconnected platform preview.

```mermaid
flowchart TB
    subgraph DESKTOP["Linux input"]
        APP["Editor"] -->|R01 and R04 field policy| HOST["IBus draft"]
        DATA["R14 preferences and R15 packs"] -->|Local policy| MIX
        HOST -->|R02| MIX["Local choices"]
        MIX -->|R03 if enabled| PREDICT["Desktop prediction"]
        PREDICT -->|R33 current result| MIX
        MIX -->|R05 display lease| PANEL["Panel with R39 expanded labels or IBus row"]
        PANEL -->|Adopt or undo| HOST
        HOST -->|R17 explicit commit| APP
        PANEL -->|Separate draft| STANDALONE["Standalone editor"]
        STANDALONE -->|Own request| PREDICT
        PREDICT -->|Own result| STANDALONE
        STANDALONE -->|Confirm target| HOST
    end
    subgraph PHONE["Android personal trial"]
        FIELD["Field"] -->|R18 policy| IME["Keyboard"]
        IME -->|R20 keys and R38 controls| ROW["Local, AI or Hybrid"]
        IME -->|R22 typing approval| AI["R24 AI request"]
        AI -->|Current result| ROW
        ROW -->|R25 choice or R40 partial step| IME
        ROW -->|R26 review| FAN["Wheel"]
        FAN -->|Use in quick typing| IME
        IME -->|Open Write| WRITE["R27 workspace"]
        FAN -->|Use in Write| WRITE
        WRITE -->|Explicit scope and tap| AI
        WRITE -->|Explicit write| FIELD
        IME -->|User choice| FIELD
        IME -->|R28 separate turn| CHAT["Keyboard assistant"]
        CHAT -->|R30 review and Apply| PREFS["Device settings"]
    end
    STANDALONE <-->|R32 focus only| DESKCHAT["R06 desktop assistant"]
    DESKCHAT -->|R07 save settings| STORE["Private store"]
    DESKCHAT -->|R08 review| PLAN["One proposal"]
    PLAN -->|R09 one grant and receipt| HOST
    CLI["Linux CLI"] -->|R11 check| CAPS["Worker capabilities"]
    CLI -->|R10 grants| WORKER["Lese worker"]
    WORKER -->|R31 preview only| TEMP["Isolated state"]
    LOGIN["R12 login preview"] -.->|Task consent| GATE["R13 gateway preview"]
```

In IBus, page digits adopt a full candidate, Space continues the draft and Enter commits. A direct click on the system candidate can commit immediately. In Android quick typing, Enter normally finishes the literal spelling. AI can offer a short conversion. Hybrid can also use a first local choice when no short model choice qualifies. In Write, Insert asks the field to add the draft. Replace targets an unfinished spelling or the selection. An explicit Reinsert can write the draft again. Check only reopens the draft. A provider reply, an IPC receipt and a receiving app saving a message are separate events.

Assistant storage, model execution and native operations have separate workers, deadlines and completion conditions. Closing clears RAM conversation and proposals while process-owned model/storage workers remain; cancelled work can remain busy until drained. Its `assistant.json`, sensitive preference fingerprints and installed packs are separate data sets, all excluded from the IME/panel configuration backup. Lese CLI runs own isolated drafts; worker discovery proves compatibility only. Neither path automatically attaches scripts to native input.

### Contract relation lookup

Of 41 contracts, 36 have a scoped implementation, R12–R13 are previews and R36–R37 and R41 are plans. R35 records a working gate that blocked publication. The source and target of each claim matter. The [evidence review](history/2026-12/input-contracts-0.12.3.md) distinguishes the local Debug APKs from public Linux downloads. No X or F qualification is inferred.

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
| R16 | The [0.11.0 rollback](releases/0.11.0.md) has its own exact source and delivery receipt. |
| R17 | Explicit commit: full text follows the host's commit path; application saving remains outside host confirmation |
| R18–R20 | Android distinguishes hiding from folding. [Touch and recovery checks](history/2026-12/android-ergonomics.md) follow the spelling, field, page and held keys across interruptions. During a [restart](history/2026-12/android-composition.md#when-the-caret-stays-put-through-a-turn), the same caret can belong to a different spelling. A [short downward drag](history/2026-12/keyboard-readback.md#pulling-on-a-word-without-opening-a-list) leaves the spelling alone even when no list can open. |
| R21–R23 | A desktop slot, a phone task grant and a permitted offline import have separate owners. Issuance cannot prove receipt. |
| R24–R25 | A result belongs to the current draft. Enter can take a candidate only if the same choice stays fully visible at press and release. Editing disarms a held Send. Overlapping [a word and a letter](history/2026-12/android-ergonomics.md#selecting-a-word-with-the-other-thumb-already-down) must preserve release order and the new composing span. |
| R26–R27 | The wheel compares branches. In Write, Use edits the workspace. A separate tap requests a write to the original field. |
| R28–R29 | Opening the language picker interrupts listening. The [dictation trial](history/2026-12/keyboard-readback.md) checks that a partial transcript cannot be inserted. Image and text actions stay outside the original sticker grid. A [separate editor](history/2026-12/android-ergonomics.md#an-editor-in-a-different-app) exercised rejection and the temporary PNG grant. A receiving app can send an image immediately. |
| R30–R31 | Only a current phone card can apply the proposed settings. A Linux keyboard preview is isolated. |
| R32–R33 | Desktop focus return and long suggestions both recheck candidate identity before adoption. |
| R34–R35 | [0.12.0](releases/0.12.0.md) has a publication receipt. The [0.12.3 gate](history/2026-12/input-contracts-0.12.3.md#build-and-evidence-boundaries) denied promotion. |
| R36–R37 | [AI Tune and pack distribution](history/2026-12/input-contracts-0.12.3.md#decisions-still-open) are independent design proposals. Neither has implementation evidence. |
| R38–R39 | A short label must leave the full control usable. [Long speech previews](history/2026-12/keyboard-readback.md#what-the-editor-could-still-show) also need room for the original caret line. [Keyboard and desktop checks](history/2026-12/reading-and-resuming.md) cover the label and the visible target. [Resizing while reading](history/2026-12/in-flight-edits.md#keeping-a-candidate-in-view) retains a desktop choice and retires the old press. A [thin strip](history/2026-12/in-flight-edits.md#a-clickable-strip-with-no-readable-word) cannot stand in for a readable choice. Check the [bottom of the second line](history/2026-12/keyboard-readback.md#when-the-last-line-gets-cut-off) in a wrapped suggestion. |
| R40 | Select part of a reading or keep an adopted passage in Write. Review the remaining text after returning. A [change of date](history/2026-12/in-flight-edits.md#changing-thursday-to-friday) survived a second explicit request. A changed draft retires a held action. An [uncertain write](history/2026-12/in-flight-edits.md#two-insertions-before-the-next-report) cannot trigger an automatic retry. |
| R41 | [Handing back the rest of a revision](development/writing-decisions.md#handing-a-revision-back-to-the-assistant) is a design direction. No implementation or execution evidence. |

## Feature groups and implementation entry points

F01–F92 have stable IDs. `--slice F56` gives the Android inventory. Use F76–F92 to narrow a change to a specific owner. F70 and F71 keep the original desktop assessments. F72, F87 and F88 distinguish native edits, device settings and isolated previews.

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
| | F18 Chinese pinyin and converted-prefix continuation | [Chinese](../src/languages/chinese.rs) · Full Pinyin, [whole phrases and initials](../src/languages/chinese/whole.rs) from a bounded vocabulary, and continuation |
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
| | F56 Experimental Android IME | [Android keyboard](../android/README.md) · [offline editor](../src/ime/editor.rs) · [shared session](../src/ime/offline.rs) · [Keyboard and assistant checks](#android-keyboard-and-assistant) |
| Offline packs | F57 Pack contract and small SDK | [SDK](../sdk/offline-packs/suzaku_pack.py); data only |
| | F58 Pack installation and registry transactions | [pack CLI](../src/bin/suzaku_tool/pack.rs); explicit enablement and atomic persistence |
| | F59 Frozen startup extensions | [packs/runtime](../src/lexicon/packs/runtime.rs); restart each process |
| Cross-cutting capabilities | F60 Native candidate list and six-slot pages | [Pull or click to expand](ibus-candidates.md#write-and-choose-candidates). [Scrolling](../src/bin/panel/candidate_list.rs) keeps the numbered page. [Cards](../src/ime/gpu/panel_scene_native_candidates_block.rs) retain the original index. |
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
| Assistant | F71 Model-neutral conversation and proposal tasks | [Desktop](development/architecture.md#assistant-conversation-and-model-configuration) supports 33 proposals. [Android](../android/assistant.md#keyboard-settings-with-the-assistant) supports 13, including six local preferences. The two share six. The [K50 trial](history/2026-12/android-live-input.md#typing-with-the-regular-prompt) covered conversation and three settings previews. It stopped before approval. Applying those proposals and using a Silvortex-hosted assistant remain unverified. |
| Native operations | F72 Native Lese ownership and receipts | [native session](../src/leselang/native_session.rs); `leselang_native` owns one queued edit, an absolute deadline and receipt acceptance; cancellation leaves effects unconfirmed |
| Platform preview | F73 Platform identity/login preview | [identity and login](development/silvortex-lan-handoff.md); `platform_identity_preview` has explicit registration and identity helpers; production login and host/panel wiring remain pending |
| | F74 Platform task consent/gateway preview | [service boundary](development/silvortex-service-interface.md); `shared_gate` separates session, prediction/translation consent and task wire contracts; no assistant permission or installed provider selection |
| Worker discovery | F75 Explicit worker compatibility discovery | [Worker check](development/leselang-integration.md#check-an-explicitly-selected-worker) checks capabilities without a script or grant. [Optional features](development/leselang-integration.md#request-compiler-reasons-or-timing) require a compatible reply. |
| Android | F76 Field eligibility and restart | `android_field` · R18 separates private, direct, local conversion and ordinary text fields. [Paste](../android/typing.md#check-a-paste) checks the current clip against the preview before insertion. |
| | F77 Keyboard and bubble handoff | `android_handoff` · R19 checks the [previous keyboard and a cancelled picker](history/2026-12/android-ergonomics.md#returning-to-another-keyboard). Tapping the arrow hides. Holding it folds the keyboard without overlay permission. |
| | F78 Current language, page and key | `android_keys` · [Pulling down](../android/typing.md#see-more-choices-or-take-just-the-first-word) keeps the spelling visible. R20 separates horizontal strokes on letters from paging, retires old presses on a page or language change and keeps the new spelling together during [fast corrections](history/2026-12/android-ergonomics.md#punctuation-and-immediate-corrections). |
| Services | F79 Credentials and approvals | `ubuntu_slots` · `android_access` · R21–R22 separate storage, destination and permission. [First use on the keyboard](../android/smart-mode.md#start-on-the-keyboard) starts with typing and chat off. |
| | F80 Trusted-device pairing | `ubuntu_pair` · `android_pair` · R23 distinguishes code issuance, import and later use. |
| Smart typing | F81 Source and request lifetime | `android_source` · `mobile_prediction` · An existing spelling needs a tap after first approval or a return from Local. R24 retires late results without assuming remote work stopped. The [K50 comparison](history/2026-12/android-live-input.md#fixed-cases) separates Local, Balanced and Deep. |
| | F82 Visible short choice | `android_choice` · R25 requires the same fully visible first choice at press and release to adopt a candidate with Enter. Without one, the spelling stands. [App suggestions](history/2026-12/android-ergonomics.md#suggestions-supplied-by-an-editor) require a fresh tap after a caret move. |
| | F83 Wheel and branches | `android_wheel` · R26 restores earlier rounds without sending a new request. |
| | F84 Write workspace | `android_write` · R27 separates highlighted context, adoption and a request to write. |
| Phone tools | F85 Assistant and voice | `android_assistant` · R28 keeps dictation, chat and approval separate. [Long previews](history/2026-12/keyboard-readback.md) used synthetic speech on emulators. The [K50 exercise](history/2026-12/android-voice-entry.md) covers insertion and the assistant entry. A [live trial](history/2026-12/android-live-input.md#typing-with-the-regular-prompt) covered three scripted conversations and three settings previews. |
| | F86 Sticker and text | `android_stickers` · R29 never retries a declined image as text automatically. |
| | F87 Preference review | `android_settings` · R30 applies one current review against the original revision. |
| Linux | F88 Keyboard preview | `keyboard_preview` · R31 uses a temporary revision and never attaches a phone. |
| | F89 Return from Assistant | `panel_return` · R32 checks the original cards before restoring digit selection. |
| | F90 Long suggestions | `desktop_continuation` · R33 keeps the full replacement separate from the preview. |
| Visible choices | F91 Identify the next action | `android_legibility` and `panel_legibility` · R38 and R39 separate the painted label, the target and the full candidate. |
| Mobile editing | F92 Keep the chosen part | `android_segment` and `android_write` · R40 covers current editing. R41 has design evidence only. |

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
| Engine, languages, protocols | [test index](../tests/README.md), module tests | Candidates, prefixes, adoption/undo, budgets, cancellation |
| Native IBus and panel | [test-linux-ci.sh](../scripts/test-linux-ci.sh) | Private D-Bus/Xvfb events, mirrors, leases, UI |
| Applications and recovery | [test-linux-apps.sh](../scripts/test-linux-apps.sh) | GTK, browsers, Qt, editors, focus, restart |
| User services | [test-linux-service.sh](../scripts/test-linux-service.sh) | Real user manager in containers, retry, stop |
| Packs and SDK | [offline_packs](../tests/offline_packs.rs), [shipping checks](../scripts/test-offline-pack-shipping.py) | Data, registry, frozen snapshots, package contents |
| Configuration and preferences | [data CLI](../tests/data_management_cli.rs), [fork-lock regression](../tests/preference_lock_fork.rs) | Isolated files, restore, locks, fallback |
| Linux distribution | [package checks](../scripts/test-linux-package.sh), [install checks](../scripts/test-linux-install.sh) | Archives, manifests, clean install/upgrade/removal |
| Model quality | [Live tests](../scripts/test-linux-model-live.py) and [long sentence comparison](history/2026-12/long-completion-0.11.9.md) | Check generation and adoption with provider calls. Replay delays and alternate selections offline. |

## Scope of earlier checks

| Scope | Evidence |
| --- | --- |
| R03 | [Sentence continuation](history/2026-12/prediction-sentence-continuation.md) used a working tree based on [0.11.2 / build 61](history/2026-12/release-0.11.2.md) at `ebde9a2700605dc8b96a6ff7121dba33260b2f14`. The digest covers registered implementation and test files. |
| R06–R08 | [Editing and acknowledgements](history/2026-12/assistant-editing-and-receipts.md) on a 0.11.3-based checkout distinguish redraws from presentation and readbacks from write receipts. |
| R08–R11 | [Completion settings](history/2026-12/leselang-completion-settings.md) · [Language and pages](history/2026-12/assistant-language-pages-translation.md) · [Editable adoption](history/2026-12/leselang-037-highlighted-candidate.md) · [Host-owned undo and one-based selection](history/2026-12/leselang-undo-adoption.md) |
| R10–R11 | [LeseLang 0.5.2](history/2026-12/leselang-052.md) checks fixed read steps and values. The scalar v4 descriptor matches 0.5.1. Verify the executable version separately. Optional diagnostics and timing share the deadline. |
| R16, R34 | The [0.12.0 receipt](releases/0.12.0.md) covers build 69 at `b3cdd1eec03988772aaab3fbbb14071a406c2b1f`. R16 retains the [0.11.0](releases/0.11.0.md) rollback example. [Archived network](history/2026-10/pre-reorganization/functional-network.md) · [Historical tensor](history/2026-10/pre-reorganization/functional-tensor.json) |
| [Eight interface languages](interface-languages.md) | [Localization](history/2026-10/interface-localization.md) · [Diagnostics](history/2026-10/interface-diagnostics.md) · [Usability](history/2026-10/feedback-usability.md) · [Report details](history/2026-10/report-details.md) |

## Querying and maintenance

Run from the repository root. `--trace` returns direct evidence and separate prerequisite IDs. Query a feature for its cells or a relation for its own contract without inheriting feature scores. Use `--slice` with a feature, architecture or implementation to find files and tests. List contracts with `--relations`, inspect one with `--relation R09` and export coordinates with `--coo`.

```bash
python3 scripts/functional-tensor.py --check
python3 scripts/functional-tensor.py --slice F92
python3 scripts/functional-tensor.py --trace R41
python3 scripts/functional-tensor.py --impact android/app/src/main/java/dev/suzaku/android/ime/WritingReturn.kt
python3 scripts/test-functional-tensor.py
```

`--impact` takes exact repository paths and lists implementations with fewer files first. Start with F84 and the [language and writing tests](../android/development.md#work-on-one-keyboard-feature) in the example above.
`contracts` lists direct file references. `dependent_ids` follows those contracts downstream. Shared features or logs create no dependency.
An unmapped path fails the query. After a source edit, a valid map still prints the plan with `source_matches_snapshot: false` and exits with status 1.

`--check` validates coordinates, evidence, relationships and the digest of declared files. [Repository tests](../scripts/test-functional-tensor.py) also check registration of sources, build inputs, tools, fixtures and [test suites](../tests/README.md). Review the changes before updating `snapshot.source_sha256` with `--digest`. Product acceptance, Git status and scoring need separate review. See the [maintenance record](history/2026-12/project-maintenance.md) for the prior note.

Keep feature IDs stable. Record failures and scoped checks in [history](history/README.md) and publication details in [release records](releases/README.md). Preserve the [original network](history/2026-10/pre-reorganization/functional-network.md).
