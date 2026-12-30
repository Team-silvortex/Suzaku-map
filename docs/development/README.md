# Developer handbook

English source · [简体中文参考](../zh-CN/development/README.md) · [All guides](../README.md) · [Everyday use](../users/README.md) · [Advanced use](../advanced/README.md)

## Develop and validate

Start with the surface that receives the input. Reproduce the issue with a
sample draft, then follow the state to the component that can commit it.
A shared Rust engine supports different editor and permission models.

| Change | Find the owner | First check |
| --- | --- | --- |
| Linux panel, IBus keys, focus or delivery | [Host and panel](architecture.md#linux-host-and-panel) | [Build on Linux](../../DEVELOPMENT.md#build-from-the-repository-root) · [Private IBus and UI tests](testing.md#run-private-ibus-and-graphics-tests) |
| Android keyboard, page, selection or restart | [Keyboard ownership](../../android/development.md#what-survives-a-keyboard-rebuild) · [Editor and view](../../android/development.md#input-boundaries) | [One feature](../../android/development.md#work-on-one-keyboard-feature) · [All variants](../../android/development.md#check-both-trial-variants) · [Isolated emulator](../../android/development.md#validate-with-an-isolated-emulator) |
| Partial choices, revisions and requests to carry on | [Writing decisions](writing-decisions.md) | [Inspect the original editor and the draft separately](../history/2026-12/reading-and-resuming.md) |
| Predictions, chat or a pending settings change | [Model ownership](architecture.md#prediction-and-models) · [Mobile requests](../../android/development.md#mobile-chat-lifetime) | [Select a Rust suite](../../tests/README.md) · [Lese checks](leselang-integration.md#verification-entry-points) |
| Language data or ranking | [Drafts and candidates](architecture.md#drafts-and-candidates) · [Lexicon maintenance](lexicons.md) | [Vocabulary regressions](lexicons.md#run-vocabulary-regressions) |
| Optional offline pack | [Catalog](../../data/offline-packs/README.md) · [Pack SDK](../../sdk/offline-packs/README.md) | [Pack limits](../linux-packaging-data.md#pack-format-and-budgets) · [Static guards](testing.md#check-documentation-and-static-guards) |
| A guide, release note or translation | [Documentation policy](documentation.md) · [Language pairs](../languages.md) | [Link, archive and package checks](documentation.md#checks) |

For environment requirements and the full test sequence, see [testing](testing.md).
For work across surfaces, use [module ownership](architecture.md#module-ownership)
and [the functional network](../functional-network.md). The
[language pack and AI Tune proposal](lexicons.md#language-packs-and-ai-tune-product-direction)
describes future work.

If a late suggestion replaces the wrong spelling, start with
`python3 scripts/functional-tensor.py --trace F81` at the repository root.
Check [which action still owns the input](../history/2026-12/input-contracts-0.12.3.md#which-action-can-still-change-the-text)
before changing the model prompt.

## Integrations

| Interface | Contract | Boundary |
| --- | --- | --- |
| Direct providers | [Prediction protocol and adapters](../model-providers.md#prediction-protocol-and-adapter-development) · [Assistant](../assistant.md) | Keep prediction and chat grants separate. The host decides whether a result still belongs to the current edit. |
| LeseLang | [Worker and task setup](leselang-integration.md) · [Targets](leselang-integration.md#operation-catalog-and-targets) | The CLI keyboard target previews a separate state. The [phone adapter](../../android/assistant.md#keyboard-settings-with-the-assistant) reviews changes on the device. |
| Silvortex | [Requirements](silvortex-service-integration.md) · [Interfaces](silvortex-service-interface.md) · [LAN handoff](silvortex-lan-handoff.md) | Client registration, test accounts, permissions, model availability and production rollout are separate milestones. |

## Validation boundaries

- Use the private [application workflows](testing.md#run-application-workflows)
  or a disposable emulator with synthetic fields. Ordinary builds need no changes
  to a personal input session or provider account.
- For Linux distribution, [prepare packages](../linux-packaging-data.md#build-distribution-packages)
  and [check the clean installation](testing.md#build-and-validate-distribution-packages).
  Keep source checks, exact-commit CI and published assets distinct.
- [Supported environments](../known-limitations.md) distinguish the Linux Alpha,
  Android trials and desktop compile checks. Record the environment, gaps and
  original failures in [history](../history/README.md).

[Contributing](../../CONTRIBUTING.md) · [Private reports](../../SECURITY.md) · [Releases](../releases/README.md)
