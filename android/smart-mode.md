# Set up smart completion on Android

[Android start](README.md) · [Typing](typing.md) · [Assistant](assistant.md)

Use this guide for the online trial. To try an edit before committing it,
see [Write](#write-a-longer-draft). To limit what leaves the keyboard,
check the [context controls](#choose-how-much-to-share).

## Smart mode with your own API key

In the online build, open **Smart mode → Set up with your API key**.
Ordinary offline typing needs no account. Start on **General**.

1. Choose **OpenAI**, **DeepSeek** or **Other service**. Tap **How do I get
   an API key?** for instructions. The presets fill in an address and
   example model. They cannot check which models your account can use.
   For another Chat Completions-compatible service, enter the full HTTPS
   endpoint. A new base ending in `/v1` expands to `/v1/chat/completions`.
   Check the exact destination.
2. Use a trusted keyboard to enter the key without the word `Bearer`.
   Choose **Save on this phone**. Saving makes no request. Switching
   providers or editing the address clears an unsaved key. For a custom
   service, enter the provider's model name after saving.
3. Saving opens **Model**. Check the model, then choose **Next · Set up typing**.
   Start with **Balanced** under **Typing**. Choose **Try one completion** and confirm the
   service and model. Suzaku sends the fixed sample **Could you send me the**
   with its completion instructions. The preview shows the ending
   and time taken. This single request may cost money. It grants no
   future access and does not test chat.
4. Choose **Enable smart completion**, check what will be sent and confirm.
   Then choose **Try the keyboard**. If you prefer to request each ending
   yourself, choose **Advanced → Tap only** before confirming.

The four tabs stay above the form. **Service** manages the key, **Model**
chooses a proposed model, **Typing** controls smart completion and **Chat**
controls the assistant. Changing tabs never authorizes a request. On the
keyboard, tap the status label to reopen the control panel. **Local**
means this field or draft is local. **AI auto** can request after a pause.
**AI tap** waits for you. A busy label means a request is in progress.
The label cannot tell whether the provider has billed a request.

### Choose a typing level

| Level | When to use it | Longest wait | Endings | OpenAI preset | DeepSeek preset |
| --- | --- | --- | --- | --- | --- |
| Quick | Short replies | 3 s | Up to 2 | Low | Off |
| Balanced | Everyday typing | 5 s | Up to 3 | Low | Low |
| Deep | Longer phrases | 12 s | Up to 3 | High | High |

The last two columns show the requested reasoning effort. A level keeps
the same service, model and trigger. A plain compatible endpoint gets no
reasoning parameter, so the level changes just the deadline and number of
endings. Longer reasoning can increase latency and cost. No level guarantees
an answer. **Local** remains one tap away. The basic OpenAI starter form
proposes Low for Balanced typing and Medium for a separate chat approval.
Check the chosen effort in the confirmation. Advanced uses your chosen wire
format for either task. Saved grants keep their existing settings.

**Advanced** exposes model IDs, wire format, effort, maximum wait, number
of endings and trigger. The [OpenAI Chat Completions](https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create/)
preset starts with [Terra](https://developers.openai.com/api/docs/models/gpt-6.1-terra)
for everyday use. [Sol](https://developers.openai.com/api/docs/models/gpt-6.1-sol)
and [Astra](https://developers.openai.com/api/docs/models/gpt-6-astra) are
editable alternatives. Check [pricing](https://developers.openai.com/api/docs/pricing/)
and availability for your account. [DeepSeek](https://api-docs.deepseek.com/) starts with
`deepseek-flash`. Check the [supported parameters](https://api-docs.deepseek.com/api/create-chat-completion)
before changing the format. **Compatible** uses `max_tokens` and **Chat**
uses `max_completion_tokens`. Plain Compatible and the Chat provider
default omit `reasoning_effort`. The model name never determines the destination.

If the sample times out, try a faster model or allow more time in **Advanced**.
If your provider supports it, try **Chat · reasoning off**. Test the sample
before updating typing. Chat keeps its own approval and model.

### Use different services for typing and chat

The online app can save up to eight services. Use **Advanced → Add
service** to save another key. Choose a service and confirm the task that
should use it. For example, leave typing on the first service, choose the
second and tap **Enable chat**. Switching tabs, viewing another service or
trying a sample never reassigns either task. The picker shows each saved
address and its roles. If a task already has a different destination,
review the proposed switch before confirming it.

Use **Advanced** to load an active typing or chat configuration into the
form. Edit it and confirm the corresponding update. A previous model may
appear as a suggestion when you return to a service. It grants no access.
The active task settings stay separate even if the two tasks use one key.

### Try a sentence

Use **Try smart mode** on the home screen. Hold the language key and
try **EN** with `we can`, **中** with `mingtianxiawu`, or **日** with
`ashitaha`. The private practice field always stays local.

The same row shows one source at a time. The panel label shows the
current mode. Tap the opposite edge to switch sources.

- **AI** keeps the spelling visible while the model works. Tap the prompt
  to request now or tap the busy indicator to stop waiting. The model
  handles intent, misspellings and ranking. Suzaku keeps usable, distinct
  answers in that order. Nothing is inserted on arrival.
- **Local** stops the request and shows the local choices for the same
  spelling. This selection survives a restart. Switching back to **AI**
  leaves the current spelling manual, even after another keystroke.
  Tap to request it, or finish or clear it to start fresh. To revoke
  access, choose **Manage model & key → Turn off smart completion**.

Tap a fully visible short conversion to use it, or hold to preview.
The keyboard allows a direct tap for up to eight letters in a reading
result when the full label fits. Long or clipped results, English
continuations and further rounds open the wheel. Tap the count to see
all choices. Slide along the [inner arc](typing.md#compare-long-continuations).
**Continue** requests another ending for the selected branch. **Previous**
goes back without another request. **Use** replaces the spelling.
**Cancel** keeps it.

With an active spelling in ordinary AI typing, **Enter** takes the first
short conversion only if already visible when pressed. Otherwise it
finishes the literal spelling. Neither action submits the host form.

Automatic completion waits 360–720 ms after ordinary eligible edits.
Two or three Latin letters in Chinese or Japanese wait one second.
A single Latin letter stays manual. More typing cancels the pending timer.
Only the current uncommitted spelling (up to 256 Unicode code points),
its language and task instructions are sent. The request deadline includes
opening the credential. If the service times out, retry explicitly or
switch to **Local**. A stopped or timed-out request can still incur charges.

If nothing appears, check the build, input field, selected source and task
switch. Use the fixed example to distinguish connection and configuration
errors. Check the model ID and request format if the provider rejects a
request. No fallback provider sees your draft. The keyboard never retries
the same operation automatically. A later edit can resume automatic
requests after a short network or rate-limit cooldown.

### Write a longer draft

In an ordinary text field, tap **Write** beside the assistant. If you've
already started typing, tap the spelling in the same place. The keyboard
opens a temporary workspace with its own language switch and undo history.
It can start with the current composition. It never imports the rest of
the app's text.

1. Type normally. Tap the arrow beside the draft to
   read more of it. The original editor stays unchanged.
2. In AI mode, tap the prompt to convert a reading or
   continue the draft. Write always waits for a tap. For instance, with
   请确认会议开始的 already in Write, the model can use those words to
   interpret `shijian`. Adopting 时间 leaves the earlier words intact.
3. Tap a short conversion or choose **Use** in the wheel to update the
   draft. **Undo** takes back a change
   locally. You can type again, change languages or ask for another ending.
4. **Insert** writes to the original editor once. It never presses Send.
   **Back** returns to ordinary typing in one tap. Tap the draft shortcut
   or the spelling to resume. If you've started a different spelling,
   **Replace** explicitly replaces that spelling with the longer draft.
   To empty the draft, expand it and choose **Clear**. You can undo this.

The workspace holds up to 4,096 Unicode code points and 12 undo steps
in memory. With fewer than 100 characters left, the label beside the
draft shows how many more you can type. Only complete suggestions that
fit are shown, in the model's order. If none fit, shorten the draft or
insert it and start another.

On a phone in landscape, the draft and its actions can share one row.
Expand the draft to read it in the space normally used by the keys.
Collapse it to continue typing without moving the receiving field.

Insert before leaving the field. Switching editors or moving
the app's cursor dismisses the open workspace and retires outstanding results.
The keyboard never switches to long-form writing based on sentence length
or changes your chosen model or reasoning level.

#### Choose how much to share

Expand a draft with an eligible spelling and a typing service enabled.
Under **AI sees**, pick **Recent** (the last 256 Unicode code points
by default, which may span a paragraph break) or **Whole draft** (up
to 4,096). The highlight shows the part
of this draft included with the language and task instructions on your
next request. Changing the selection only updates the preview. Switching
scopes retires the old results. Clearing the draft, leaving the field or
changing the typing grant restores **Recent**.

Earlier paragraphs are read-only context. A reading stays separate from
its context. Convert a long reading in segments of up to 256 code points.
In the wheel, **Continue** uses just the chosen branch and its preceding
workspace text, within the same limit. It leaves other branches, undo
steps and all text outside the workspace out of the request.

### How many gestures?

Count each tap, hold and swipe from the open keyboard. These are navigation
targets. Typing, choosing a result and Android permission prompts are
separate steps. A wider toolbar can make a route shorter.

| Target | Route from the keyboard | Gestures |
| --- | --- | --- |
| Previous language | Tap the language key | 1 |
| Another language | Hold the language key, choose a language | 2 |
| Assistant, Write or control panel | Tap **AI**, the spelling area or the mode label | 1 |
| Candidate source in an eligible field | Tap the switch at the edge of the suggestion row | 1 |
| Writing context | Open **Write**, expand the draft, choose a scope | 3 |
| Assistant microphone or command list | Tap **AI**, then the microphone or commands | 2 |
| Collapse | Tap the collapse key | 1 |
| Handedness | Tap the width key. Below 300 dp, open tools first | 1–2 |
| Voice, handwriting, stickers, clipboard or settings | Open tools if folded, tap the tool | 1–2 |
| Automatic capitalization, number row or key vibration | Open settings, then toggle the switch | 2–3 |
| Emoji or the voice recording control | Open the appropriate tool and use its control | 2–3 |
| Keyboard home, typing, theme or tools tab | Tap the mode label, then the tab if needed | 1–2 |
| API configuration | Tap the mode label, **Home** if needed, then manage the model and key | 2–3 |

Short conversions take one tap. Longer suggestions take one tap to
review and one **Use** to accept.
Tap-only input adds the initial request. Each **Continue** is one new
request. **Insert** is a separate step in Write. Comparing several branches,
configuring an endpoint, approving access, pairing and reviewing a proposed
change can take more gestures. Keep their destinations and approvals visible.

### Manage the credential

Return to **Manage model & key → Advanced** to select, replace, import or
delete a key. In the offline build there is one entry and no task settings.
Use the full HTTPS generation URL there.
The token is never redisplayed. A key held by
[Android Keystore](https://developer.android.com/privacy-and-security/keystore)
protects the encrypted URL, origin and token. The record and sharing history
are in the private no-backup directory. Access requires an unlocked phone.
Saving or importing a token never turns on either task. Replacing or deleting
a credential turns off only the tasks using it. Review [OpenAI's key safety guidance](https://help.openai.com/en/articles/5112595-best-practices-for-api-key-safety)
before choosing where to hold a key. A personal phone can be compromised.
Keep shared service credentials on a server you control.
Check the [privacy guide](../docs/privacy.md#model-credentials-and-offline-transfer)
before using voice recognition or a provider.

[Offline pairing](../docs/model-providers.md#offline-pairing) needs no account
or public relay. Camera permission is requested only to scan. Compare both
screens and accept the warnings in person. Leaving the pairing screen or
rotating cancels the exchange. Share only credentials authorized for
distribution. A trusted recipient receives a usable copy that cannot be
recalled by deleting the sender's local record.
