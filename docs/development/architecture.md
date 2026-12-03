# Architecture and module boundaries

English source · [简体中文参考](../zh-CN/development/architecture.md)

Suzaku uses a shared Rust engine for editable drafts, language conversion, and candidates. The platform host owns the final commit to an application. The panel handles input and presentation; model providers return predictions without owning keyboard events or commit authority.

## Main input path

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
| Input engine | [core_engine.rs](../../src/ime/core_engine.rs) | Drafts, language registration, candidates, selection, commits, and session context |
| Languages | [languages](../../src/languages/mod.rs) | English completion, Chinese pinyin and Japanese romaji normalization, decoding, and language policy |
| Data contracts | [lexicon.rs](../../src/lexicon.rs), [packs](../../src/lexicon/packs.rs) | Ordered words and phrases, validation, optional packs, and startup snapshots |
| Prediction contract | [prediction](../../src/prediction/mod.rs) | Versions, request IDs, task inputs and outputs, budgets, cancellation, and typed errors |
| Model adapters | [model.rs](../../src/model.rs), [model/](../../src/model/) | Deployment configuration, discovery, HTTP protocols, and response parsing |
| Shared cloud preparation | [shared_services.rs](../../src/shared_services.rs) | Session gates, separate prediction and translation consent, and late-result rejection; the [application interfaces](silvortex-service-interface.md) are not connected to production login or input |
| LeseLang operations | [leselang.rs](../../src/leselang.rs), [registry](../../src/leselang/registry.rs), [native_session](../../src/leselang/native_session.rs), [assistant_window](../../src/bin/panel/assistant_window.rs) | [Typed catalog](leselang-integration.md), isolated drafts, and native queue; the local assistant prepares proposals, with one-time grants in the candidate panel and same-connection IBus receipts |
| Local model transport | [local_http.rs](../../src/model/local_http.rs) | Loopback URL validation, one socket request, and bounded HTTP decoding, independent of model names, deployment configuration, and cloud credentials |
| Host session | [ime_host.rs](../../src/ime_host.rs) | Shared engine and platform event bridge, session state, and FFI |
| Linux native host | [linux_ibus_host.rs](../../src/platform/linux_ibus_host.rs), [IBus C bridge](../../src/linux/ibus_engine_bridge.c) | IBus lifecycle, keys, application context, and native commits |
| Panel | [panel.rs](../../src/bin/panel.rs), [panel/](../../src/bin/panel/) | GPU rendering, windows, settings, candidate gestures, on-screen keyboard, and tools |
| Shared presentation state | [presentation.rs](../../src/ime/presentation.rs) | Theme, font, and speech state without GPU dependencies; existing GPU paths remain re-exports |
| Panel settings synchronization | [settings_sync.rs](../../src/bin/panel/settings_sync.rs), [app_state.rs](../../src/bin/panel/app_state.rs) | Compare, apply, and save display settings; host settings ACKs, input sessions, and rendering have separate owners |
| Platform capabilities | [platform](../../src/platform/mod.rs) | Adapter contracts, runtime capabilities, windows, and output bridges |
| Preferences and persistence | [preferences.rs](../../src/preferences.rs), [worker](../../src/preferences/worker.rs) | Candidate preferences, decay, bounded background storage, and clearing |
| Data management | [data](../../src/data.rs) | Managed paths, configuration I/O, backup and restore, and access leases |

## Drafts and candidates

`LanguageRegistry` registers `LanguagePlugin` implementations. The built-in language IDs are `en`, `zh-Hans`, and `ja`. Adding a language requires conversion rules; adding a JSON file with a matching name does not supply an input method.

Candidates carry text, a display label, type, source, and local score. Display numbers, badges, and annotations are not part of the committed text. Lexicons supply ordered data. Matching windows, pinyin decoding, romaji handling, case, and prefix preservation belong to language implementations; [candidate_mix.rs](../../src/ime/candidate_mix.rs) mixes word and phrase candidates. Corpus expansion must preserve these contracts rather than change historical first choices or add UI exceptions. See [shortcuts](../shortcuts.md) and [IBus candidates](../ibus-candidates.md) for key behavior.

## Prediction and models

The engine's [PredictionWorker](../../src/ime/prediction.rs) has one replaceable pending slot and one result slot. Model execution does not hold the engine session lock. A local revision barrier is independent of the request ID returned by the provider. Version 1 of `PredictionProvider` returns complete draft replacement candidates, not appended tokens, arbitrary range edits, or tool calls.

`HttpModelProvider` maps this task to Ollama or OpenAI-compatible requests. Model name, local or cloud deployment, and HTTP format are separate choices. Local discovery prefers an installed LLaMA without requiring a particular family or version. Lexicon lookup does not call a model. The old `languages::model`, `languages::llama`, and association interfaces remain compatibility entry points.

The private `model::local_http` module owns local HTTP. `transport` selects local or cloud transport from explicit deployment configuration; `runtime` performs bounded discovery and reuses local transport directly. The root model module owns configuration and provider orchestration and re-exports `model::is_local_llm_endpoint`. Local transport reads no credentials, performs no DNS lookup, and owns no discovery, model protocol, or ranking policy.

The protocol still shares language prefix and prompt policies; it is not a fully language-independent crate. Explicit translation uses a separate `TranslationProvider` while sharing service configuration and transport. Prediction and translation retain separate budgets, cancellation behavior, and validation. See [model services](../model-providers.md).

## Linux host and panel

[linux_ime_host](../../src/bin/linux_ime_host.rs) initializes packs and preferences before entering the IBus loop. The C bridge owns IBus events and application context; the Rust session owns input state. Suzaku's native panel presents candidates by default, with IBus presentation as a compatibility path. These views must not create independent drafts for the same native composition.

[linux_ime_sync](../../src/platform/linux_ime_sync.rs) and [linux_ipc](../../src/platform/linux_ipc.rs) connect the host and panel. The panel adopts host snapshots, and actions bind to the current target and displayed state. Sending text from the standalone panel also requires delivery confirmation. Failed or unknown delivery must preserve the draft. Window placement, scaling, and settings interactions belong to the panel.

The panel's `settings_sync` applies settings to the existing `PanelState`. Its private difference plan only compares current and incoming values; it creates no windows and performs no disk or model access. `app_state` retains the existing format and atomic saves, including settings-window delegation, live window scale overriding saved values, and save failure feedback. `prediction_settings::PanelImeSettingsSync` separately owns acknowledged and in-flight host settings. Copying display settings, refreshing state, or saving locally is not a native settings ACK.

The local assistant accepts deterministic slash commands and prepares one proposal. It has no connected model. A separate grant in the Linux panel, which does not take focus, permits one capability once against the displayed host, context, revision, and proposal generation. Native edits use the bounded queue and authoritative `J` receipt. This path exposes no native `Commit`, shell, or CLI native-script execution.

Platform adapters include macOS, Windows, and Android entry points, but Linux is the current release and primary runtime test target. A capability matrix, interface, or successful cross-compilation does not establish native runtime acceptance on another platform.

## Data and privacy

Built-in JSON is embedded with `include_str!`, then validated and cached on first use. Optional packs form an immutable process snapshot at startup. Lexicon lookup reads neither disk nor network; installing a pack does not replace the running index. Packs contain data, not executable scripts or dynamic libraries. See [lexicon maintenance](lexicons.md).

Candidate preferences are independent of model configuration. A background worker handles file I/O using private paths and a single-writer lease. Storage failure preserves in-memory candidates without blocking typing. Preference fingerprints remain sensitive even without stored plaintext. Focus and privacy boundaries also clear commit context; password and PIN fields bypass ordinary candidates and models. See [privacy](../privacy.md) and [data management](../linux-packaging-data.md) for paths, clearing, and cloud consent.

## Further investigation

The [functional network](../functional-network.md) connects capabilities, implementations, and evidence. The [testing guide](testing.md) explains how to verify these boundaries independently. Earlier architecture notes remain in the [development archive](../history/2026-10/pre-reorganization/development.md); they do not establish current platform maturity or performance commitments.
