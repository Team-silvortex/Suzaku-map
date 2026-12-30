# Architecture and module boundaries

English source · [简体中文参考](../zh-CN/development/architecture.md) · [Developer handbook](README.md) · [Typing, revising and delegating](writing-decisions.md)

Suzaku uses a shared Rust engine for editable drafts, language conversion, and candidates. The platform host owns the final commit to an application. The panel handles input and presentation; model providers return predictions without owning keyboard events or commit authority.

## Linux input path

```text
Application keys → Linux IBus bridge → HostImeSession → Shared engine → Conversion and offline candidates
                                                            │
                                                            ├→ Bounded worker → PredictionProvider → Service adapter
                                                            │
                                                            └→ Candidate snapshot → Native panel or IBus presentation
Explicit user commit → Host rechecks the input context → IBus CommitText → Target application
```

Offline candidates are available first, and model results merge asynchronously. Edits, language changes, focus changes, and privacy boundaries cancel or invalidate older predictions. A gesture against an old candidate display cannot commit a candidate from a later refresh. Adopting a candidate into the editable draft and committing it are separate actions.

## Module ownership

| Boundary | Source entry | Responsibility |
| --- | --- | --- |
| Input engine | [Core engine](../../src/ime/core_engine.rs), [candidate actions](../../src/ime/candidates.rs) | Drafts, language registration, selection, commits and session context. The desktop panel and LeseLang select the first row when paging. Offline keyboards can browse without selecting. |
| Offline input | [OfflineSession](../../src/ime/offline.rs), [QWERTY corrections](../../src/ime/offline/typo.rs) | One draft per editor, word and sentence ranking, page-local selection, short continuations and optional corrections. The [pack preview](../../src/bin/suzaku_tool/pack.rs) uses the full list without keyboard corrections. |
| Languages | [languages](../../src/languages/mod.rs) | English completion, Chinese pinyin and Japanese romaji normalization, decoding, and language policy |
| Data contracts | [lexicon.rs](../../src/lexicon.rs), [packs](../../src/lexicon/packs.rs) | Ordered words and phrases, validation, optional packs, and startup snapshots |
| Prediction contract | [prediction](../../src/prediction/mod.rs) | Versions, request IDs, task inputs and outputs, budgets, cancellation, and typed errors |
| Model adapters | [model.rs](../../src/model.rs), [model/](../../src/model/) | Deployment configuration, discovery, HTTP protocols, and response parsing |
| Assistant task boundary | [assistant.rs](../../src/assistant.rs), [configuration](../../src/assistant/config.rs), [shared connection](../../src/model/connection.rs) | Independent model worker, private configuration persistence, RAM conversation and untrusted operation proposals in a separate window |
| Shared cloud preparation | [shared_services.rs](../../src/shared_services.rs) | Session gates, separate prediction and translation consent, and late-result rejection; the [application interfaces](silvortex-service-interface.md) are not connected to production login or input |
| LeseLang operations | [leselang.rs](../../src/leselang.rs), [registry](../../src/leselang/registry.rs), [native_session](../../src/leselang/native_session.rs), [assistant_window](../../src/bin/panel/assistant_window.rs) | [Typed catalog](leselang-integration.md), isolated drafts, and native queue; the local assistant prepares proposals, with one-time grants in the candidate panel and same-connection IBus receipts |
| Local model transport | [local_http.rs](../../src/model/local_http.rs) | Loopback URL validation, one socket request, and bounded HTTP decoding, independent of model names, deployment configuration, and cloud credentials |
| Native editor | [Editor events](../../src/ime/editor.rs), [desktop host](../../src/ime_host.rs) | Both hosts dispatch edits, selections and commits through the same lifecycle. Desktop uses absolute candidate indices and accepts an initial draft before first activation. Offline keyboards require activation and select within a page. |
| Linux native host | [linux_ibus_host.rs](../../src/platform/linux_ibus_host.rs), [IBus C bridge](../../src/linux/ibus_engine_bridge.c) | IBus lifecycle, keys, application context, and native commits |
| Panel | [panel.rs](../../src/bin/panel.rs), [panel/](../../src/bin/panel/) | GPU rendering, windows, settings, candidate gestures, on-screen keyboard, and tools |
| Theme selection | [Linux portal watcher](../../src/bin/panel/appearance.rs), [Android policy](../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuAppearance.kt) | Resolve manual, light and dark settings without changing the active editor. Both platforms use [the same guardian art](../../examples/guardian_assets.rs). |
| Shared presentation state | [Presentation](../../src/ime/presentation.rs), [labels](../../src/ime/presentation/labels.rs), [pages](../../src/ime/presentation/pages.rs), [standalone cards](../../src/ime/presentation/standalone.rs) | Format previews, map visible rows to their sources and expose theme, font and speech state without a GPU. Native pages need a complete, ordered source map. The standalone panel anchors three cards and lets the fourth follow selection. |
| Panel settings synchronization | [settings_sync.rs](../../src/bin/panel/settings_sync.rs), [app_state.rs](../../src/bin/panel/app_state.rs) | Compare, apply, and save display settings; host settings ACKs, input sessions, and rendering have separate owners |
| Platform capabilities | [platform](../../src/platform/mod.rs) | Adapter contracts, runtime capabilities, windows, and output bridges |
| Preferences and persistence | [preferences.rs](../../src/preferences.rs), [worker](../../src/preferences/worker.rs) | Candidate preferences, decay, bounded background storage, and clearing |
| Data management | [data](../../src/data.rs) | Managed paths, configuration I/O, backup and restore, and access leases |

## Drafts and candidates

`LanguageRegistry` registers `LanguagePlugin` implementations. The built-in language IDs are `en`, `zh-Hans`, and `ja`. Adding a language requires conversion rules; adding a JSON file with a matching name does not supply an input method.

Only the full candidate text can be committed. Two different edits may share a caption. Before acting, the standalone panel checks the draft, language and visible payloads. The [Android keyboard](../../android/development.md#view-and-editor-ownership) cancels gestures across edits and field changes. Its offline editor checks the spelling, language, page, slot and full text together. Lexicons supply ordered data. Languages own matching windows, pinyin decoding, romaji handling, case and prefix preservation. [Ranking](../../src/ime/candidate_mix.rs) mixes words and phrases. Corpus changes must preserve historical first choices without UI exceptions. See [shortcuts](../shortcuts.md) and [IBus candidates](../ibus-candidates.md) for key behavior.

## Prediction and models

Each [PredictionWorker](../../src/ime/prediction.rs) starts on the first eligible draft. It permits one active call, one replaceable pending draft and one result. Request numbers continue across provider changes and disable/enable cycles. The engine checks its revision before accepting a result. [Adoption](../../src/ime/adoption.rs) tracks CJK spelling boundaries separately from the [one settled list](../model-providers.md#try-a-suggestion-and-go-back) the engine may restore on explicit undo.

Changing providers cancels the old request immediately. If a provider ignores cancellation, the latest eligible draft waits for that call to return. Providers must bound their own I/O. Local input and selection remain available because the engine holds no session lock during prediction and never waits for the worker to exit. Version 1 of `PredictionProvider` returns complete draft replacement candidates.

`HttpModelProvider` maps this task to Ollama or OpenAI-compatible requests. Model name, local or cloud deployment, and HTTP format are separate choices. Local discovery prefers an installed LLaMA without requiring a particular family or version. Lexicon lookup does not call a model. The old `languages::model`, `languages::llama`, and association interfaces remain compatibility entry points.

The private `model::local_http` module owns local HTTP. `transport` selects local or cloud transport from explicit deployment configuration; `runtime` performs bounded discovery and reuses local transport directly. The root model module owns configuration and provider orchestration and re-exports `model::is_local_llm_endpoint`. Local transport reads no credentials, performs no DNS lookup, and owns no discovery, model protocol, or ranking policy.

The [prediction policy](../../src/prediction/policy.rs) allows alternative readings and protects chosen text. [Shared samples](../../tests/fixtures/typing/hybrid.json) exercise the same edits in [Android and GTK](../history/2026-12/android-hybrid.md) even when ranks differ. At confirmation each host must recheck the field, draft revision and original choice. This also applies to a stationary pointer or gaze in a future Inazuma XR host. XR input remains unverified. [TranslationProvider](../model-providers.md) shares transport with prediction and has separate budgets, cancellation and validation.

## Linux host and panel

[linux_ime_host](../../src/bin/linux_ime_host.rs) initializes packs and preferences before entering the IBus loop. The C bridge owns IBus events and application context; the Rust session owns input state. Suzaku's native panel presents candidates by default, with IBus presentation as a compatibility path. These views must not create independent drafts for the same native composition.

[linux_ime_sync](../../src/platform/linux_ime_sync.rs) and [linux_ipc](../../src/platform/linux_ipc.rs) connect the host and panel. The panel adopts host snapshots, and actions bind to the current target and displayed state. Sending text from the standalone panel also requires delivery confirmation. Failed or unknown delivery must preserve the draft. Window placement, scaling, and settings interactions belong to the panel.

The panel's `settings_sync` applies settings to the existing `PanelState`. Its private difference plan only compares current and incoming values; it creates no windows and performs no disk or model access. `app_state` retains the existing format and atomic saves, including settings-window delegation, live window scale overriding saved values, and save failure feedback. `prediction_settings::PanelImeSettingsSync` separately owns acknowledged and in-flight host settings. Copying display settings, refreshing state, or saving locally is not a native settings ACK.

The assistant accepts local deterministic slash commands and explicitly enabled model conversation; either can prepare one proposal. A separate grant in the Linux panel, which does not take focus, permits one capability once against the displayed host, context, revision, and proposal generation. Native edits use the bounded queue and authoritative `J` receipt. This path exposes no native `Commit`, shell, or CLI native-script execution.

### Lese operation admission and execution

The [registry](../../src/leselang/registry.rs) supplies typed operations to the CLI and [read tasks](../../src/leselang/interface.rs).
For every target the [authority module](../../src/leselang/authority.rs) checks the operation,
target, grant, exact argument names and types, then the revision in that order.
The [settings target](../../src/leselang/settings.rs) previews mode, language and translation choices.
Only the panel can request a host write or open the translator after review.

Admission does not execute an operation. The isolated host owns its engine,
revision increments and effect count. The native bridge observes the public
frame and rejects pending/uncertain work before admission; it alone owns edit
preparation, revocation and receipt validation. Revision exhaustion stays with
each mutation owner, so revision-fenced reads remain valid at `u64::MAX`.
The session queue still owns background I/O and its absolute deadline. Sharing
the policy does not share drafts, attach CLI scripts to IBus or grant authority.

## Android input path

The [service](../../android/development.md#view-and-editor-ownership) owns the field, connection and delivery.
Repeated activation keeps the draft. Deactivation discards any unclaimed commit.
The [JNI adapter](../../src/platform/android_jni_bridge/session.rs) maps languages and pages.
Load optional packs before creating or warming the offline session. Collect a prepared chunk once.

See [what survives a keyboard rebuild](../../android/development.md#what-survives-a-keyboard-rebuild) for the boundaries between the service, the current dock and native candidates.

| Path | Who decides |
| --- | --- |
| [Typing](../../android/development.md#smart-completion-and-settings) | Editor policy decides which sources are allowed. Local, AI and Hybrid retain the owner of each choice and reject results for an old field or spelling. |
| [Assistant](../../android/development.md#mobile-chat-lifetime) | Chat has a separate message and grant. The phone validates a proposed group and checks the preference revision again when the user approves it. |
| [Keyboard CLI](leselang-integration.md#operation-catalog-and-targets) | The CLI previews a change against isolated state. Test actual persistence on Android. |

## Assistant conversation and model configuration

The desktop panel routes conversation to an independent model worker and [slash commands](../assistant.md#review-input-completion-on-linux) locally.
Each reply can propose at most one operation. Approval stays with the owner.
In `coverage`, `assistant_model=true` describes the compiled adapter. Check configuration and runtime acceptance separately. `native_cli_scripts` remains false.

`ModelConnection` shares only recipient identity, including local or cloud scope, protocol,
endpoint, model ID and a credential reference (environment variable or Linux keyring slot).
Converting input settings leaves out the prompt, consent and task budgets.
Pure validation reads no credential values.

`AssistantConfig` independently controls enablement, cloud consent and request
policy. Its default is disabled, no connection and no consent. Policy defaults
are 30 seconds and 1024 output tokens, independently configurable within the
assistant's own limits. Changing a connection revokes previous assistant cloud
consent. Sharing a service never means sharing a conversation or granting a
second task permission. Silvortex's existing candidate/translation permissions
do not authorize a future assistant gateway request.

Check a desktop assistant file offline from the repository root.

```sh
target/debug/suzaku_tool assistant template
target/debug/suzaku_tool assistant check /absolute/path/to/assistant.json
```

`template` prints disabled defaults. `check` reads only the selected bounded UTF-8 regular file.
It rejects duplicate, unknown and raw-key fields or invalid connections. Neither command prints
connection details, reads credentials, contacts a service, saves settings or configures the GUI.

`AssistantSession` owns one pending task and a RAM conversation separate from the IME.
Each single-use `AssistantTask::run` calls the supplied `AssistantProvider` synchronously
with the chosen connection. `AssistantRuntime` runs construction and HTTP I/O on one
background thread with bounded job and completion channels. Reopening reuses the worker.
Cancelled tasks occupy their slot until drained. Shutdown revokes the lease and disconnects
the queue without making the UI wait for an unresponsive provider.

`HttpAssistantProvider` adapts the existing local/cloud HTTP transport to the
assistant contract. It requires an explicit model, performs no discovery or
retry, and caps the serialized request at 32 KiB, HTTP response at 128 KiB and
inner result at 16 KiB. Provider envelopes cannot supply tool authority. A
strict inner object contains only `message` and `proposal`; duplicate/unknown
fields, tool calls, refusals, truncated or non-text responses are rejected.

The window edits assistant settings independently. Copying the input connection
copies identity, not consent or budgets. Cloud consent can only be granted for
the applied, displayed recipient; unsaved changes must first be applied.
The [controller](../../src/bin/panel/assistant_view.rs) clears the proposal and [transcript](../../src/bin/panel/assistant_view/history.rs) on configuration changes.
Closing clears the conversation and keeps the storage worker. The [scene](../../src/bin/panel/assistant_view/scene.rs) owns layout and painting.

`AssistantConfigStore` saves version-1 JSON up to 16 KiB in `assistant.json` beside the
IME settings. A cooperative lock and a comparison against the bytes last read protect
external edits. Writes use private atomic replacement and directory synchronization.
Explicitly clear malformed small files before saving. Unsafe, unreadable and oversized
files block loading. Conversation and credential values stay out of the file.
Backup and restore cover only IME and panel settings.

The settings worker handles one operation at a time. It loads on first open, saves
explicit changes and reports durability separately from model status. Reload and clear
invalidate dialogue and proposals even for the same recipient. Loading starts disabled.
The event loop polls pending storage after the window closes. Shutdown waits up to two
seconds and warns if durability is unconfirmed. Forced exit or power loss can lose a save.

Queue time counts toward the deadline. Check cancellation before and after the provider
and before accepting a reply. Clear, close, configuration changes and revocation invalidate
old results. Foreign replies cannot replace pending work. A provider may ignore cancellation.
The service may still execute or bill a timed-out request. There is no automatic retry.

Requests contain only explicitly supplied assistant messages, with at most 16
messages and 16 KiB of text. User messages allow 1024 Unicode scalars/4096 bytes;
assistant replies allow 2000 scalars/8192 bytes. Accepted RAM history is bounded
by the request plus one reply (24 KiB); the next request removes complete old
turns to fit its own budget. Nothing automatically imports input drafts,
candidate context, surrounding application text or account state.

Raw proposal validation retains canonical scalar data. The shared
[operation preparation](../../src/assistant/operations.rs) additionally checks
presentable shapes and candidate indices 0–31 before a task reply enters history.
HTTP proposal discovery and panel commands use that same policy; preparation is
not a grant or a live candidate-availability check. The immutable prepared value
contains no host, context or revision. The owner supplies the current revision,
requires a fresh one-time grant and validates the authoritative native receipt.
Model output cannot authorize Lese/native execution or silently enter the draft.
Operation results are not silently added to model context. History paging keeps
full replies readable. Multistep scripts and automatic commits remain excluded.
See the [assistant guide](../assistant.md), [original task contract](../history/2026-12/assistant-task-contract.md),
[window checks](../history/2026-12/assistant-model-window.md) and
[shared preparation record](../history/2026-12/assistant-operation-preparation.md) for scoped evidence.

## Data and privacy

Built-in JSON is embedded with `include_str!`, then validated and cached on first use. Optional packs form an immutable process snapshot at startup. Lexicon lookup reads neither disk nor network; installing a pack does not replace the running index. Packs contain data, not executable scripts or dynamic libraries. See [lexicon maintenance](lexicons.md).

Candidate preferences are independent of model configuration. A background worker handles file I/O using private paths and a single-writer lease. Storage failure preserves in-memory candidates without blocking typing. Preference fingerprints remain sensitive even without stored plaintext. Focus and privacy boundaries also clear commit context; password and PIN fields bypass ordinary candidates and models. See [privacy](../privacy.md) and [data management](../linux-packaging-data.md) for paths, clearing, and cloud consent.

## Further investigation

The [functional network](../functional-network.md) connects capabilities, implementations, and evidence. The [testing guide](testing.md) explains how to verify these boundaries independently. Earlier architecture notes remain in the [development archive](../history/2026-10/pre-reorganization/development.md); they do not establish current platform maturity or performance commitments.
