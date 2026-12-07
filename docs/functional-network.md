# Functional network and maturity index

English source · [简体中文参考](zh-CN/functional-network.md)

Use this index to find the owner, implementation, and verification entry point for a capability. [functional-tensor.json](functional-tensor.json) holds the complete maturity coordinates and recorded evidence. The [architecture guide](development/architecture.md) explains module boundaries, and the [testing guide](development/testing.md) explains runtime checks.

This English guide provides the canonical interpretation of the network. The tensor retains legacy-language labels and evidence strings for traceability; stable A, F, and implementation IDs connect it to the English descriptions here. Translation does not change scores or historical evidence.

The latest representative published delivery is [0.11.0, build 59](releases/0.11.0.md), including independent assistant conversation, saved configuration, LeseLang application operations and English-default documentation. [0.10.6](releases/0.10.6.md) is the direct rollback; [0.10.2](releases/0.10.2.md) remains an older reference. Batch lexicon changes, older test results, and early network snapshots remain in the [network archive](history/2026-10/pre-reorganization/functional-network.md) and [historical tensor](history/2026-10/pre-reorganization/functional-tensor.json).

See [interface languages](interface-languages.md) for eight-language UI behavior. Historical coverage is recorded in [localization](history/2026-10/interface-localization.md), [input diagnostics](history/2026-10/interface-diagnostics.md), [feedback usability](history/2026-10/feedback-usability.md), and [report details](history/2026-10/report-details.md). More translations or automation do not automatically raise maturity scores.

## Current capability index

The tensor contains 10 architecture domains, 71 features, 51 implementation slices, and 81 populated associations. Each association has four maturity slots, producing 324 COO records, not 324 separate features. Feature IDs remain stable; several architectures and implementations can contribute to one feature.

### Reading the four axes

`T[a, f, i, m] = 0..4 | null` indexes architecture, feature, implementation, and maturity dimension. JSON groups records by `(a,f,i)` with `m=[I,T,V,O]`. Implementations identify platform scope, source, and tests; associations carry limitations and evidence.

| Dimension | Assessment | Interpretation |
| --- | --- | --- |
| I Implementation | Connected interfaces, real paths, and failure handling | A source-level path is not complete product acceptance |
| T Automated regression | Static/unit entry points through recorded focused runs | A past run covers its date, code, and test scope only |
| V Real environment acceptance | Platforms, applications, devices, and sustained use | All current cells are `null`; isolated tests do not establish user acceptance |
| O Delivery readiness | Build, maintenance, artifacts, upgrade, and rollback | Exact-version receipts do not automatically cover every implementation slice |

Scores are human ordinal assessments, not probabilities or completion percentages. Do not average them or use I/T to offset V/O gaps. Missing coordinates mean unlisted or inapplicable, not zero. `null` at an existing coordinate means unknown, not failure. `parents` describes feature decomposition, not execution order. Schema v1 cannot validate exact-snapshot acceptance and therefore forbids I4, T4, V>0, and O≥3. Publishing a release does not raise scores automatically.

### Architecture slices

| Architecture | Responsibility | Typical features |
| --- | --- | --- |
| A01 Linux native input and host | Events, input-purpose routing, drafts, commits, host confirmation | F08–F15, F42, F69 |
| A02 Engine, state, and candidate policy | Composition, mixing, budgets, preferences, shortcuts | F20–F21, F65–F66, F68–F69 |
| A03 Languages and offline lexicons | EN/ZH/JA, bounded long drafts, lexicons, packs | F15–F19, F57–F59, F64, F67 |
| A04 Models and asynchronous tasks | Configuration/consent, discovery, cancellation, validation, fallback | F22–F28, F34 |
| A05 IPC and companion consistency | Snapshots, actions, ACKs, target revisions, display leases | F14, F29–F30, F65 |
| A06 Panel interactions and tools | Standalone editing, handwriting, speech, result adoption, LeseLang workflows and assistant task preparation | F31–F35, F70–F71 |
| A07 Presentation, windows, and localization | Windows, appearance, pagination, placement, bottom layout | F05, F13, F36–F41, F60–F62 |
| A08 Configuration, data, and persistence | Asynchronous saves, paths, backup, restore, locks | F42–F49 |
| A09 Lifecycle, operations, and delivery | Single instance, activation/release, exit, diagnostics, distribution | F01–F04, F06–F07, F50–F53 |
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
| [leselang](../src/leselang.rs) | Official worker v4 scalar host, shared admission policy, isolated tasks, typed native bridge and revision-fenced candidate reads | [Explicit integration](development/leselang-integration.md); [admission and execution stay separate](development/architecture.md#lese-operation-admission-and-execution), CLI scripts stay isolated, and panel commands require a one-time native grant |

`suzaku_map::model` is the canonical model API. `languages::model` is a compatibility re-export; private [model/legacy.rs](../src/model/legacy.rs) supports the old association interface and English factory. `model/translation.rs` implements HTTP translation. Shared deployment does not merge the prediction and translation task contracts.

[Model services](model-providers.md) covers offline cloud preflight, explicit one-shot requests, and protocol profiles. The [API configuration record](history/2026-11/model-api-configuration.md) records an official English request, its scope and latency, explicit low-reasoning profiles, and Sol/Astra three-language checks. A sample within a 5000 ms budget does not establish default interactive latency, general quality, or everyday host acceptance. Later narrow fixes cover untyped Japanese noun extensions and in-flight cloud cancellation.

Settings guidance and `model guide` share eight-language read-only instructions. `model paths` reads no files. Only explicit `model check --credentials` checks current-process credential format; it does not inspect host credentials or keyrings. `model setup` provides offline terminal configuration, previews before explicit save, and rejects concurrent changes. It grants no consent, reads no secret values, and calls no service. Host credential injection and tray reload remain separate; this is not a graphical field editor.

Standalone-panel model status comes from its own prediction state and redraws after failures even if candidates stay the same. The IBus tray shows host snapshots on demand. Local reweighting of the same text is not a new AI result, and private-context Disabled is not Waiting for input. Model refresh invalidates old panel presentation; numeric adoption and Enter wait for valid rendering and do not queue replay. Enter uses an explicit selection when present, otherwise the primary candidate. Failed sends preserve the draft rather than sending a different candidate.

Standalone-panel D/R debug signals synchronize candidates and presentation without replaying drafts or cancelling translation. Repeated calibrated signals preserve state; native contexts receive no replacement. Initial calibration and active-plugin changes still require refresh rather than inferring no change from equal snapshots.

Offline packs remain under `lexicon::packs`: `format` validates, `catalog` merges, `store` manages registry transactions, and `runtime` freezes process snapshots. The optional catalog has 25 packs: EN 8, ZH 8, JA 9. At most 16 may be installed, including disabled packs. Browsing is not installation. Host and panel each require a normal restart to load changes. See [offline packs](../data/offline-packs/README.md) and the [SDK](../sdk/offline-packs/README.md).

[Cargo features](../Cargo.toml) use `default = []` and `linux-ibus → gpu`; [build.rs](../build.rs) compiles platform bridges. The library and offline tools support `--no-default-features`. Shared font, theme, and speech state do not depend on rendering, with compatible GPU re-exports. CI retains `--all-features` gates and additionally checks GPU-free builds. This does not establish native runtime acceptance or a split into independent crates.

## Runtime routes

The main cycle is input events → continuous draft → local candidates → optional model additions → adopt and continue, or explicitly commit. Local candidates are synchronous, not loaded only after network failure. Model results must pass request correlation, cancellation, protected-text, and budget checks. The host owns native drafts; the panel owns standalone drafts. Display leases coordinate presentation without transferring draft ownership.

Solid edges show implemented logical routes; dashed edges show optional model requests. This is not a complete call graph. The [standalone graph](functional-network.mmd) is identical to the embedded graph. LeseLang and platform-preview boundaries are described separately above and in their guides.

```mermaid
flowchart TB
    APP["Target application / physical keyboard"]
    INPUT["IBus host: events, privacy gate, continuous draft"]
    CORE["Host engine: EN/ZH/JA plugins, word and phrase candidates, ranking"]
    PREF["F66 Memory preferences: bounded fingerprint frequency and decay"]
    PREFIO["F69 Linux host: background preference storage and clear confirmation"]
    PREFFILE["Local preference file: fingerprints, counts, key; sensitive data"]
    CAND["IBus preedit and candidate bar"]
    IPC["Per-user Unix channel: snapshots, actions, acknowledgments"]
    PANEL["Floating panel / on-screen keyboard / floating ball"]
    LOCAL["Standalone panel editing: separate engine and candidates"]
    TOOLS["Translation / limited handwriting / simulated speech"]
    MODEL["Optional HTTP provider: local or explicitly authorized cloud"]
    TRAY["Tray / lifecycle controller"]
    SERVICE["Registered user service"]
    IMESET["Input language and model settings"]
    UISET["Appearance, interaction, and interface language settings"]
    DATA["Configuration backup / restore preview"]
    PACKAGE["Linux package: program files only"]
    PACKSDK["25 optional language/topic packs and data-only SDK"]
    PACKSTORE["Pack CLI: validation, enable/disable, atomic registry"]
    PACKSNAP["Frozen startup lexicon: built-ins and bounded extensions; bad packs isolated"]
    LONG["F64 Local EN/ZH long-draft completion: exact literal prefix"]
    BUDGET["F65 Actual candidate list: per-item and whole-frame byte budgets"]
    LEASE["F29 Rendered revision lease; expiry restores system candidates"]
    PAGING["F60 Custom six-slot paging and full candidate actions"]
    PLACE["F61 Caret placement / F62 bottom overlay layout"]
    AUTO["F63 Startup platform detection; explicit choice takes priority"]

    APP -->|Input events| INPUT
    INPUT -->|Current draft| CORE
    CORE -->|Confirmed retained choices| PREF
    PREF -->|Reweight existing candidates; disabled in private fields| CORE
    PREF -->|Bounded snapshot; background save| PREFIO
    PREFIO -->|Startup restore / memory clear| PREF
    PREFIO -->|Asynchronous atomic save / file clear| PREFFILE
    PREFFILE -->|Bounded read; memory fallback on error| PREFIO
    INPUT -->|Startup, exit, and status confirmation| PREFIO
    TRAY -->|Request clear; confirm after completion ACK| PREFIO
    CORE -->|Candidates and selection| CAND
    CORE -->|Beyond the short-draft window| LONG
    LONG -->|Generate safe tail and restore prefix| CORE
    CORE -->|After local/model preference ranking| BUDGET
    BUDGET -->|Actual list matches full payloads| IPC
    CAND -->|Adopt and continue writing| INPUT
    CAND -->|Enter or primary-button commit request| INPUT
    INPUT -->|Explicit full-payload commit| APP
    INPUT -->|Current public snapshot| IPC
    IPC -->|Mirror| PANEL
    PANEL -->|Actually rendered revision| LEASE
    LEASE -->|Coordinate display only; no draft change| CAND
    PANEL -->|Current page and busy state| PAGING
    PAGING -->|Page slot to revision-bound actual index| IPC
    IPC -->|Public caret rectangle; no surrounding text| PLACE
    AUTO -->|Default follow-caret or bottom suggestion| PLACE
    UISET -->|Manual layout override| PLACE
    PLACE -->|Window geometry, not input state| PANEL
    PANEL -->|Revision-bound action or standalone text send| IPC
    IPC -->|Validate, execute, acknowledge| INPUT
    PANEL -->|Enter standalone editing| LOCAL
    LOCAL -->|Send candidate after target confirmation| IPC
    PANEL -->|Explicit tool use| TOOLS
    TOOLS -->|Return to draft without automatic commit| PANEL
    CORE -.->|PredictionProvider: enabled prediction| MODEL
    LOCAL -.->|PredictionProvider: enabled prediction| MODEL
    TOOLS -.->|TranslationProvider: explicit translation| MODEL
    PANEL -->|Startup and exit events| TRAY
    TRAY -->|Ready startup / safe stop| SERVICE
    SERVICE -->|Run host| INPUT
    TRAY -->|Repair only empty input source after same-bus host replacement| INPUT
    TRAY -->|Language or prediction settings| IMESET
    INPUT -->|Ctrl+Shift+Space EN/ZH switch| IMESET
    IMESET -->|Load / apply after asynchronous save| CORE
    IMESET -->|Model configuration| MODEL
    IMESET -->|Standalone editing configuration| LOCAL
    UISET -->|Layout, theme, font, localization| PANEL
    DATA -->|Backup / explicit restore| IMESET
    DATA -->|Backup / explicit restore| UISET
    PACKAGE -->|Supply host files without registration or startup| INPUT
    PACKAGE -->|Supply launcher| PANEL
    PACKAGE -->|Include SDK/examples; no personal pack installation| PACKSDK
    PACKSDK -->|Explicit user installation| PACKSTORE
    PACKSTORE -->|Read at next startup; no hot reload| PACKSNAP
    PACKSNAP -->|Host process snapshot| CORE
    PACKSNAP -->|Separate panel process snapshot| LOCAL
```

Numeric selection and Space adopt or continue editing. Enter or the primary candidate button requests a commit. The host sends full text, never reconstructed truncated labels. Enqueueing, ACKs, and model results do not establish that the target application saved the text. Linux preference I/O belongs to the host and background worker; fingerprint files containing a key remain sensitive, and clearing requires completion confirmation.

## Feature groups and implementation entry points

The table covers F01–F71. Groups are navigation aids, not a one-to-one mapping to the architecture axis. Query `--slice F<number>` for exact implementation scope, scores, and evidence. F70 retains its original isolated-workflow assessment; later native-queue and assistant checks do not automatically expand that recorded score or evidence scope. F71 separately records the connected but limited assistant window: independent persistent configuration, RAM conversation, synthetic service checks and one-operation proposals, not real-model or personal-input acceptance.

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
| | F10 Continuous raw draft | [host](../src/ime_host.rs); spaces/punctuation do not implicitly commit |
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
| Models and tasks | F22 Model settings and cloud consent | [model](../src/model.rs); no silent switch to cloud |
| | F23 Local model discovery | [runtime](../src/model/runtime.rs); discovery does not prove timely generation |
| | F24 Model status and explicit probes | [model CLI](../src/bin/suzaku_tool/model.rs); status differs from a real request |
| | F25 Explicit local warmup | Same module; user-triggered |
| | F26 Debounce and stale-task cancellation | [prediction](../src/ime/prediction.rs); old results cannot replace new drafts |
| | F27 Output validation and merge | [protocol](../src/prediction/mod.rs); structure does not prove semantic quality |
| | F28 Failure, disablement, privacy fallback | [transport](../src/model/transport.rs); local input continues |
| Panel and tools | F29 Native mirror and system fallback | [display lease](../src/bin/panel/native_presentation.rs); invalid leases restore system display |
| | F30 On-screen typing and ACK barrier | [native_typing](../src/bin/panel/native_typing.rs); await the complete host result |
| | F31 Standalone editing and confirmed send | [controller](../src/bin/panel/controller.rs); preserve draft on failure |
| | F32 Limited handwriting and adoption | [handwriting](../src/bin/panel/handwriting.rs); not general OCR |
| | F33 Speech and transcription adoption | [Linux bridge](../src/linux/speech_bridge.c); Linux remains simulated |
| | F34 Eight-language model translation | [translation](../src/languages/translation.rs); requires a model, no offline lexicon translation |
| | F35 Tool adoption, cancellation, invalidation | [tool control](../src/bin/panel/translation.rs); adoption is not commit |
| Presentation and settings | F36 Scaling and window adaptation | [windowing](../src/bin/panel/windowing.rs); geometry and hit testing stay synchronized |
| | F37 Background drag and edge snapping | [controller](../src/bin/panel/controller.rs); controls are not drag backgrounds |
| | F38 Suzaku and other themes | [brand](../src/ime/gpu/brand.rs); independent of input language |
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
| Delivery and other platforms | F50 Linux package build | [package-linux](../scripts/package-linux.sh); no models or personal data |
| | F51 Package content and links | [package checks](../scripts/test-linux-package.sh); SHA256 is not an origin signature |
| | F52 Install, register, upgrade, remove | [registration](../src/platform/linux_ime_command.rs); installation does not activate |
| | F53 Layered CI and release gates | [CI](../.github/workflows/ci.yml); exact commits and scoped acceptance |
| | F54 Experimental macOS IMK | [macOS](../src/platform/macos_ime.rs); separate native acceptance required |
| | F55 Windows TSF placeholder | [Windows](../src/platform/windows_ime.rs); no complete native commit path |
| | F56 Experimental Android IME | [Android](../android/README.md); separate policy and acceptance |
| Offline packs | F57 Pack contract and small SDK | [SDK](../sdk/offline-packs/suzaku_pack.py); data only |
| | F58 Pack installation and registry transactions | [pack CLI](../src/bin/suzaku_tool/pack.rs); explicit enablement and atomic persistence |
| | F59 Frozen startup extensions | [packs/runtime](../src/lexicon/packs/runtime.rs); restart each process |
| Cross-cutting capabilities | F60 Native paging and six-slot actions | [candidate scene](../src/ime/gpu/panel_scene_native_candidates_block.rs); actual page-relative indices |
| | F61 Caret following and screen avoidance | [native_position](../src/bin/panel/native_position.rs); monitor bounds, not work area |
| | F62 Bottom screen layout | [bottom_layout](../src/bin/panel/bottom_layout.rs); overlay without system-reserved space |
| | F63 Platform detection and automatic layout | [panel_layout](../src/platform/panel_layout.rs); manual override wins |
| | F64 Local EN/ZH long-draft continuation | [draft](../src/languages/draft.rs); preserve full prefix; excludes Japanese long drafts |
| | F65 Candidate bytes and index consistency | [companion](../src/ime/companion.rs); trim actual lists, not labels alone |
| | F66 Preference frequency, decay, clearing | [preferences](../src/preferences.rs); reweight existing candidates only |
| | F67 Lexicon and algorithm separation | [lexicon](../src/lexicon.rs); finite fallback, not model-quality evidence |
| | F68 Ergonomic shortcuts and chords | [shortcuts](shortcuts.md); focused context, not global monitoring |
| | F69 Preference persistence and restore | [persistence](../src/ime_host/persistence.rs); Linux persists by default; other hosts remain in memory |
| LeseLang | F70 Controlled isolated-draft workflow | [integration](development/leselang-integration.md); CLI worker scripts remain isolated; the separate panel assistant prepares one operation for an explicit native grant, without running scripts or committing text |
| Assistant | F71 Model-neutral conversation and proposal tasks | [task boundary](development/architecture.md#assistant-conversation-and-model-configuration); independent persistent configuration, RAM conversation, bounded background HTTP and single-use native proposals; real-model and Silvortex assistant acceptance pending |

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
| Model quality | [explicit live-model tests](../scripts/test-linux-model-live.py) | Real requests and adoption; synthetic servers/offline fallback do not replace quality acceptance |

## Querying and maintenance

Run from the repository root:

```bash
python3 scripts/functional-tensor.py --check
python3 scripts/functional-tensor.py --slice F60
python3 scripts/functional-tensor.py --slice A05
python3 scripts/functional-tensor.py --slice chinese
python3 scripts/functional-tensor.py --coo
python3 scripts/test-functional-tensor.py
```

`--check` validates references, coordinates, scores, paths, and the source digest. It runs no product tests and does not judge human assessments. After source changes, review affected implementations, limitations, and evidence before using `--digest` to update `snapshot.source_sha256`. The digest covers registered source/test paths only, not the entire repository or a clean Git state.

Retain stable feature IDs and historical failures. Reuse an existing ID when appropriate, or append a new one when necessary. The graph records logical routes; execution history belongs in the [archive](history/2026-10/pre-reorganization/functional-network.md), and deliveries in [release records](releases/README.md), rather than appending batch logs here.
