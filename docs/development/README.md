# Developer handbook

English source · [简体中文参考](../zh-CN/development/README.md)

This handbook describes current ownership, contracts and validation workflows.
Linux continuous input is the primary native path. English completion, Chinese
Pinyin and basic Japanese Romaji share the engine; lexicon data and model adapters
evolve independently.

## Develop and validate

| Task | Guide |
| --- | --- |
| Build and run the appropriate checks | [Testing](testing.md) |
| Choose a Cargo test target | [Integration tests](../../tests/README.md) |
| Work on the Android keyboard | [Build, instrument and trace editor ownership](../../android/development.md) |
| Find an input or candidate state owner | [Architecture](architecture.md) |
| Expand vocabulary and preserve existing ordering | [Lexicon maintenance](lexicons.md) · [Language pack and AI Tune proposal](lexicons.md#language-packs-and-ai-tune-product-direction) |
| Author a language or topic pack | [Pack SDK](../../sdk/offline-packs/README.md) and [catalog](../../data/offline-packs/README.md) |
| Inspect feature routes and evidence | [Functional network](../functional-network.md) |
| Prepare Linux packages and release assets | [Packaging and data](../linux-packaging-data.md) |
| Maintain English sources and translations | [Documentation policy](documentation.md) |

## Integrations

| Boundary | Contract and status |
| --- | --- |
| Direct local/cloud model providers | [Configuration and prediction protocol](../model-providers.md) |
| Silvortex shared services | [Requirements](silvortex-service-integration.md), [application interfaces](silvortex-service-interface.md) and [LAN handoff](silvortex-lan-handoff.md) |
| LeseLang application operations | [Worker setup, portable read tasks, native queue and Assistant](leselang-integration.md) |

A registered public client is not a completed login or model integration.
The [desktop assistant](../assistant.md) proposes individual operations.
The [Android assistant](../../android/assistant.md#keyboard-settings-with-the-assistant)
can group related keyboard settings into one review. Both require an explicit
decision before applying changes.

## Validation boundaries

Ordinary builds and static checks need no personal input-method registration,
configuration changes or model service. Native tests use private sessions and
package installation tests use controlled containers. Personal desktop trials,
real model requests and publication require their own explicit scope.

Windows/macOS compile checks and experimental Android/XR/tablet code do not
establish the Linux release's level of runtime support. See [limitations](../known-limitations.md).

Current guides own instructions; [history](../history/README.md) owns dated evidence.
Keep one authoritative explanation and link it from other entry points.

Return to [development setup](../../DEVELOPMENT.md) or the [project overview](../../README.md).
