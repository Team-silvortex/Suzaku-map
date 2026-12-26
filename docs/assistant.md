# Assistant conversation

The Assistant window has its own model connection and conversation. Input
prediction keeps its existing configuration and consent. Both tasks can use the
same service, but neither inherits the other's permissions or text.

## Open the assistant while typing

In a build from this source tree, select **AI Assistant** on the virtual
keyboard. A compact toolbar shows the guardian and **AI**. On desktop this
opens the same window as the tray and F6. Ordinary typing never opens it
automatically. The [Android keyboard assistant](../android/assistant.md#keyboard-assistant)
opens above the keys. Try `/hand right` and tap **Preview**. For
[layout, number row, vibration, auto caps and themes](../android/assistant.md#keyboard-settings-with-the-assistant),
open **Typing** or **Theme** in the app and tap **Ask AI**. With chat
enabled, speak or type “Right hand, show numbers, no vibration.” Check all
three changes together. Try “Left instead, keep the rest” before tapping
**Apply**. Local examples also work without a model. Only the keyboard
assistant can propose edits to a draft.

Android offers 13 operations and desktop offers 33.
They share six. The phone keeps control over saving local preferences.
[Smart completion](../android/smart-mode.md#smart-mode-with-your-own-api-key)
has its own service, model and permission. On Android, try `/tune quick`,
`/tune balanced` or `/tune deep` to preview an adjustment to enabled
smart completion. The keyboard accepts the same three levels from an
explicit chat proposal. Use **AI → Commands** for local previews without
chat. Review **Details**, then apply the proposed level or choose **Keep
current**. Neither action sends the draft. The phone keeps the service,
model and trigger. This keyboard-only operation is
separate from the desktop completion mode. Neither task enables the other.

For a [spoken draft](../android/assistant.md#write-and-revise-by-voice), tap
**AI → Speak**. Review the transcript and tap **Send**, then ask for edits
in the same keyboard. **Ask on finish** is a separate opt-in for an empty
assistant draft. It covers one utterance per tap. You still choose whether
to insert the reply. To extend a typing suggestion instead, open the
smart strip and choose **Continue** on the wheel. This uses the typing
approval and never borrows the assistant conversation.

On the standalone desktop panel, open Assistant, return with F6 and use
the on-screen keys, handwriting or the available voice tool to compose a
local draft. Finish the current composition. Choose **Insert into chat**
in the assistant strip to copy the displayed draft into your message at
the caret. Review it there before sending. The panel retains its original.
This action is unavailable on a native IBus composition, while a proposal
is pending or when the assistant's model form owns the editor. A changed
draft invalidates the old button press. Voice availability depends on
the host and may use a system service.

## Configure and save

Open **Assistant** from the tray, then **Model settings**. The default is disabled
with no connection.

1. Copy the input connection's identity, or choose a scope and protocol and enter
   the full endpoint, an explicit model ID and an optional credential reference.
   Use the **name** of a variable available to the panel process, or on Linux
   `keyring:assistant` for an [endpoint-bound desktop entry](model-providers.md#ubuntu-keyring).
   Never type a secret into this field. Set an independent entry with
   `suzaku-tool model credential set --endpoint FULL_HTTPS_URL --keyring assistant`.
2. Choose **Apply and save settings**, then enable the assistant model. Copying or applying a
   connection does not enable it or grant cloud consent.
3. For a cloud connection, explicitly allow assistant cloud requests. Apply any
   edited recipient before granting consent. Changing the connection revokes the
   old consent, including when copying the input connection.

**Changes not applied** means the fields differ from the active connection.
Apply the changes before enabling the model. You can still disable the active
model or revoke cloud access. Returning to the conversation and reopening
settings restores the applied fields.

**Use input connection** replaces any unapplied model fields, even when the
input connection already matches the applied assistant connection. Ordinary
background status updates preserve those edits instead. An explicit replacement
clears composition in a replaced model field, but preserves the separate chat
draft and any composition owned by that draft.

Configuration is saved independently in `assistant.json` beside the selected IME
settings file (normally `~/.config/suzaku-ime/assistant.json` on Linux). A custom
`SUZAKU_IME_CONFIG` keeps the assistant in that profile's directory; it must not
itself be named `assistant.json` (case-insensitive), or be a final-component
symlink. These ambiguous paths disable assistant storage without changing the
IME settings. Enablement, connection, assistant consent and
request limits persist. The file stores only the credential reference. The
corresponding variable or unlocked desktop entry must be available on each request.

**Assistant settings loaded** confirms a read of an existing file.
**Saving assistant settings** means the change is active in memory and the
write is pending. Wait for **Assistant settings saved** before relying on it
after a restart. Connection application, identity copying,
enablement and consent changes each save the assistant configuration. If saving
fails, the current in-memory choice remains active and the settings screen shows
that saving was not confirmed. In particular, an unsaved revocation may leave the
previous consent on disk; reload to check the saved state, repair the error and
revoke/apply again before restarting.

**Reload saved settings** discards in-memory settings and reads the saved file.
**Clear saved settings** asks for a second click, disables the assistant and
removes only its configuration file. Both retire conversation and pending
proposals immediately and discard unapplied model fields, even if the current
configuration is already empty. The unsent chat draft remains separate. A failed
reload stays disabled; a failed clear does not
claim that the saved file was removed. Invalid, unsafe or externally changed
files are not silently overwritten. Reload an external edit, or explicitly clear
an invalid small JSON file; oversized or unsafe files require manual repair.
See the scoped [explicit form-reset checks](history/2026-12/assistant-explicit-form-reset.md).

If storage could not be located when the Assistant opened, repair the path or
access problem and choose **Reload saved settings** to try again without
restarting. Only Load retries unresolved storage; Save and Clear never silently
load a file or establish permission to replace it. Once located, the worker keeps
the same path and observed-file conflict checks, including after an I/O error.
An unresolved or still-unsafe path continues to fail closed. See the
[storage recovery record](history/2026-12/assistant-storage-recovery.md).

Closing the Assistant clears its conversation and cancels pending work while
retaining configuration. Opening it after a panel restart loads saved settings,
but does not send a message. Conversation, drafts, replies and grants are never
written to this file. Existing configuration backup/restore does not include it.
Normal process shutdown gives a pending write up to two seconds to finish;
forced termination or slow storage cannot guarantee the latest unsaved change.
The offline `suzaku_tool assistant template` and `assistant check FILE` commands
describe and validate configuration syntax; they do not apply a file to the GUI.

Use the endpoint/protocol conventions in [model configuration](model-providers.md).
Cloud requests follow the same [VPN and connection rules](model-providers.md#using-a-vpn-or-tun).
The assistant requires an explicit model ID: it does not discover a model or
fall back to a different recipient. Silvortex candidate/translation permissions
do not authorize assistant requests; its assistant gateway is not integrated.

## Converse and review proposals

Type a message and use **Send** or Enter. The background worker sends only your
explicit assistant messages and accepted assistant conversation history. It does
not import the IME draft, candidates, surrounding application text or results of
native operations. IME preedit confirmation does not also send the message.

A reply can include one proposed Suzaku operation. Assistant opens the page with
the first visible line of a new answer or operation, even in a short window.
Review the operation name and literal arguments. Use **Previous page / Next page**
or PageUp/PageDown to read long replies and proposal arguments in full.
The model cannot execute its own proposal.
Replies with unsupported operation shapes or candidate indices outside 0–31
are rejected before entering accepted model history. A valid index still needs
an available candidate in the current target; preparation is not authorization.
For a draft operation, a language read or candidate navigation, return to a public input
field in the target application and use **Authorize once** in the native panel
to grant that exact operation. Authority, target, revision checks and receipts
remain owned by the application. If the action or authorization label cannot
fit, enlarge the panel to review both before you authorize. A status message
on its own cannot run an operation. There are no automatic text commits, shell
commands or computer-wide controls.

Slash commands remain local, even if preceded by whitespace (which the strict
local parser rejects). The **Clear draft** quick action proposes clearing the
input draft, not the assistant conversation. Close the assistant to discard its
conversation. See [local commands and one-time grants](development/leselang-integration.md#panel-local-operation-assistant).

### Quick actions

Choose **Edit**, **Candidates**, **Input** or **Translation** above the
composer. Switching groups keeps your message. Selecting an action prepares
a proposal. You can also type a local command without configuring a model.
When space is tight, the transcript and its page controls take priority
over quick actions. Enlarge the window to see all four groups.

| Goal | Local command | What to review |
| --- | --- | --- |
| Move between candidate pages | `/page next` or `/page previous` | Return to the input field and authorize once. The first candidate of the adjacent page is highlighted. Nothing is adopted or committed. |
| Check the raw draft | `/seed` | Choose **Candidates → Original input** and authorize the read in the input panel. |
| Keep writing from the highlight | `/adopt` | Choose **Candidates → Adopt**. Check the highlight in the target field and authorize the edit once. |
| Use a specific candidate | `/adopt N` | Count from 1 across the full list. For example, `/adopt 7` picks the seventh candidate. |
| Undo the last adoption | `/undo` | Choose **Edit → Undo choice** and authorize once in the input panel. The host can restore the previous spelling if it is still available. |
| Change the input language | `/input en`, `/input zh` or `/input ja` | Check the language in the Assistant button and click it. Wait for the Linux host to confirm. |
| Prepare a translation | `/translate fr` | Confirm the target in Assistant. Review the visible draft and recipient in the panel, then click **Translate** to send it. Applying the result is a separate action. |

For example, after `/page next` highlights the first item on the next page,
use `/adopt` to keep writing from it without counting rows. These are separate
proposals. Approve each in the input panel. Without a highlight, the panel asks
you to choose a candidate first. Adoption leaves the text in the editable draft.

If you chose the wrong word, use **Undo choice** before typing further.
For example, adopting `hello` from `hel` and then undoing restores `hel`.
Repeating the same literal choice preserves that undo. Undo never deletes
a character. **Backspace** can delete one if there is no saved choice.
If the host cannot confirm undo, check the draft before acting again.

Use `/candidates` to read the numbered list. You can page through all rows
in the transcript. The list and the approval strip start at **1**. A missing
number keeps the proposal visible with approval disabled. The low-level
`/selected` command still returns the zero-based index, so `0` refers to row 1.
These local reads stay out of messages sent to the model.

Use `/next` or `/previous` for a single candidate. Page navigation stops at
the first and last pages. `/language` reads the current language. A language
change reinterprets the current draft and rebuilds its candidates. Finish a
pending translation or review an existing result first. Older hosts may reject
the change. Suzaku never retries it through the tray control that clears drafts.

Translation targets are `en`, `zh`, `ja`, `ko`, `es`, `fr`, `de` and `pt`.
The local commands also accept `zh-Hans`. Translation uses the input panel's
configured service. Opening the tool sends no draft to either model.

### Review input completion on Linux

Use `/completion` to check the current setting, `/completion deep` to suggest
sentence continuations after a pause or `/completion standard` to return to
shorter suggestions. Press Enter to prepare a proposal, then click its named
button in the Assistant window. You can also ask a configured assistant model
to propose the same change. The command `/mode` still checks whether the input
field has an active composition.

The button waits for the input host to report its settings. For a change,
check the current and proposed modes, such as **Standard completion → Deep
completion**, before confirming. A change shows
**Saving completion mode** until the host responds. A later status check
can update the displayed mode without confirming that your request saved it.
If the change remains unconfirmed, check the current setting before trying
again. Suzaku does not automatically resend it. The proposal preserves the
prediction switch, cloud consent and [timing policy](model-providers.md#choose-how-long-to-wait).
Automatic timing gives deep completion more time. A fixed deadline stays fixed.

### Switch windows and resume a draft

With the standalone input panel open, press and release **F6** to open or
revisit Assistant. Press **Tab** to edit the message at its previous caret.
Press **F6** in Assistant to return to the panel and continue your original
draft. The two editors keep separate text and carets. Switching windows
does not send a message, accept a proposal or commit text.

On Linux, when the two windows overlap, click the exposed part of the
input field to resume typing. To keep your place in the numbered choices,
return directly with **F6** instead.

What a number key does after F6 depends on where you started.

- With the caret in the draft, a digit inserts text at that caret.
- Press **Down** to move to numbered candidates. If the draft and cards
  stayed the same during a direct F6 round trip, a digit still adopts the
  displayed choice. Use **Ctrl+Z** on Linux to undo it.
- If suggestions changed while you were away, you return to editing.
  **3** types a digit. To pick the new third card, press **Down**, check
  the preview and press **3**. Changing the draft or visiting another
  application also ends the previous selection mode.

F6 works inside Suzaku while the independent panel is visible and expanded.
Finish any IME composition first. F6 is unavailable during native candidate
editing, pending native edits or a separate panel settings window. To go
back to another application's field, switch to it yourself. To retrieve
[retained keyboard text](ibus-candidates.md#candidate-display-and-focus),
click the panel's input field explicitly.

If the standalone panel was open before you typed in another application,
finish the external draft first. With the keyboard folded, click **Assistant**
on the empty panel to review the result, then press **F6** to resume the
standalone draft. An automatically opened candidate popup has no such shortcut.

| In Assistant | Result |
| --- | --- |
| Tab or click after returning | Resume editing. Text committed before leaving stays in place. Late IME commits are ignored until you resume. |
| Tab / Shift+Tab in model settings | Move forward or backward among the endpoint, model and environment variable fields. Each remembers its caret. |
| Esc in model settings | Return to the conversation. Unapplied field edits are discarded when you reopen settings. |
| Esc in the conversation | Close Assistant and discard the in-memory conversation and message draft. Use F6 to keep them. |
| Enter or keypad Enter in an active editor | Prepare a local command, send a message or apply valid settings. Shift+Enter does none of these. |

### While composing

Use **←** and **→** to move within the message or the active model field.
**Home** and **End** jump to the ends. **Backspace** removes the character
before the caret and **Delete** removes the one after it. Each step covers one
Unicode scalar, so a combined character or emoji can take several steps.
Click or tap within the message to position the caret. For a model field,
focus it first, then click or tap to reposition. Text from the IME appears
at the caret until you confirm it. The rest of the line stays intact.

If the window becomes too short to show the editor, keyboard input and
Enter pause. Committed text stays in the field. Any unconfirmed IME preview
is cleared. Enlarge the window to resume editing. Enter in a model field
requires the same valid configuration as **Apply and save settings**.

Background settings loads and status updates preserve any active IME composition
in the conversation draft. Clicking that same conversation field again also
preserves composition; it is not a change of input owner. Confirming composition
does not also send the message: release Enter before pressing it again to send.
A replaced or temporarily
locked model-settings field still clears its own preedit. See the scoped
[composition ownership checks](history/2026-12/assistant-composition-ownership.md)
and [same-field click regression](history/2026-12/assistant-composer-refocus.md).

## Waiting and failure

During a settings load, save or clear, you can edit a message or prepare a
local command such as `/draft`. Send and Enter will wait for a new action
from you after storage finishes. A reload discards earlier proposals immediately.
When the read finishes, a local proposal prepared during the wait stays available.

Only one model task runs at a time. Cancel, close or change configuration to
invalidate it; late replies cannot become proposals. A cancelled provider may
still occupy the worker until it returns, so the interface remains busy until
that slot is drained. An expired request reports its timeout on the next owner
poll, even if the adapter is still blocked; its eventual result is discarded.
Send and Enter share the same busy guard, preserving an unsent conversation
draft and the cancellation/timeout notice while old work drains. Local slash
commands remain available. No automatic retry is made. Cancellation, timeout or a
lost response does not prove that the provider did not execute or bill a request.
See the scoped [deadline and retry checks](history/2026-12/assistant-deadline-and-retry.md).

The default assistant policy is 30 seconds and 1024 output tokens. Conversation
requests contain at most 16 messages and 16 KiB of message text; replies allow
2000 Unicode scalars. Serialized HTTP requests are capped at 32 KiB and responses
at 128 KiB. Oversized, malformed or unsupported responses fail without changing
the input draft. Diagnostic messages do not echo provider bodies or credentials.

Current validation uses synthetic local HTTP services and isolated windows.
Real-model instruction quality and cloud-service compatibility still require
separate acceptance. See [implementation boundaries](development/architecture.md#assistant-conversation-and-model-configuration).
