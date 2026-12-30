# Ask the Android keyboard assistant

[简体中文参考](../docs/zh-CN/android/assistant.md) · [Android start](README.md) · [Advanced use](../docs/advanced/README.md) · [Typing](typing.md) · [Smart mode](smart-mode.md)

Use a [local command](#keyboard-assistant) or ask in your own words with
[chat enabled](#enable-chat-in-suzaku-map). Review the proposed changes
before applying them. You can also [revise by voice](#write-and-revise-by-voice).

## Keyboard assistant

Tap **Home → AI Assistant**. If a different keyboard is active, Android
lets you enable or select suzaku-map. Tap the same shortcut again after
the switch. The keyboard opens ready for a question. You can try local
commands without a model. **Finish & clear** clears the trial editor.
**Local practice** keeps both the assistant and microphone off. Its text
never transfers to the trial. Password, private and suggestion-disabled
fields also keep the assistant hidden.

1. Tap **AI Assistant** on the home row. On narrow keyboards look for the guardian
   and **Chat**. The keyboard keeps the app's draft and candidate page separate.
   Only ordinary suggestion-enabled fields can open the assistant.
2. Write a message with the letter keys, switch EN / 中 / 日, or pick a
   word or sentence. Enter finishes a segment. Tap the result or the message
   for a larger view. **Back** returns to the original draft.
3. Tap the mic for a [spoken question](#write-and-revise-by-voice).
   To use handwriting or manual dictation, open the tools and
   review the result. **Add to chat** places the chosen text in the message.
   Picking a different handwriting word while
   holding **Add to chat** cancels that press. Tap again to use the new word.
   The system recognizer can use its own network service on either build.
   Test a synthetic phrase first. Clipboard input is disabled inside chat.
4. Try **Commands** without a model. `/input ja`, `/page next`, `/page previous`,
   `/append text`, `/replace text` and `/clear` prepare one change. Slash
   commands stay local. Confirm a proposal to change the original draft,
   language or page. **Clear chat** discards chat content only.
5. Without an enabled model, **Preview** lets you review a message as a
   replacement draft. With a model, tap **Send** to ask. A reply
   needs review before insertion. **Text only** means the answer contains
   no pending keyboard action, even if the model claims a change. **Review**
   marks a validated proposal that still needs your approval. The IME never
   submits the app's form for you.

With smart completion enabled, open **AI Assistant → Commands**. The first three
buttons preview typing levels. The current preset is highlighted. Swipe
for language and page commands. Tap **Help** for the full local command
list, then **Hide help** to return to the keyboard. You can also enter `/tune quick`,
`/tune balanced` or `/tune deep` locally, even with chat disabled.

A short window can show **Hide** beside
**Help**. **Hide** closes the list and leaves the assistant open.
**Hide help** goes back one step, to the list and the keys.

With chat enabled, try asking “Use faster typing suggestions.” If the
assistant proposes a change, open **Details** to compare settings. Choose
**Keep current** to keep the reply and dismiss the proposal. Choosing
**Use Quick**, for example, asks to save that level. Keep typing while
the star says **Applying typing level…**.

In 0.12.6, look at the assistant key.

- **✓** briefly confirms a save. The accessible label names the level.
- **!** means the keyboard could not confirm the change. Tap the key
  to see which level is active. For example, a newer choice of **Deep**
  can take precedence over a pending switch to **Quick**. If the level
  is unavailable, check the control panel.

The reminder stays with that field. If you switch fields, check
**Commands** after the save finishes. If typing settings change with
the assistant open, the previous highlight and approval expire. You
can still use the language commands. **Keep current** dismisses an
old review and leaves your draft alone. Check the level in **Panel**
or open a fresh assistant when you're done with this conversation.

Changing levels keeps the service, model, permissions and trigger.
It doesn't send your draft. To try the new level on the same spelling,
tap the star. Sentence length doesn't switch levels.

### Keyboard settings with the assistant

Use the hand button for a quick change while typing. For the full controls
tap the gear (under **More** on narrow layouts). The app opens **Typing**
without receiving the current draft. Choose left, full width or right,
or adjust the switches. Open **Theme** for the palette and day/night pair.
Manual controls save immediately. **Reset typing preferences** restores
the layout and three switches. Theme, language pair and bubble position
are independent. Returning to another app can end its
composing span, so use the keyboard assistant to keep typing in place.

The app's **Typing** page adjusts keyboard preferences. The **Typing**
tab inside [Smart mode](smart-mode.md) controls model suggestions.

With [chat enabled](#enable-chat-in-suzaku-map), open **Typing → Ask AI**
or **Theme → Ask AI**. You can also stay in the keyboard and tap **AI Assistant**.

1. Tap **Speak** and say “Move the keys to the right, show numbers and turn
   off vibration.” Check the words and tap **Send**. You can type the same
   request. [Ask on finish](#write-and-revise-by-voice) is optional.
2. Check the three rows on one card. To revise them, say or type “Left
   instead, keep the other two.” Check the replacement card. If the assistant
   asks a question, answer in the same conversation. A reply alone changes
   nothing.
3. Tap **Apply** once to save everything shown on this device or **Keep
   current** to decline. The settings page can only propose the six
   preferences below. A card holds up to five changes because a fixed theme
   and a light/dark pair share one slot. Try “Use Baihu by day and Xuanwu at night.”

In 0.12.6, a check briefly replaces the emblem
on the keyboard assistant key when a keyboard setting is saved. The key
still opens the assistant. You can keep typing or pull down on a word
immediately. The check confirms the settings change only. Your unfinished
spelling stays in the field.

Without chat, **Ask AI** offers local examples. Pick one to preview its
command and effect. You can also type a command in the keyboard assistant
and tap **Preview**. Examples and slash commands stay local even with chat on.
**Settings** returns to manual controls. Closing the tab ends the conversation.

A different editor, an edit to settings elsewhere or a reset invalidates
the pending decision. You can always make a fresh request.
When you return to the same spelling on the same input connection, a ready
smart suggestion can reappear. A cancelled generation never restarts on return.
On a short, wide screen the assistant sits beside the keys. Switching hands
moves the keys to that side. Tap the assistant text to expand or return.

| Setting | Local command | Allowed values |
| --- | --- | --- |
| Layout | `/hand right` | `left`, `full`, `right` |
| Number row | `/numbers on` | `on`, `off` |
| Vibration on key press | `/haptics off` | `on`, `off` |
| Sentence capitalization | `/autocap on` | `on`, `off` |
| Fixed theme or resume system mode | `/theme system` | `suzaku`, `baihu`, `qinglong`, `xuanwu`, `system` |
| System light and dark themes | `/themes baihu xuanwu` | Two theme names in light, dark order |

The [mobile adapter](../src/assistant/mobile.rs) can prepare 13 operations.
Six also work in the [desktop assistant](../docs/assistant.md). The six
preferences above share the [Lese keyboard preview](../docs/development/leselang-integration.md#operation-catalog-and-targets).
The phone-only `suzaku.completion.tune` adjusts an enabled typing profile.
Android runs no external worker. A proposal cannot read the editor,
clipboard, keyboard settings or model credentials.

### Enable chat in suzaku-map

Open [Smart mode](smart-mode.md#smart-mode-with-your-own-api-key) in **suzaku-map**.
Choose a saved service. Use **Advanced** to change the model or format. Check the
full destination and model in the warning before choosing **Enable chat**.
Select **suzaku-map** in the keyboard picker and open **AI Assistant**.
The model must return the [structured response](../src/assistant/mobile.rs)
requested by the client. Plain text or an unsupported proposal cannot run.

**Send** or an explicitly enabled voice question transmits your assistant
message and up to the last two complete exchanges in this chat. For a group
of settings the next request carries the model's proposed values in a short
summary. The device's actual settings and your confirmation stay local.
The phone never attaches the app's draft
to that request. Smart completion has separate permission. The message limit is 1,024
Unicode scalars. You can read replies of up to 2,000. **Preview text** can
prepare up to 1,024 for insertion at once. For a longer reply, ask the
assistant to shorten it first. Model-proposed draft edits have a separate
limit of 256.
Closing chat clears the in-memory conversation. Editing or stopping retires
the pending result. A 30-second timeout includes time spent opening the local
credential. A cancelled call must finish before another can start. There is
no automatic retry. Providers may still process or bill a stopped request.

### Write and revise by voice

1. In **suzaku-map → Typing → Voice input**, read the speech disclosure and allow
   the microphone. This only grants permission. Android's [speech service](https://developer.android.com/reference/android/speech/SpeechRecognizer)
   may process audio online, including in the offline build. Suzaku stores
   no audio. Enable chat separately to ask a model.
2. Open **Home → AI Assistant**, or tap **AI Assistant** on the keyboard in an ordinary
   text field. Select **EN**, **中** or **日**
   for the language you will speak. Tap **Speak** and ask “Write a short
   Christmas greeting for a friend.” Check or edit the transcript and
   tap **Send**. You can type if speech is unavailable.
3. Tap the mic again and say “Make it warmer and shorter.” Repeat as needed.
   The keyboard remembers the two most recent exchanges while the chat is
   open. Tap **Preview text** and review the reply, then choose **Insert** or
   **Replace draft**. Sending the final message in the host app remains up to you.
4. For fewer taps, enable **Voice input → Ask AI when I finish speaking**
   and confirm the recipient. Each tap on **Ask** with an empty assistant
   draft sends one final transcript. It never restarts the mic. If you
   already typed part of the question, use **Send** after reviewing the
   combined draft. Tap **Cancel** to discard an unfinished turn. Approving a
   new chat configuration resets this preference.

Opening the language menu stops an unfinished voice turn, even while
Android is preparing the transcript. A late result cannot send a question.
Dismiss the menu to keep editing the text you typed or to review a
dictation transcript that was already complete. Tap the mic to start again.

### Dictate a sentence

Choose **Home → Voice input**. For first use, read the disclosure, tap
**Allow microphone**, grant permission in Android, then tap **Try dictation**.
Pick your language and tap **Listen**. Opening the exercise and granting
permission both leave the microphone off. Android's speech service may
process audio online.

In an ordinary text field, tap the grid if the tools are folded, then
the microphone. With permission, it listens for one utterance. Otherwise,
tap **Set up**. The words may change while you speak. The insert button
stays dim until the final transcript arrives. Tap **Stop** to end the
utterance early or **Cancel** to return to the keys.
Swipe inside a long transcript to review it. The buttons stay in place.
In Local Pinyin, if you still have a spelling like `nihao`, tap the arrow
beside the words to browse another group without closing the transcript.

- **Insert text** writes those words at the cursor and returns to the keys.
  If you were composing, **Append to draft** keeps the spelling exactly as
  typed and appends the words in one step. To keep **你好** instead of
  `nihao`, choose **你好** first. If the button changes while you hold it,
  lift your finger and tap the new action to insert the transcript.
  The keyboard never presses Send.
- **Redo** starts a new attempt. **Cancel** discards the preview. It keeps
  any word you already chose. Moving the cursor or switching fields ends
  the old recognition turn.
- In the assistant's tools, **Add to chat** puts the words in the question
  for review. The assistant's own **Speak** button has a separate
  [Ask on finish](#write-and-revise-by-voice) option.

If Android stops showing the permission prompt, open the app permissions
from **Typing → Voice input**. If no recognizer is available, check
the system speech service on the device.

### Stickers and emoji

Tap the four squares on the keyboard, then the smiling sticker at the
left of the toolbar. Pick one of eight birds to preview it.
**Use sticker** shares a PNG only when the editor accepts images and there
is no unfinished composition. Some apps send it immediately. The actions
appear where the tabs were, away from the bird you just tapped. If you
press the wrong action, slide off the button to keep reviewing.
**Use text** inserts the displayed alternative, including in the local
practice field. If the app declines the image, nothing else is inserted
until you choose text yourself. **Emoji** adds one of 18 reactions to
the current draft or assistant message. If the device can't display 🥹,
that key shows and inserts 🥺 instead. The built-in
art requires no gallery access, network, or model. Android's [image keyboard
contract](https://developer.android.com/develop/ui/views/touch-and-input/image-keyboard)
lets each host choose which image types it accepts.
