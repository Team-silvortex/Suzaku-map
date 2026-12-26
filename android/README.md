# suzaku-map for Android

An experimental system keyboard for Android 10 and newer. The app includes
an Android input method service, a setup screen and the same Rust offline
word and sentence engine used by the desktop project. Linux remains the
release platform.

## Personal preview and model credentials

Install **suzaku-map** for the normal trial. The optional offline build
can coexist with it. Each has its own keyboard, local settings and Android
Keystore storage. Credentials and consent stay separate.

| App | Gradle task | Application ID suffix | Internet permission |
| --- | --- | --- | --- |
| suzaku-map | `:app:assembleOnline` | `.online` | Smart completion and assistant chat each require consent |
| suzaku-map · Offline | `:app:assemblePreview` | `.preview` | Absent |

From this directory run
`SUZAKU_ANDROID_ABIS=arm64-v8a,x86_64 ./gradlew :app:assembleOnline`.
Find the APK in `app/build/outputs/apk/online/`. For a second, offline APK,
run the preview task and look in `app/build/outputs/apk/preview/`.
Both use the source version and a local development certificate and exclude
debugging and test editors. Keep that certificate for updates. These are
personal trials. Do not present them as store releases.

Keep another keyboard enabled while testing. Open suzaku-map, enable it
in Android's keyboard settings, select it, then try the unsaved practice
field. Tap the language key to swap the last two languages. Hold it to
choose **EN**, **中** or **日**. Changing languages preserves the spelling
and cancels held keys, including a repeating Backspace. The assistant
keeps a separate language pair while it is open.

To read setup in English or Simplified Chinese, choose the app language
in Android settings on Android 13 and newer. Both translations ship with
the keyboard. The [Android language picker](https://developer.android.com/guide/topics/resources/app-languages)
changes the interface, leaving the keyboard's input language alone.

## Choose a guide

| I want to… | Start here |
| --- | --- |
| Type, switch keyboards or recover a local conversion | [Everyday typing](typing.md) |
| Set up a provider or continue a longer draft | [Smart mode](smart-mode.md) |
| Change settings, revise by voice or use stickers | [Keyboard assistant](assistant.md) |
| Build an APK or test an editor change | [Android development](development.md) |

The unsaved **Local practice** field lets you try the keys without a model.
Smart completion and chat have independent controls in the online trial.
See [privacy](../docs/privacy.md) for the boundaries of each feature.

## Typing and layout

- <a id="try-the-keyboard"></a>[Try the keyboard](typing.md#try-the-keyboard)
- <a id="compare-long-continuations"></a>[Compare long continuations](typing.md#compare-long-continuations)
- <a id="local-suggestions-while-typing"></a>[Local suggestions while typing](typing.md#local-suggestions-while-typing)
- <a id="layout-and-editor-boundaries"></a>[Layout and editor boundaries](typing.md#layout-and-editor-boundaries)
- <a id="when-an-app-turns-off-suggestions"></a>[When an app turns off suggestions](typing.md#when-an-app-turns-off-suggestions)
- <a id="switching-keyboards-and-moving-the-bubble"></a>[Switching keyboards and moving the bubble](typing.md#switching-keyboards-and-moving-the-bubble)
- <a id="keyboard-themes"></a>[Keyboard themes](typing.md#keyboard-themes)

## Model setup and drafting

- <a id="smart-mode-with-your-own-api-key"></a>[Smart mode with your own API key](smart-mode.md#smart-mode-with-your-own-api-key)
- <a id="choose-a-typing-level"></a>[Choose a typing level](smart-mode.md#choose-a-typing-level)
- <a id="use-different-services-for-typing-and-chat"></a>[Use different services for typing and chat](smart-mode.md#use-different-services-for-typing-and-chat)
- <a id="try-a-sentence"></a>[Try a sentence](smart-mode.md#try-a-sentence)
- <a id="write-a-longer-draft"></a>[Write a longer draft](smart-mode.md#write-a-longer-draft)
- <a id="choose-how-much-to-share"></a>[Choose how much to share](smart-mode.md#choose-how-much-to-share)
- <a id="how-many-gestures"></a>[How many gestures?](smart-mode.md#how-many-gestures)
- <a id="manage-the-credential"></a>[Manage the credential](smart-mode.md#manage-the-credential)

## Assistant and tools

- <a id="keyboard-assistant"></a>[Keyboard assistant](assistant.md#keyboard-assistant)
- <a id="keyboard-settings-with-the-assistant"></a>[Keyboard settings with the assistant](assistant.md#keyboard-settings-with-the-assistant)
- <a id="enable-chat-in-suzaku-map"></a>[Enable chat in suzaku-map](assistant.md#enable-chat-in-suzaku-map)
- <a id="write-and-revise-by-voice"></a>[Write and revise by voice](assistant.md#write-and-revise-by-voice)
- <a id="stickers-and-emoji"></a>[Stickers and emoji](assistant.md#stickers-and-emoji)

## Development

- <a id="build-on-linux"></a>[Build on Linux](development.md#build-on-linux)
- <a id="check-android-specific-rust-code"></a>[Check Android-specific Rust code](development.md#check-android-specific-rust-code)
- <a id="validate-with-an-isolated-emulator"></a>[Validate with an isolated emulator](development.md#validate-with-an-isolated-emulator)
- <a id="input-boundaries"></a>[Input boundaries](development.md#input-boundaries)
- <a id="mobile-chat-lifetime"></a>[Mobile chat lifetime](development.md#mobile-chat-lifetime)

## Earlier trials

- <a id="daily-input-checks-on-2026-12-24"></a>[Daily input checks on 2026-12-24](../docs/history/2026-12/android-trials.md#daily-input-checks-on-2026-12-24)
- <a id="conversion-checks-on-2026-12-24"></a>[Conversion checks on 2026-12-24](../docs/history/2026-12/android-trials.md#conversion-checks-on-2026-12-24)
- <a id="keyboard-handoff-checks-on-2026-12-22"></a>[Keyboard handoff checks on 2026-12-22](../docs/history/2026-12/android-trials.md#keyboard-handoff-checks-on-2026-12-22)
- <a id="local-check-on-2026-12-13"></a>[Local check on 2026-12-13](../docs/history/2026-12/android-trials.md#local-check-on-2026-12-13)
- <a id="follow-up-on-continuous-typing"></a>[Follow-up on continuous typing](../docs/history/2026-12/android-trials.md#follow-up-on-continuous-typing)
- <a id="first-use-rotation-and-fast-edits"></a>[First use, rotation and fast edits](../docs/history/2026-12/android-trials.md#first-use-rotation-and-fast-edits)
- <a id="shared-editor-lifecycle"></a>[Shared editor lifecycle](../docs/history/2026-12/android-trials.md#shared-editor-lifecycle)
- <a id="candidate-actions-and-rendering"></a>[Candidate actions and rendering](../docs/history/2026-12/android-trials.md#candidate-actions-and-rendering)

[Project overview](../README.md) · [Developer handbook](../docs/development/README.md)
