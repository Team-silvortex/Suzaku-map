# Suzaku documentation

English source · [简体中文参考](zh-CN/README.md) · [Project home](../README.md)

| Start here | What you can do |
| --- | --- |
| **[Everyday use](users/README.md)** | Type your first sentence, choose a suggestion and switch back to your usual keyboard. |
| **[Advanced use](advanced/README.md)** | Choose a model, control what it sees, revise a draft or customize the keyboard. |
| **[Developers](development/README.md)** | Build a target, trace an input event, test a change or integrate a service. |

## Use Suzaku

| Platform | First steps | If something goes wrong |
| --- | --- | --- |
| **Linux Alpha** · Ubuntu 24.04 amd64 | [Install 0.12.0](users/getting-started.md#install-or-upgrade) or [practice in the panel](users/getting-started.md#try-the-standalone-panel) before enabling IBus | [Activation and recovery](users/getting-started.md#if-something-goes-wrong) |
| **Android** · Android 10+ personal trial | [Choose a build](../android/README.md) and [try Local practice](../android/typing.md#try-the-keyboard) | [Missing suggestions or a second bubble](known-limitations.md#android-keyboard) |

You can try both keyboards offline. For optional model features, start with
[what leaves the device](privacy.md) and [how to choose a service](advanced/README.md#choose-a-model).
See [support and limitations](known-limitations.md) for other environments.

## Develop or integrate

- [Set up a checkout](../DEVELOPMENT.md) · [Build an Android trial](../android/development.md) · [Run isolated tests](development/testing.md)
- [Find the state owner](development/architecture.md) · [Model, LeseLang and Silvortex interfaces](development/README.md#integrations)
- [Maintain a guide](development/documentation.md) · [Find a translation](languages.md)

## Releases and evidence

The [release index](releases/README.md) separates **source updates** from **downloads**.
The Android changes in [0.12.4](releases/0.12.4.md) require a source build.
The current Linux download is [0.12.0](releases/0.12.0.md).
For rollback use [0.11.0](releases/0.11.0.md).

[Functional coverage](functional-network.md) maps features to their implementation.
[History and audits](history/README.md) records individual runs. Their commands,
temporary paths and results belong to the versions tested.
