# Privacy boundaries

English source · [简体中文参考](zh-CN/privacy.md) · [Everyday use](users/README.md) · [Advanced use](advanced/README.md)

An active input method processes keystrokes, unfinished text and selections.
To try it offline, leave Linux model suggestions off or use **Local practice**
on Android. Use sample text and keep another keyboard available.

| What are you using? | Check before you start |
| --- | --- |
| Linux input and data | [Local preferences and backups](#local-data) · [Models and explicit translation](#optional-providers) |
| Desktop Assistant | [What goes into a request](#assistant-conversation) · [Saved connection and consent](assistant.md#configure-and-save) |
| Android keyboard | [Typing, Write, chat and speech](#keyboard-assistant-on-android) · [Change the visible context](../android/smart-mode.md#choose-how-much-to-share) |
| Moving a credential | [Independent copies and revocation](#model-credentials-and-offline-transfer) |

These limits describe Suzaku's behavior. A provider or system speech service
may have its own retention policy. They have separate controls.

## Local data

On Linux, drafts, candidate lists, translations, handwriting/voice drafts and short committed context remain
in memory. Suzaku does not persist verbatim input history, but the candidate preferences described
below are sensitive learned data. Backups include recognized settings and key-variable
names, not key values, drafts, model weights or transcripts. Backups are unencrypted and may reveal
provider addresses and preferences; review before sharing. See [data management](linux-packaging-data.md).

Optional offline packs are explicitly imported vocabulary, not learned input history. Their manifests
and text persist unencrypted in the user's `suzaku/lexicons/registry.json` data directory, outside
settings backups. Pack tools do not collect drafts or access model services; example collections are
authored by the project. Third-party content/author/license claims are unverified: review packs and
never include private records in packages you distribute. Pack validation is not signature verification.
Once a pack's suggestion is adopted into an ordinary draft, existing opt-in provider rules apply to
that draft exactly as for manually typed text; importing vocabulary does not grant cloud consent.

Since 0.8.8, the Linux/IBus host persists candidate preferences by default, separately from settings
and dictionaries. At most 2,048 language/query/candidate fingerprints and decaying counts are saved
in a versioned file capped at 512 KiB, together with a save timestamp and the fingerprint key.
**The key is in the same file: HMAC fingerprints are not encryption or anonymization.** Someone who
can read it can test guesses of common input. The file contains no draft text, pending adoptions or
undo history, but must still be treated as sensitive data. Counts decay with a 24-hour half-life,
including time while the host is stopped. The cache only reorders existing suggestions; it neither
generates text nor sends its contents to a model.

The default file is `$XDG_STATE_HOME/suzaku-ime/preferences-v1.json`, or
`$HOME/.local/state/suzaku-ime/preferences-v1.json` when unset. An absolute `SUZAKU_IME_CONFIG`
instead places it in `candidate-preferences/preferences-v1.json` next to that configuration.
Linux storage requires owned private directories and single-link regular files (new directories
0700, files 0600); visible symlinks and unsafe permissions are rejected. A bounded background worker
owns file I/O. Invalid files, contention, startup timeout or detected external changes are reported
without silently replacing the existing file; basic input can continue with memory-only learning.
Normal exit allows a bounded save, but a crash, OOM or stalled filesystem can lose recent changes.
Interrupted saves may leave private `.suzaku-preferences-<pid>-<sequence>.tmp` snapshots; a later
disk-mode start or explicit clear validates and removes that bounded staging set without restoring it.

Private fields neither read nor update preferences. Pending adoptions are discarded on cancellation,
editing away the chosen prefix, focus/language/provider/privacy boundaries, or cache clear.
A number/Shift+Enter/Space adoption is not learned until its text survives to a successful engine
commit. Native delivery still uses IBus's normal commit signal, not an application-level receipt.
Unhinted masked fields have the same limitations described below.

The tray's **Clear candidate preferences (memory + local file)** action and
`suzaku-tool preferences clear` discard confirmed and pending learning without changing a live
selection. Completion is reported only after file deletion and parent-directory synchronization;
an accepted request is not yet completion. Timeout/disconnection means unconfirmed: refresh the
status, rather than assuming deletion or repeatedly clearing. A refresh must match the same host
and clear operation; failures remain visible. Explicit clear can remove a corrupt but otherwise
valid private file; unsafe permissions, a competing writer or an external conflict can prevent it.
Older queued saves cannot recreate a cleared file, but later confirmed choices can start learning
again. Deletion is not secure erasure and cannot remove copies in filesystem snapshots or backups.

Set `SUZAKU_PREFERENCE_MODE=memory` in the host's launch environment before startup to disable
preference file reads/writes while retaining session-only learning. This does not delete an existing
file, and the tray's **Clear candidate preferences (memory only)** action in that mode clears only
RAM. To remove the local file, use the confirmed disk-mode clear before switching modes or uninstalling.
Preferences are excluded from Suzaku's settings backup/restore and exports, and upgrades and uninstall
do not delete them. Other backup tools may still copy the state directory. See
[data management](linux-packaging-data.md#候选偏好文件) for paths and controls.

The native companion channel contains active preedit/candidates, not surrounding application text
or accumulated committed history. Password/PIN and declared numeric/decimal/phone fields bypass
composition and panel injection. Private hints suppress model requests and companion snapshots.
Applications must report purposes/hints correctly; switch input methods when unsure about a field.
For example, local testing of Zenity 4.0.1 `--entry --hide-text` found that it masks text visually
but reports an ordinary unhinted field to IBus, unlike its `--password` dialog. Visual masking
alone does not guarantee private handling; disabling the model also does not hide local companion
drafts. See the [GTK application audit](bug-audit-gtk-apps-2026-09-23.md).
The tested Chrome 153 X11/GTK path and Qt 5.15.13/6.4.2 IBus plugins also do not convey numeric
field purposes. 0.6.2 passes digits directly while the draft is empty, without
creating candidates; this does not mark the whole field private. Letters, explicit Alt+digits
and panel actions can still use ordinary-field routing when purposes are missing. Standard
password keyboard paths passed isolated tests, but this does not qualify arbitrary masked
controls or companion injection. See the [compatibility fixes](bug-audit-cross-app-fixes-2026-09-23.md).

0.6.1 also rejects the independent panel's direct text sends into PRIVATE
fields, while keeping native local conversion available. Changing the active field's private/bypass
policy invalidates its old target identity, including delayed direct sends; a brief round trip back
to public input does not revive them. Ordinary hint updates and stale events from another engine
do not change the current target. See the [content-type audit](bug-audit-content-type-2026-09-23.md).
0.6.1 also invalidates old targets after a successful input-language change, even
when intermediate language snapshots are coalesced away. Same-language aliases, provider-only
reloads and failed changes keep the target. See the [language-target audit](bug-audit-language-target-2026-09-23.md).

Native focus/language/privacy changes clear session context and pending keyboard replay. Uncertain
sends are never retried automatically. Source/recovery text can remain visible until explicitly
handled, its native context changes or the process ends.

## Optional providers

Linux suggestions require opt-in. Requests include language, raw draft, local conversion and up to 160
characters of committed context within the current focus session. Explicit translation uses the
source draft and language choices. Providers may log, retain or forward data under their own policies,
including through a local gateway.

Local discovery checks fixed loopback endpoints without downloading models, reading model files or
scanning the network. Cloud use requires an explicit HTTPS endpoint, model and consent. Linux reads a named
environment variable or, in [newer source builds](model-providers.md#ubuntu-keyring), an endpoint-bound
keyring entry. Keep secret values out of URLs, settings and CLI arguments.
Changing provider identity through the CLI or restoring a backup revokes cloud consent. Disabling
requests cannot retract data already sent. See [provider configuration](model-providers.md).

## Assistant conversation

The [desktop assistant](assistant.md) uses separate enablement, connection and cloud
consent. Copying the input model's identity does not copy that consent. Its
background requests contain only explicit assistant messages and its bounded
RAM conversation, not the IME draft, candidate list, surrounding text or native
operation results. Slash commands remain local. Configuration changes and closing
the window clear conversation state and invalidate late replies; cancellation
cannot retract requests already sent or establish that they were not billed.
Model proposals carry no execution authority and require a separate one-time
native grant. Assistant configuration is saved separately in `assistant.json`
beside the IME settings, including its own enablement and cloud consent. Only a
credential reference is saved in settings. Conversation,
drafts, replies and grants remain in RAM. Reload/clear retire old work; clearing
requires confirmation and reports failure rather than claiming deletion. Existing
configuration backup/restore excludes this file. See the [assistant guide](assistant.md#configure-and-save)
for saving errors, paths and the effect of an unsaved consent revocation.

## Keyboard assistant on Android

Both [personal builds](../android/README.md#personal-preview-and-model-credentials)
start with local typing and suggestions. The **suzaku-map** build has
Internet permission. Smart completion and assistant chat each start off. The optional
**suzaku-map · Offline** build omits Internet permission.
Saving, importing or replacing a credential does not authorize sending.
Review the service and model separately for each task. You can enable
typing directly from the [AI typing key](../android/smart-mode.md#start-on-the-keyboard)
with one configured service. The keyboard asks for confirmation first.
Use [Smart mode](../android/smart-mode.md#smart-mode-with-your-own-api-key)
to choose a service, change the format or approve chat.
Replacing or deleting a credential revokes only the grants bound to it.
Viewing a different service does not redirect a task. **Try one
completion** sends the fixed English example only after confirmation,
even when both grants are off. It changes neither permission.

**Clipboard** reads the first item's text when you open the drawer,
refresh it or request a paste. The keyboard keeps a short preview and
a temporary comparison value while the drawer is open. It does not
monitor copies in the background, open linked files or keep a history.
The sender's [sensitive flag](https://developer.android.com/develop/ui/views/touch-and-input/copy-paste)
hides the preview. It cannot prevent a deliberate
[paste into another app](../android/typing.md#check-a-paste).

**Smart completion** sends the current spelling from the keyboard and
language with the completion instructions. Once enabled, it can send
unfinished text after a pause or an explicit tap. Automatic requests
include two or three Latin letters in Chinese and Japanese after a
one-second pause. A single Latin letter stays manual. **Tap only** waits
for an explicit request.

In 0.12.6, picking a word from a Pinyin
conversion leaves the rest of the spelling editable. In quick typing,
as long as that word stays selected, new requests use only the remaining letters,
even if you switch languages. The service may have received the original
spelling before you chose the word. In quick typing, each tap on **Continue**
sends up to the last 256 Unicode code points of the selected candidate
and the language to the same typing service. Sliding the wheel, returning
to an earlier round and tapping **Use** make no request. The keyboard never reads the
host's surrounding text for that request. It excludes clipboard contents,
voice, handwriting, restored spellings, chat history, personal dictionaries
and settings. Ordinary prose can still contain sensitive information.
Choose **Local** before typing something private or turn off completion
in setup. The source switch saves a single preference across restarts.
It stores no draft or model response. Switching to **Local**, editing,
changing editors or revoking access retires the result. After switching
back to **AI typing**, the current spelling still requires an explicit request,
even after more typing. Finish or clear it for a fresh start.

A tap can accept a fully visible short conversion. With a live spelling,
**Enter** in ordinary AI typing selects the visible short first choice
or keeps the spelling. The wheel requires **Use**. No response writes
on arrival. Cancelling a dispatched request cannot guarantee that the
provider stopped processing it or that it incurred no charge.

The Android [Write workspace](../android/smart-mode.md#write-a-longer-draft)
keeps the draft and undo steps in memory for the active editor. Entering
Write, choosing local words, undoing and inserting do not start a model
request. A tap to convert or continue shares the language and the selected
excerpt with the approved typing service. **Recent** includes up to 256
Unicode code points in total, including the active spelling. You can
expand the draft and choose **Whole draft** to include up to 4,096 code
points from this workspace. The highlight shows the range before you
send it. This may include earlier paragraphs, adopted suggestions and words
you chose before entering Write. The service can receive the chosen words
as context even when only the remaining spelling is being converted.
Only the current branch goes to the service. The app's surrounding text,
unselected alternatives and undo history stay out of the request.

The choice of **Whole draft** applies to this draft and this typing grant
only. Clearing the draft also resets that choice, even if you undo the
clear. An imported local-only composition remains local while you edit it.
Leaving the field discards the workspace. It never transfers into chat.

In 0.12.6, an Android editor can take a write
without immediately reporting its cursor. **Check** keeps one draft in
memory for that same live field. Reopening it resets **Whole draft** and
does not ask a model, inspect the editor's text or repeat the write. A
cursor report, a new keyboard action, hiding or changing fields can end
the offer. The receiving app may already have the text.

When a text field [disables suggestions](../android/typing.md#when-an-app-turns-off-suggestions),
Pinyin and Romaji conversion still run locally. The keyboard offers readings
for the current spelling only. It discards the choice after use and keeps
both online features unavailable in that field. Password fields and fields
that request no personalized learning cannot send smart drafts either.

**Assistant chat** waits for **Send** by default. Each request includes
your new message and up to two completed
exchanges from this conversation. The request also contains the client's
instructions and allowed operation descriptions. It does not include the
app draft, surrounding text, clipboard, settings, personal dictionaries
or audio. Slash commands stay on the phone. An assistant suggestion to
change the typing level needs review and a tap. It preserves the service,
model and trigger, and cannot grant permission. The system speech service can
use its own network connection, even on the offline build. Suzaku does
not store audio. **Voice input** requests microphone permission separately.
**Local practice** blocks both the mic and chat. Opening the
[dictation exercise](../android/assistant.md#dictate-a-sentence) or
granting permission leaves the microphone off. In an eligible editor,
tapping the keyboard microphone starts one utterance. Dictation waits for
**Insert text** or **Append to draft**. It sends no question to a model.

In the assistant, **Ask AI when I finish
speaking** requires separate consent for the current chat configuration.
With this option on and an empty assistant draft, the final transcript
goes to the approved model as one question. Partial transcripts and failed
or cancelled recordings cannot start model requests. Mixed typed and spoken
messages still require **Send**. Changing chat approval resets this choice.
Model text and proposals cannot apply themselves. Closing chat or changing editors clears
the local conversation. A cancelled or timed-out call may still be processed
or billed. There is no automatic retry.

**Keyboard settings** use the same local preferences in the app and the
IME. The gear opens the Typing tab without sending the editor text.
**Ask AI** on Typing and Theme offers offline examples. Tapping an example
sends nothing. A spoken or typed question uses the same chat and voice
permissions described above. This conversation stays separate from keyboard
chat and ends when you leave the tab. The settings page offers six operations
to the model and has no target editor.

For a group of changes, the next question can include a summary of the
model's earlier proposal. Only the phone adds the actual current values to
the review. Neither your decision nor the settings snapshot goes to the model.
**Apply** saves the reviewed preferences together on this device. It grants
no new access. An interruption can cancel a running request without erasing
the question while the tab stays open.
An already displayed suggestion may return from memory when you close the
assistant on the same draft. The keyboard never resumes a pending request.

**Stickers** use a fixed set of bundled illustrations. Previewing them
does not access your gallery or call a model. Choosing **Use sticker**
offers the current app temporary read access to that one PNG. It may
send the picture immediately. Choosing a text alternative or emoji shares
no image. The keyboard keeps no sticker usage history.

Android can restart the same editor without its composing
underline. For up to one second the IME can match its own spelling against
the same number of characters immediately before the unchanged caret in
the editor's initial snapshot. It only does this on a matching restart of
an eligible text field. The check stays in memory on the device. It can
restore the underline and local candidate page without inserting text.
For AI typing, only a ready preview for the verified spelling and current
service and source can return. The snapshot stays on the device. Returning
never resends a model request.

When you [hide the keyboard](../android/typing.md#hide-and-return-to-a-spelling)
in an eligible field, Suzaku can hold its spelling, candidate page and
ready AI previews in memory for up to 60 seconds. In 0.12.6,
this includes the accepted Pinyin words and the steps you
can still undo in that composition. It drops pending model requests.
On return it allows 500 ms for the same editor to confirm the
caret and composing span. It requests a single cursor update and never
queries the surrounding paragraph for this check. A field change or mismatch
discards the saved state. Passwords and fields marked for no personalized
learning, including Local practice, do not use this feature.

The [floating switcher and one-tap activation](../android/typing.md#switching-keyboards-and-moving-the-bubble)
are optional and start off. The switcher saves its position, never the text
behind it. The accessibility service requests no screen contents, key events,
screenshots or gesture control. It selects only this app's enabled keyboard
after a tap. On a successful quick activation the app keeps the previous
keyboard's identifier in memory for the return trip. Only the active input
method can request that return. The identifier stays out of storage and
model requests.

## Model credentials and offline transfer

In this source preview, Ubuntu can use a named Secret Service entry in the
current desktop session. The slot name and a digest of the full HTTPS endpoint
are searchable metadata. Other programs with equivalent user access may have
access to an unlocked keyring. Android stores each service in a separate
authenticated encrypted record in credential-encrypted, backup-excluded
storage. Each record uses a separate Android Keystore key. The online build
supports up to eight records, the offline build one. Private app preferences
hold task grants and form defaults, including a record reference, model ID,
format and typing options. Turning a task off removes its grant. Deleting
or replacing the service also clears its defaults. The app does not offer
a reveal or copy button. A keyboard
used to enter a token can still see the characters. Use a trusted keyboard.

[Offline pairing](model-providers.md#offline-pairing) provisions a complete,
independently usable copy on a trusted device. The invitation contains a
short-lived public key and expiry. The reply encrypts the exact service
address and credential. The camera is used on demand, with frames processed
locally. No account, public relay, gallery or clipboard is needed. Confirm
the two codes in person. A modified client or compromised device could
extract an imported token. Deleting a local entry or a record cannot
deactivate a copy. Revoke it at the provider.

Only the sender records the last 50 issue times and comparison codes. Issuance
does not confirm receipt or usage. Android keeps records in the private
no-backup directory. On Linux the default is
`$XDG_STATE_HOME/suzaku-ime/credential-sharing/issued.json` (normally under
`~/.local/state`). An explicit absolute `SUZAKU_IME_CONFIG` places that directory
beside the settings file. Clear records in the Android history dialog or with
`suzaku-tool model credential history --clear --yes`. Settings backup excludes
entries, camera images, pairing state and sharing records.

## Reports

Use synthetic text. Review screenshots, paths, usernames, logs and settings before sharing.
Automated fixtures use synthetic inputs and private sessions. A model probe can send synthetic
samples to the configured provider and incur charges. Follow [SECURITY.md](../SECURITY.md) for
security reports, without putting passwords, tokens or real drafts in public issues.
