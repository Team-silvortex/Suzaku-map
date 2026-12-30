# <img src="src/assets/icons/suzaku-bird.svg" alt="" width="38" height="38" align="top"> Suzaku Map

**Pick words with number keys. Press Enter to insert the sentence.**
Suzaku Map runs on Linux with IBus and has a personal Android keyboard trial.
English, Chinese (Pinyin) and basic Japanese (Romaji) work offline without an account or a model.

**[Download Linux Alpha](#download)** · [Set up IBus](docs/users/getting-started.md) · [Android trial](android/README.md) · [Privacy](#models-and-privacy) · [简体中文](README.zh-CN.md)

[Everyday use](docs/users/README.md) · [Advanced use](docs/advanced/README.md) · [Developers](docs/development/README.md)

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/users/first-draft.webp">
  <img src="docs/users/first-draft.png" alt="IBus offers hello and hello, how are you? for hel. Press 2 to take hello, Backspace to recover hel, then 2, Space, world and Enter to insert hello world once.">
</picture>

[Replay 11 seconds](docs/users/first-draft.webp) · [Still image](docs/users/first-draft.png) · [Try these keys](docs/users/getting-started.md#write-a-first-draft)

Recorded offline with the **0.11.5 source build**. The GTK test editor shows the
keys and counts insertions. The same keys work in 0.12.0 with its updated panel.

## What stays in the draft?

| In English on IBus | Suzaku draft | Your editor |
| --- | --- | --- |
| Type `hel` and press the number beside `hello` | `hello` | Empty |
| Immediately press <kbd>Backspace</kbd> | `hel` | Empty |
| Choose `hello` again, press <kbd>Space</kbd> and type `world` | `hello world` | Empty |
| Press <kbd>Enter</kbd> | Cleared | `hello world` |

**A left click on an IBus candidate sends it immediately.** To keep editing, use
<kbd>1</kbd>–<kbd>6</kbd> on the visible page. Candidate order can change.
For a literal digit in a draft, use <kbd>Alt</kbd> + digit or the numeric keypad.

## Download

**Linux** is the public download. For an **Android** trial, [build from source](android/development.md#check-both-trial-variants).

**[0.12.0 Linux Alpha](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.12.0)** · [Ubuntu amd64 .deb](https://github.com/Team-silvortex/Suzaku-map/releases/download/v0.12.0/suzaku_0.12.0_amd64.deb) · [SHA-256](https://github.com/Team-silvortex/Suzaku-map/releases/download/v0.12.0/suzaku_0.12.0_amd64.deb.sha256)

The Alpha targets **Ubuntu 24.04 amd64** (glibc 2.39) with **IBus** and **X11 or GNOME/XWayland**.
Native Wayland and other platforms are experimental. [Check known limitations](docs/known-limitations.md).

1. **Install.** Save both files together and [verify the checksum before installing](docs/users/getting-started.md#install-or-upgrade). Quit Suzaku from the tray before upgrading.
2. **Activate.** [Register with IBus](docs/users/getting-started.md#register-and-activate) as your regular user. First registration starts a systemd user service and enables it at login. Open the panel and choose **Activate Suzaku** in the tray.
3. **Switch back.** Finish or cancel the draft, then choose **Release and restore**. **Quit Suzaku** also stops the managed service.

The release page includes a binary tar archive. [0.11.0](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.11.0) is the rollback release.
See [what changed in 0.12.0](docs/releases/0.12.0.md) or browse the [release index](docs/releases/README.md).

In the [0.12.6 source update](docs/releases/0.12.6.md), type `mingtianxiawuqu`
in Android Local Pinyin. Tap **明天** and keep editing `xiawuqu`, or press
Backspace immediately to undo that choice. [Pull down to see more words](android/typing.md#see-more-choices-or-take-just-the-first-word).
On the Android online trial,
[AI typing](android/smart-mode.md#start-on-the-keyboard) starts on the suggestion
row. [Hybrid](android/smart-mode.md#hybrid-suggestions) keeps local words available while you wait.
[AI Assistant](android/assistant.md#keyboard-assistant) opens a separate
conversation. You can [choose a different model for each](android/smart-mode.md#use-different-services-for-typing-and-chat).
On Linux, [try the standalone panel](docs/users/getting-started.md#try-the-standalone-panel) before registering with IBus.

## Write continuously

- **Switch languages.** Try `hel` in English, `nihao` in Pinyin or `nihongo` in Romaji. <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd> switches between English and Chinese with the draft intact. Finish the draft before switching to Japanese in the tray.
- **Adapt the panel.** Follow the caret or dock at the bottom of the screen. [Customize shortcuts](docs/shortcuts.md) and learn how to [page through candidates](docs/ibus-candidates.md).
- **Expand the vocabulary.** Browse [offline packs](data/offline-packs/README.md) or [build a pack](sdk/offline-packs/README.md) for a language or topic.

## Four guardian themes

Choose **Settings → Appearance → Theme** to change the panel, floating button
and Linux tray icon. The launcher keeps the vermilion bird. These screenshots
show the same offline draft on the development build, with newer icons than the video.

| <img src="src/assets/icons/suzaku-bird.svg" width="28" height="28" align="middle" alt=""> **Suzaku** · Vermilion | <img src="src/assets/icons/baihu.svg" width="28" height="28" align="middle" alt=""> **Baihu** · Ivory |
| :---: | :---: |
| [![Vermilion bird on a warm cream panel](docs/users/themes/suzaku.png)](docs/users/themes/suzaku.png) | [![White tiger on an ivory panel](docs/users/themes/baihu.png)](docs/users/themes/baihu.png) |

| <img src="src/assets/icons/qinglong.svg" width="28" height="28" align="middle" alt=""> **Qinglong** · Teal & violet | <img src="src/assets/icons/xuanwu.svg" width="28" height="28" align="middle" alt=""> **Xuanwu** · Indigo |
| :---: | :---: |
| [![Azure dragon on a teal panel](docs/users/themes/qinglong.png)](docs/users/themes/qinglong.png) | [![Tortoise and snake on an indigo panel](docs/users/themes/xuanwu.png)](docs/users/themes/xuanwu.png) |

## Models and privacy

The built-in vocabulary works offline. On Linux, Suzaku saves candidate preferences
locally by default as fingerprints and counts. These are sensitive. You can clear
them from the tray. [See what Suzaku stores](docs/privacy.md#local-data).

On Linux, [model suggestions](docs/model-providers.md) are off by default. When enabled,
the provider receives your draft, local conversion and up to 160 characters of
recent text committed in the same focus session. Cloud use requires consent.
The [Assistant](docs/assistant.md) has its own model settings and asks before acting.
Suzaku keeps the conversation in memory. [Providers may retain requests](docs/privacy.md#optional-providers).

[Android smart completion](android/smart-mode.md#try-a-sentence) uses a separate permission from chat.
[Write](android/smart-mode.md#choose-how-much-to-share) lets you preview the workspace text included in a request.

## Documentation

[All guides](docs/README.md) · [Troubleshooting](docs/known-limitations.md) · [Integrations](docs/development/README.md#integrations) · [Functional network](docs/functional-network.md)

**Missing a word or seeing it too far down the list?** [Suggest a candidate](https://github.com/Team-silvortex/Suzaku-map/issues/new?template=candidate_feedback.yml)
with a made-up example and the result you expected. Reports are public.

**Trying Suzaku on Linux?** [Report a bug](https://github.com/Team-silvortex/Suzaku-map/issues/new?template=bug_report.yml)
with the step that failed, your version, desktop, session type, IBus and editor.
Use sample text and remove personal details. Report security issues [privately](SECURITY.md).

## Build and contribute

Install the [development dependencies](DEVELOPMENT.md), then run from the repository root

```sh
cargo build --locked --all-features --bin panel --bin linux_ime_host --bin linux_ime_probe --bin suzaku_tool
cargo test --locked --all-features -- --test-threads=1
```

[Testing](docs/development/testing.md) · [Contributing](CONTRIBUTING.md) · [Documentation policy](docs/development/documentation.md) · [Project history](docs/history/README.md)

[MIT license](LICENSE). Dependency notices ship with packages. External model weights have their own licenses.
