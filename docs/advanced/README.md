# Advanced use

English source · [简体中文参考](../zh-CN/advanced/README.md) · [Everyday use](../users/README.md) · [All guides](../README.md) · [Developers](../development/README.md)

## Choose a model

Start with the task you want to enable. **Typing** suggests text as you write.
**Chat** responds to a message you prepare for the assistant. Each has its own
permission. You can use one service for both or choose different services.

| Goal | Linux desktop | Android online trial |
| --- | --- | --- |
| Stay offline | Leave model suggestions, cloud tasks and chat disabled. [Change local ranking and clear learned choices](../ibus-candidates.md#learn-and-clear-candidate-preferences). | Choose **Local** and keep chat off, or use the offline trial. [Local practice](../../android/typing.md) always uses the offline keyboard. |
| Use my own service | [Find a local model](../model-providers.md#use-a-local-service) or [configure a provider](../model-providers.md#configure-interactively). | [Save a key on the phone](../../android/smart-mode.md#smart-mode-with-your-own-api-key), check the model and choose **Typing** or **Chat**. |
| Check before enabling | [Check the target](../model-providers.md#check-and-test-a-cloud-target). The offline check and sample request are separate. | **Try one completion** sends a fixed sample for typing only. [Review the destination](../../android/smart-mode.md#use-different-services-for-typing-and-chat) before enabling a task. |
| Ask the assistant | [Open Assistant with F6](../assistant.md#open-the-assistant-while-typing) in the standalone panel. [Configure chat](../assistant.md#configure-and-save) there. | [Enable chat](../../android/assistant.md#enable-chat-in-suzaku-map) and tap **AI Assistant** (**Chat** on narrow keyboards) in an ordinary field. Local commands also work without a model. |

**Before sending text**, check [what the task shares](../privacy.md).
A test can cost money. Stopping a request cannot retract text already sent.
For a first test use a made-up example and keep only the task you need enabled.

## Keep writing

**On Linux**, local candidates remain available while the model works.
[Adjust the pause and deadline](../model-providers.md#choose-how-long-to-wait)
or [check prediction status](../model-providers.md#read-prediction-status).
To translate explicitly, use the panel's [Translation tool](../translation.md).
Review the result before replacing your draft. Translation shares the input
provider and its cloud consent.

**On Android**, Local and AI are separate by default. In the 0.12.6 online
trial, choose [Hybrid](../../android/smart-mode.md#hybrid-suggestions)
to use local words beside the first model suggestion. If the model is
slow, keep typing, stop waiting or choose **Local**. The spelling stays in
place. The keyboard remembers Local across restarts. Switching back to AI
leaves that spelling manual. [Request it explicitly](../../android/smart-mode.md#try-a-sentence)
or finish it to resume automatic suggestions on a fresh spelling.

| What I want on my phone | What to try |
| --- | --- |
| Fewer automatic requests | [Choose Tap only or a typing level](../../android/smart-mode.md#choose-a-typing-level). The level controls time and alternatives. |
| Compare several endings | [Open the fan](../../android/typing.md#compare-long-continuations). **Continue** makes a new request. **Previous** restores a round locally. |
| Revise a paragraph before inserting it | Open [Write](../../android/smart-mode.md#write-a-longer-draft), check [AI sees](../../android/smart-mode.md#choose-how-much-to-share), then tap to request. **Insert** writes once. |
| Dictate and refine a reply | [Speak to the assistant](../../android/assistant.md#write-and-revise-by-voice). Review each transcript or opt into sending a final transcript after a tap. |

## Customize and recover

- **Android settings.** Try [a local command or a grouped proposal](../../android/assistant.md#keyboard-settings-with-the-assistant).
  Ask “Move the keys right, show numbers and turn off vibration.” Check all
  three changes on one card. **Keep current** declines them. Manual controls
  in **Typing** and **Theme** save immediately.
- **Linux controls.** [Customize a shortcut](../shortcuts.md#customize-a-binding),
  [recover a draft](../shortcuts.md#return-to-the-original-draft) or
  [select a panel layout](../users/README.md#panel-and-tray).
- **Linux vocabulary and data.** [Add an offline pack](../linux-packaging-data.md#choose-and-manage-offline-packs),
  [back up settings](../linux-packaging-data.md#locate-and-back-up-configuration) or
  [preview a restore](../linux-packaging-data.md#preview-and-apply-a-restore).
  Check [backup exclusions](../privacy.md#local-data) before moving to a new machine.
- **Credentials.** [Android service keys](../../android/smart-mode.md#manage-the-credential)
  and the [Ubuntu keyring](../model-providers.md#ubuntu-keyring) are separate.
  Keyring and [offline transfer](../model-providers.md#offline-pairing) require a newer
  source build than the [Linux download](../releases/README.md). An imported key
  can be used independently. Read the [transfer limits](../privacy.md#model-credentials-and-offline-transfer) first.

If a feature seems missing, check [the build, field and permissions](../known-limitations.md).
For the operations an integration can propose, see [LeseLang targets](../development/leselang-integration.md#operation-catalog-and-targets).
