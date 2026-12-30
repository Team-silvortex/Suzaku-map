# User guide

English source · [简体中文参考](../zh-CN/users/README.md) · [All guides](../README.md) · [Advanced use](../advanced/README.md)

**Try a sentence offline.** Keep your usual keyboard available and use a blank
document or the phone's practice field. No account or model is required.

## Linux with IBus

[Install the Linux Alpha](getting-started.md#install-or-upgrade) and
[register as your regular user](getting-started.md#register-and-activate).
Want to try it first? [Use the standalone panel](getting-started.md#try-the-standalone-panel)
without changing your input method.

1. From the tray choose **Activate Suzaku** and **Input language → English**.
2. In a blank editor, type `hel`. Press the number beside **hello**.
   Press Backspace immediately to get `hel` back. Pick **hello** again.
3. Press Space, type `world` and press Enter. The editor receives **hello world** once.
4. Finish or cancel your draft, then choose **Release and restore** in the tray.
   **Quit Suzaku** also stops the managed host.

**A left click on an IBus candidate commits it immediately.** Use the top-row
number to keep editing. The standalone panel has different
[preview and send controls](getting-started.md#try-the-standalone-panel).

## Android keyboard

[Choose a trial build](../../android/README.md) and enable **suzaku-map**
in Android's keyboard settings. Select it, then open **Local practice**.

1. Hold the language key, choose **中**, type `nihao` and tap **你好**.
   Hold to pick any language. A single tap swaps the last two.
2. Try `mingtianxiawu`. If a fan appears, slide along its arc to compare
   endings. Lift to preview, then tap **Use** or **Cancel**.
3. Tap the globe to return to your previous keyboard. Hold it to open
   Android's picker. Both actions work without the floating switcher.

**Local practice stays offline.** On the online app's home screen,
choose [Try smart mode](../../android/smart-mode.md#try-a-sentence) for
suggestions while typing or [AI Assistant](../../android/assistant.md#keyboard-assistant)
to ask a question. Both use the same practice field, separate from Local practice.

## Everyday controls

| I want to… | Linux | Android |
| --- | --- | --- |
| Change input language | [Keep a draft when switching English and Chinese](../shortcuts.md#switch-between-english-and-chinese) | [Tap or hold the language key](../../android/typing.md#try-the-keyboard) |
| See more suggestions | [Move, page and adopt](../ibus-candidates.md#write-and-choose-candidates) | [Page or compare endings](../../android/typing.md#compare-long-continuations) |
| Move or resize the keyboard | [Panel and tray](#panel-and-tray) | [One hand](../../android/typing.md#try-the-keyboard) · [Bubble](../../android/typing.md#switching-keyboards-and-moving-the-bubble) |
| Change the look or interface language | [Appearance](#panel-and-tray) · [Language](../interface-languages.md) | [Theme](../../android/typing.md#keyboard-themes) · [App language](../../android/README.md#personal-preview-and-model-credentials) |
| Get suggestions back | [Check IBus](getting-started.md#if-something-goes-wrong) | [Check the field and mode](../known-limitations.md#android-keyboard) |

## Panel and tray

On Linux, open **Settings → Appearance → Panel layout**. Choose **Auto**,
**Follow caret** or **Bottom layout**. The bottom panel floats over the app.
Placement depends on the desktop and the caret position reported by the editor.

In builds from current source, **Theme mode → Follow system** lets you choose
a **Light theme** and a **Dark theme**. The defaults are Suzaku and Xuanwu.
The panel uses the light slot if the [desktop portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)
provides no preference. **Manual** restores your own selection.
The theme also changes the assistant emblem, tray and floating orb.

Use the tray to show or hide the panel, activate or release Suzaku, change
input language or quit. Errors appear near Settings or reveal the main panel.
For a longer message, open **Input method error details** or the last data
operation's report. Page with the wheel, buttons or PageUp/PageDown. Esc closes
the report. The preview shows up to 2 MiB without rerunning the operation.

## Versions and package scope

The [release index](../releases/README.md) lists Linux downloads and source updates.
For model setup, translation, assistant approval, packs and backups, continue to
[advanced use](../advanced/README.md). Check [privacy](../privacy.md) before sending
text or [support and limitations](../known-limitations.md) before reporting a problem.
