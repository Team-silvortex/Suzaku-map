# Getting started with Suzaku

English source · [简体中文参考](../zh-CN/users/getting-started.md)

Turn `hel` into `hello`, undo the completion, then finish `hello world` in a text
editor. You can do this with the built-in vocabulary, without an account, a model
or an API key. Already using Suzaku? [Try the exercise](#write-a-first-draft).

This guide covers **Linux Alpha** packages on Ubuntu 24.04 amd64
(glibc 2.39), IBus and X11 or GNOME/XWayland. Keep a working input method
available to switch back to. Native Wayland and other platforms have less
[test coverage](../known-limitations.md).

Building from source? [Try the standalone panel](#try-the-standalone-panel) without registering with IBus.

## Install or upgrade

**Already installed the .deb?** [Register and activate](#register-and-activate).
**Using the copy inside the 0.12.0 package?** Follow the
[0.12.0 installation steps](../releases/0.12.0.md#install-or-upgrade) for
the exact filenames. Packaged guides can point to the previous download.
Check the version on the release page before installing an older build.

Save both [0.11.0 release assets](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.11.0) in the same directory.

- [suzaku_0.11.0_amd64.deb](https://github.com/Team-silvortex/Suzaku-map/releases/download/v0.11.0/suzaku_0.11.0_amd64.deb)
- [suzaku_0.11.0_amd64.deb.sha256](https://github.com/Team-silvortex/Suzaku-map/releases/download/v0.11.0/suzaku_0.11.0_amd64.deb.sha256)

**Upgrading an existing .deb?** Finish or cancel your draft and choose **Quit
Suzaku** in the tray before installing. Closing the panel can leave the service
running. After updating, [open the panel](#open-the-panel) again. An existing
package registration already points at the installed host.

Run this in the download directory. Installation proceeds only if the checksum
passes. Stop if you see a mismatch.

```sh
sha256sum -c suzaku_0.11.0_amd64.deb.sha256 &&
  sudo apt install ./suzaku_0.11.0_amd64.deb
```

Installation adds an application launcher. It leaves your input method and
personal services alone. To go back to [0.10.6](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.6),
follow the same quit and verification steps with that release's two matching
files and replace `0.11.0` in both commands. For tar archives, backups or removal,
see [Linux packaging and data](../linux-packaging-data.md).

## Register and activate

**First use with IBus.** Make sure IBus is running and your desktop session
has a systemd user service manager. In a terminal in that session, run this
once as your regular user, **without sudo**.

```sh
/usr/bin/suzaku-tool linux-register install
```

Registration adds the IBus input source and starts a user service. It enables
the service at login on first registration and keeps your current input method
selected.

### Open the panel

Launch Suzaku from the application menu or run `/usr/bin/suzaku-panel`.
Keep the panel open. If you launched it from a terminal, open a second
terminal for this check.

```sh
/usr/bin/suzaku-tool linux-register verify
```

Look for `Verdict: PASS`. The line `Suzaku engine is not active` is normal before
activation. Open the **Suzaku tray menu**, choose **Activate Suzaku**, select
**Input language → English** and leave **LLM suggestions** off for this exercise.

## Write a first draft

Click in a blank document in a regular text editor. Keep focus there throughout
the exercise. **A number adopts a candidate for editing. A left click on the
candidate commits it immediately.**

| Step | Keys | What you should see |
| --- | --- | --- |
| 1 | Type `hel` | Find `hello`. Use the number immediately before the word. Its position can vary. |
| 2 | Press the top-row number for `hello` | The draft becomes `hello`. |
| 3 | Press Backspace immediately | The draft returns to `hel` in one step. |
| 4 | Press the number beside `hello` again | The draft reads `hello` again. |
| 5 | Press Space and type `world` | Both words are still editable as one draft. |
| 6 | Press Enter | The editor receives `hello world` and the candidates disappear. |

By default the draft appears in the panel or IBus candidate area. The document
stays blank until Enter. Try typing `hel` again and pressing Esc. The draft
disappears and the committed line stays intact.

**To switch back**, finish or cancel the draft and choose **Release and restore**
in the tray. This keeps the panel and host available. **Quit Suzaku** also stops
the managed host. If you already switched manually, **End activation (keep
current input method)** respects that choice.

### More keys to try

| Action | Default keys in an active draft |
| --- | --- |
| Move through candidates or pages | Tab / Shift+Tab or arrows, PageDown / PageUp |
| Adopt and keep editing | `1`–`6` on the current page or Shift+Enter for the selected candidate |
| Continue the draft | Space or punctuation. Space first adopts any explicitly selected candidate. |
| Enter a literal digit | Alt+digit or a numeric keypad digit |
| Delete the last English word | Ctrl+Backspace |
| Cancel | Esc cancels unfinished Compose first, then the draft |

Without a draft, ordinary digits go to the application. See [IBus input and
candidates](../ibus-candidates.md) for the full rules.

## Try the standalone panel

**0.12.0** includes guided practice for new configurations. The
0.11.0 package predates these hints. Use English input with **LLM suggestions**
off. You can practice without registering Suzaku with IBus or setting up a model.

1. Tap `h`, `e`, `l` on the on-screen keyboard. You may see `hello` twice.
   Use the **Word suggestions** row to keep writing. Skip the **large cards
   below** during practice. Choosing one tries to send text to the active app.
2. Tap `hello` in **Word suggestions**, then `world` in the same row.
   Suzaku adds a space and shows `hello world` in the draft.
3. Tap **Back** once to return to `hello` and again to return to `hel`.

In the standalone panel, tap a clipped suggestion once to preview it. Tap the
same item again while it scrolls to apply it. The row still determines whether
you edit the draft or send text to the app.

For help, expand the keyboard tools and click **Quick start** (`?` in a narrow
window). On XWayland, prefer the button. `Shift+F1` opens the same guide only
when the main panel has keyboard focus.

## Switch languages and layouts

With Suzaku active in a regular field, **Ctrl+Shift+Space** switches between
English and Chinese and keeps your draft. From Japanese it switches to English.
For Japanese or if the shortcut is unavailable, finish or cancel your draft
first. Changing languages through the tray's **Input language** menu clears
the draft. A custom binding replaces the default until you clear it.

With the panel focused and no composition in progress, F1 opens shortcut
settings and Ctrl+, opens settings. In **Settings → Appearance → Panel Layout**,
choose **Auto**, **Follow caret** or **Bottom dock**. An explicit choice overrides
automatic detection. See [shortcuts](../shortcuts.md) and
[interface languages](../interface-languages.md).

## Optional models and local preferences

The exercise works with **LLM suggestions** off. To inspect an already-running
local model service, use `/usr/bin/suzaku-tool model discover` and
`/usr/bin/suzaku-tool model status`. Discovery does not install or start a server.
A local server can forward text elsewhere. Cloud use requires consent and may
incur charges. Review [model settings](../model-providers.md) before enabling it.

Linux saves candidate preference fingerprints and counts locally by default.
These are sensitive even though the file contains no verbatim drafts. To erase
them, choose **Clear candidate preferences (memory + local file)** in the tray
and wait for confirmation. Future choices can teach Suzaku again.

Suzaku bypasses candidate handling in fields marked as passwords, PINs, numbers,
decimals or phone numbers. A masked field may lack that marker. Use only sample
text for testing and review the [privacy boundaries](../privacy.md).

## If something goes wrong

- **No tray icon?** Check that GNOME has tray support and the panel is open.
- **No candidates?** Check the active input method and language. Try a regular
  editor field, then run the read-only `linux-register verify` command above.
  For `PENDING`, let the panel finish starting the host and check again. For
  `INCOMPLETE` means a diagnostic query failed. For persistent warnings or
  `FAIL`, note which checks failed for your report.
- **Unable to restore?** Choose your previous input source in the system menu
  and retry Quit. Check **Input method error details** in the tray.

[Report a reproducible issue](https://github.com/Team-silvortex/Suzaku-map/issues/new?template=bug_report.yml)
with your package version (`/usr/bin/suzaku-tool --version`), desktop/session,
IBus and editor versions, the step that failed and what happened.
Use synthetic text and redact screenshots.
Keep real input, credentials and private settings out of public reports.
