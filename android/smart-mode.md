# Set up smart completion on Android

[简体中文参考](../docs/zh-CN/android/smart-mode.md) · [Android start](README.md) · [Advanced use](../docs/advanced/README.md) · [Typing](typing.md) · [Assistant](assistant.md)

Use this guide for the online trial. To try an edit before committing it,
see [Write](#write-a-longer-draft). To limit what leaves the keyboard,
check the [context controls](#choose-how-much-to-share).

## Start on the keyboard

Tap the **AI typing** star at the edge of the suggestion row in an ordinary
text field. With one saved service and a proposed model, check the address,
model and trigger. The button shows **Enable on pause** or **Enable tap
only**, depending on your saved setting. Scroll for a long address, the
typing level and the limits for **Write**. Tap **Cancel** to keep typing
locally. Requests can cost money.

Confirming does not send text. The current spelling still needs a separate
tap, even if you keep typing. New spellings follow the trigger you approved.

In Quick typing on 0.12.6, changing services
mid-word can show **AI next**. You can still pull down to choose a local word
or erase the spelling. The new service can help with the next word
according to the trigger you chose.

With multiple saved services, tap **Choose service** to open the picker.
With no key or a missing model, tap **Set up in app** to finish setup.
The **AI Assistant** button opens chat separately.
Password, private and suggestions-off fields keep AI typing off.

In **Local practice**, **Try AI** opens a separate trial field and leaves
your local text behind. You can also open **Home → Try smart mode**.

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
keyboard, the status label shows the current mode. Tap it to
reopen the control panel. **AI auto** can request after a pause.
**AI tap** waits for you. A busy label means a request is in progress.
The label cannot tell whether the provider has billed a request.

**Starting with a number?** In 0.12.6,
the status still says **AI auto** or **Hybrid Auto** if that mode
is on. Typing `1` alone makes no request. Keep typing to form `1book`
and the whole spelling can go to the model. To keep it local, tap
**Local** before adding letters. In left-hand mode the switch moves to
the left edge. If the tools cover it in a small window, tap the
four-square button to return to the keyboard.

If you stop a request, switch to Local and return to AI, you can keep
typing. **Previous request closing** clears when the old call ends.
The keyboard leaves the draft in place and waits for a new tap to send it.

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

If the sample times out, check the phone's connection to the provider first.
If you use a VPN with per-app rules, check the route for the installed
suzaku-map app. A browser on the same phone can take a different route.
Check provider usage before retrying. Once the service is reachable,
try a faster model or allow more time in **Advanced**.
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

For an ambiguous abbreviation like `wyzg`, tap **Local** to compare
[dictionary readings](typing.md#local-suggestions-while-typing). If you
misspelled a syllable or want the model to use the preceding sentence,
try **AI typing**. Only [Write](#write-a-longer-draft) supplies the preceding
workspace text for the current reading.

The status label shows the current mode. Tap the button at the other end
of the row to switch between Local and your last AI layout.

- **AI typing** keeps the spelling visible while the model works. Tap the prompt
  to request now or tap the busy indicator to stop waiting. If an answer
  arrives while you press **Stop**, releasing on the button discards that
  answer. Slide off to keep it. If the button changes to **Retry** or a
  suggestion, lift your finger and tap the new label to use it.
  The model handles intent, misspellings and ranking. Suzaku keeps usable, distinct
  answers in that order. Nothing is inserted on arrival.
- **Local** stops the request and shows the local choices for the same
  spelling. This selection survives a restart. To switch back, tap **AI typing**
  or **Hybrid**, depending on which you last used. The current spelling
  stays manual, even after another keystroke.
  Tap to request it, or finish or clear it to start fresh. To revoke
  access, choose **Manage model & key → Turn off smart completion**.

After a rotation or [brief hide](typing.md#hide-and-return-to-a-spelling),
the same verified spelling can recover the choices you had already seen.
The keyboard checks the service and source again. It drops pending replies.
If no answer is visible, tap to ask again. Reopening alone sends nothing.

Tap a fully visible short conversion to use it, or hold to preview.
The keyboard allows a direct tap for a reading result of up to eight
Unicode code points when the full label fits. Long or clipped results, English
continuations and further rounds open the wheel. Tap the count to see
all choices. Slide along the [inner arc](typing.md#compare-long-continuations).
**Continue** requests another ending for the selected branch. **Previous**
goes back without another request. **Use** replaces the spelling.
**Cancel** keeps it.

In 0.12.6, pull down on the suggestions to
[browse the current answer on multiple rows](typing.md#see-more-choices-or-take-just-the-first-word).
When the first short Pinyin conversion has a verified split, you can take
just its opening words. The keyboard keeps matching choices from the
displayed reply in model order. Browsing, taking a word and undoing it
are local actions. A reply that arrives behind a held word or an open
grid cannot take over the next segment.

For example, type `mingtianxiawuqu` and choose **明天下午**. The service
may already have received the original spelling. Switch to English and
ask for a completion. The new request uses only `qu` as input.
The keyboard joins the answer to **明天下午** on the device. Check the
whole phrase before tapping **Use**. Switching languages ends step undo.

With an active spelling in AI-only typing, **Enter** takes the first
short conversion only if the same answer is fully visible both when you
press the key and when you release it.
Otherwise it finishes the literal spelling. Neither action submits the host form.

### Hybrid suggestions

In the 0.12.6 online trial, [set up a service](#smart-mode-with-your-own-api-key)
if this is your first visit. After saving, open **Typing** and turn on
**Hybrid**. To return later, choose **Manage model & key → Typing**.
This saves a layout preference and leaves
AI access and the Local pause unchanged. With AI typing on in an
ordinary field, hold **Local** before you start a word to switch
between AI only and Hybrid. A tap still switches to Local immediately.

1. Type `wyzg` in **中**. The first space belongs to AI. **AI soon** means
   a pause will trigger a request. **Ask AI** waits for a tap. Tap the stop
   icon while a request is in progress to stop waiting.
2. Local choices such as **我要这个** and **无欲则刚** are available beside
   that space. You can use one immediately, even after a timeout. **Retry AI**
   requests another answer. The keyboard never retries on its own.
   If you see **…** at the right edge, swipe left to reveal the next word.
3. Pull down on the suggestions or tap **Show all suggestions** beside the
   spelling. On narrow phones, tap the four-square tools button and choose
   **Show all suggestions**. In windows narrower than 300 dp, close the
   tools to switch sources. A sparkle marks
   model answers. New replies wait until you return to the keys, so the
   choices under your fingers stay put. Tap a short conversion to use it
   or preview an ending before you decide.

If AI shows **我读到这…** and the local row shows **我读到这一页了**,
tap the full word to use it or the shortened one to read it first.
When the whole word fits in the AI slot, the row shows it once.
If you are browsing, return to the start to see the update.

**More ×2** beside that sentence opens two endings. Read them on the
wheel. **Cancel** leaves the spelling in place. Tap the whole sentence
if you only want **我读到这一页了**.

**Enter** prefers a fully visible short AI conversion, then the fully visible
first local choice. Otherwise it keeps the spelling. Partial words,
grouped previews, clipped suggestions and late replies cannot take that
keystroke. For example, if you type `mingtianxiawuq` and see only
prefixes such as **明天**, Enter keeps `mingtianxiawuq`.
Hybrid keeps the same model, request limits and data rules.
It leaves Write, Chat, Local practice and protected fields unchanged.

### When a request starts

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

**Keep a word you chose.** In 0.12.6, type
`mingtianxiawuqu`, choose **明天** and tap the spelling to enter Write.
You can convert `xiawuqu` to **下午去** while keeping **明天**. If you ask
the model, check the highlight first. It can include **明天** as context.
The original field still shows **明天xiawuqu** until you insert the draft.
If the app accepts **Insert**, **明天下午去** replaces that spelling. You
should see **明天** just once.

**Local now** means Write currently offers local words only. If you
brought a protected spelling into Write after changing services,
choosing a word or starting a new line keeps that draft local. You
can finish it locally. A fresh draft can use AI again with a tap.

1. Type normally. Tap the arrow beside the draft to
   read more of it. The original editor stays unchanged.
2. In AI mode, tap the prompt to convert a reading or
   continue the draft. Write always waits for a tap. For instance, with
   请确认会议开始的 already in Write, the model can use those words to
   interpret `shijian`. Adopting 时间 leaves the earlier words intact.
3. Tap a short conversion or choose **Use** in the wheel to update the
   draft. **Undo** takes back a change
   locally. You can type again, change languages or ask for another ending.
4. **Insert** asks the original editor to accept the draft once. It never
   presses Send. If you edit with the other thumb while holding **Insert**,
   **Undo** or **Clear**, lift and tap again on the draft you want.
   **Back** returns to ordinary typing in one tap. Tap the draft shortcut
   or the spelling to resume. If you've started a different spelling,
   **Replace** substitutes the longer draft for that spelling.
   To empty the draft, expand it and choose **Clear**. You can undo this.

If you select text in an app before opening **Write**, the selection
stays in the app. The editor can replace it with the draft you write.
Version 0.12.6 labels this action **Replace**. To keep
the selection intact, return with **Back** instead.

**If the text doesn't appear**

In 0.12.6, an immediate refusal leaves **Write** open. If the keyboard returns to typing and
shows **Check**, look in the original field first. The app might have
accepted the text already. Tap **Check** to see your draft. The reminder
stays in the keyboard for that draft. Use **Reinsert** only if the
passage is still missing. Suzaku never retries by itself.
The shortcut is temporary. A cursor report from the app, another keyboard
action, hiding the keyboard or switching fields can retire it. If you
already see the passage in the app, keep typing there. Editing a checked
draft does not select or update a previously inserted copy. If the field
updates while you hold **Reinsert**, release and look at the cursor
before deciding whether to tap again.

If you only switch languages in Write, tap **Back** and keep typing in
the same field. Reopening Write uses your latest spelling in the language
you picked. Quick typing keeps its own language. A different field starts
fresh.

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
Under **AI sees**, pick **Recent** (the default, up to 256 Unicode code
points) or **Whole draft** (up to 4,096). Recent can cross paragraph
breaks. If the cut lands between a letter and its accent, both stay
outside the excerpt. The highlight shows the part
of this draft included with the language and task instructions on your
next request. Changing the selection only updates the preview. Switching
scopes retires the old results. Clearing the draft, leaving the field or
changing the typing grant restores **Recent**.

Earlier paragraphs are read-only context. A reading stays separate from
its context. Convert a long reading in segments of up to 256 code points.
In the Write wheel, **Continue** uses the chosen branch and its preceding
workspace text within the selected scope, up to 256 code points for
**Recent** or 4,096 for **Whole draft**. It leaves other branches, undo
steps and all text outside the workspace out of the request.

### How many gestures?

Count each tap, hold and swipe from the open keyboard. These are navigation
targets. Typing, choosing a result and Android permission prompts are
separate steps. A wider toolbar can make a route shorter.

| Target | Route from the keyboard | Gestures |
| --- | --- | --- |
| Previous language | Tap the language key | 1 |
| Another language | Hold the language key, choose a language | 2 |
| Assistant, Write or control panel | Tap **AI Assistant**, the spelling area or the mode label | 1 |
| First activation with one configured service | Tap **AI typing**, check the service and confirm the trigger | 2 taps |
| Candidate source after activation | Tap **Local** or **AI typing** on the suggestion row | 1 |
| Writing context | Open **Write**, expand the draft, choose a scope | 3 |
| Assistant microphone or command list | Tap **AI Assistant**, then the microphone or commands | 2 |
| [Hide and return](typing.md#hide-and-return-to-a-spelling) | Tap the down arrow or swipe across letters. Tap the field to return | 1 each way |
| Fold to a draggable bubble | Hold the down arrow | 1 |
| Handedness | Tap the width key. Below 300 dp, open tools first | 1–2 |
| [Dictate one sentence](assistant.md#dictate-a-sentence) after microphone setup | In an eligible field, open tools if folded and tap the microphone. Review the words before inserting | 1–2 |
| Handwriting, stickers, clipboard or settings | Open tools if folded, tap the tool | 1–2 |
| Automatic capitalization, number row or key vibration | Open settings, then toggle the switch | 2–3 |
| Emoji | Open stickers and choose emoji | 2–3 |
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
