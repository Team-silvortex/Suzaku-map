# Getting started with Suzaku

English source · [简体中文参考](../zh-CN/users/getting-started.md)

The normal workflow is **type a draft → adopt and continue editing → explicitly submit**.
This guide targets Ubuntu 24.04 amd64, glibc 2.39, IBus, and X11 or GNOME/XWayland.
Keep a working fallback input method; full native Wayland and other platforms do
not have equivalent acceptance coverage.

## Install or upgrade

Download the matching `.deb` and `.sha256` from
[0.10.6 Linux Alpha](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.6),
then run in the download directory:

```sh
sha256sum -c suzaku_0.10.6_amd64.deb.sha256
sudo apt install ./suzaku_0.10.6_amd64.deb
```

This is an Alpha prerelease, not a stable release.
[0.10.2](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.2)
remains a rollback reference; use its own matching packages and checksums.

Finish or cancel active composition and fully quit Suzaku from the tray before upgrading.
Installation alone does not register an input source, start a personal service or change
the selected input method. For tar archives, uninstall, backup and restore, see
[Linux packaging and data](../linux-packaging-data.md).

## Register and activate

To use Suzaku as an input method, run as the current desktop user, **without sudo**:

```sh
/usr/bin/suzaku-tool linux-register install
/usr/bin/suzaku-tool linux-register verify
/usr/bin/suzaku-panel
```

Registration adds the input source and user host service while retaining the
previously active input method. Activate Suzaku from the tray, then use an ordinary
text field in the target application. GNOME needs tray support; check it before
repeating registration if no icon is visible.

Release or normal exit restores the previous input method. A later manual switch
must not be overwritten. If restoration fails, follow the tray feedback rather
than repeatedly registering or changing the system keyboard layout.

## Write a first draft

Type an English prefix, adopt a word, then continue with spaces, more words or a sentence
candidate. Adopted text remains a draft until explicitly submitted.

| Action | Behavior in an ordinary nonempty draft |
| --- | --- |
| `1`–`6` | Adopt the corresponding candidate on the current page; keep editing |
| `Alt+0`–`9` or numeric keypad | Enter literal digits |
| Space or punctuation | Continue the draft without submitting |
| Tab / Shift+Tab or arrow keys | Move candidate selection |
| Shift+Enter | Adopt the selected candidate without submitting |
| Backspace immediately after adoption | Undo adoption and recover the previous spelling |
| English Ctrl+Backspace | Delete the most recent whitespace-delimited draft word |
| Enter or an unmodified candidate left click | Explicitly submit |
| Escape | Cancel the draft; cancel unfinished Compose first |

With no draft, ordinary digits pass to the application. Declared password/PIN,
numeric, decimal and phone fields bypass these candidate actions. Visual masking
alone does not prove that an application reports a private purpose.
See [input behavior](../ibus-candidates.md) and [privacy](../privacy.md).

## Switch languages and layouts

In an active ordinary IBus field, **Ctrl+Shift+Space** switches English ↔ Chinese
while preserving the draft. From Japanese it enters English; Japanese can also
be selected from the tray. A custom language combination replaces the default;
clearing it restores the default. This is not a desktop-global activation shortcut.

When the panel is focused and no IME preedit is active, F1 opens shortcut settings
and Ctrl+, opens settings. **Settings → Appearance → Panel layout** offers Auto,
Follow caret and Bottom layout. A saved explicit choice overrides automatic
platform detection; bottom layout does not reposition other applications.
See [shortcuts](../shortcuts.md) and [interface languages](../interface-languages.md).

## Optional models and local preferences

Finite authored vocabulary is available without a model. Model suggestions must
be enabled explicitly. Discovery only checks already-running local services;
it does not install or start Ollama, llama.cpp or another model server.

```sh
/usr/bin/suzaku-tool model discover
/usr/bin/suzaku-tool model status
```

A local service may itself forward text. Trust and configure its server deliberately.
Cloud use requires consent and may incur charges.
Linux candidate preferences persist locally by default and can be cleared from
the tray; fingerprints are not encryption or anonymization.

Read [model configuration](../model-providers.md), [privacy](../privacy.md) and
[limitations](../known-limitations.md) before enabling providers.
