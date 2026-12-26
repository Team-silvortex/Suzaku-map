# Ask the Android keyboard assistant

[Android start](README.md) · [Typing](typing.md) · [Smart mode](smart-mode.md)

Use a [local command](#keyboard-assistant) or ask in your own words with
[chat enabled](#enable-chat-in-suzaku-map). Review the proposed changes
before applying them. You can also [revise by voice](#write-and-revise-by-voice).

## Keyboard assistant

For a first run, select this keyboard in Android, return to setup and tap
**Try AI Assistant** or **Try smart mode**. An empty editor opens. Tap the
keyboard's **AI** button to compose a message. **Finish & clear** clears
only this editor. The original typing exercise requests no personalized
learning, so the assistant stays hidden there. Password, private and
suggestion-disabled editors also keep it hidden.

1. Tap **AI Assistant** on the home row. While typing, look for the guardian
   and **AI**. The keyboard keeps the app's draft and candidate page separate.
   Only ordinary suggestion-enabled fields can open the assistant.
2. Write a message with the letter keys, switch EN / 中 / 日, or pick a
   word or sentence. Enter finishes a segment. Tap the result or the message
   for a larger view. **Back** returns to the original draft.
3. Tap the mic for a [spoken question](#write-and-revise-by-voice).
   To use handwriting or manual dictation, open the tools and
   review the result. **Add to chat** places the chosen text in the message.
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

With smart completion enabled, open **AI → Commands**. The first three
buttons preview typing levels. The current preset is highlighted. Swipe
for language and page commands. Tap **Help** for the full local command
list, then **Hide help** to return to the keyboard. You can also enter `/tune quick`,
`/tune balanced` or `/tune deep` locally, even with chat disabled.

With chat enabled, try asking “Use faster typing suggestions.” If the
assistant proposes a change, open **Details** to compare settings. Choose
**Keep current** to keep the reply and dismiss the proposal. Choosing
**Use Quick**, for example, saves that level until you change it. You can
keep typing while the star says **Applying typing level…**. A level change
alone never sends the draft. Tap the star to ask about the same spelling.
The service, model, permissions and trigger stay unchanged. There is no
automatic rule based on sentence length.

### Keyboard settings with the assistant

Use the hand button for a quick change while typing. For the full controls
tap the gear (under **More** on narrow layouts). The app opens **Typing**
without receiving the current draft. Choose left, full width or right,
or adjust the switches. Open **Theme** for the palette and day/night pair.
Manual controls save immediately. **Reset typing preferences** restores
the layout and three switches. Theme, language pair and bubble position
are independent. Returning to another app can end its
composing span, so use the keyboard assistant to keep typing in place.

With [chat enabled](#enable-chat-in-suzaku-map), open **Typing → Ask AI**
or **Theme → Ask AI**. You can also stay in the keyboard and tap **AI**.

1. Tap **Speak** and say “Move the keys to the right, show numbers and turn
   off vibration.” Check the words and tap **Send**. You can type the same
   request. [Ask on finish](#write-and-revise-by-voice) is optional.
2. Check the three rows on one card. To revise them, say or type “Left
   instead, keep the other two.” Check the replacement card. If the assistant
   asks a question, answer in the same conversation. A reply alone changes
   nothing.
3. Tap **Apply** once to save everything shown on this device or **Keep
   current** to decline. The settings page can only propose the six
   preferences below. Try “Use Baihu by day and Xuanwu at night.”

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
Unicode scalars. A reply can contain up to 2,000. A longer reply can be
read without being inserted. Model-proposed draft edits are limited to 256.
Closing chat clears the in-memory conversation. Editing or stopping retires
the pending result. A 30-second timeout includes time spent opening the local
credential. A cancelled call must finish before another can start. There is
no automatic retry. Providers may still process or bill a stopped request.

### Write and revise by voice

1. In **suzaku-map → Voice input**, read the speech disclosure and allow
   the microphone. This only grants permission. Android's [speech service](https://developer.android.com/reference/android/speech/SpeechRecognizer)
   may process audio online, including in the offline build. Suzaku stores
   no audio. Enable chat separately to ask a model.
2. Open **Try AI Assistant** on the home screen. With smart completion
   enabled this button reads **Try smart mode**. Tap **AI** in the trial
   editor or an ordinary text field. The separate **Local practice** field
   keeps the assistant off. Select **EN**, **中** or **日**
   for the language you will speak. Tap **Speak** and ask “Write a short
   Christmas greeting for a friend.” Check or edit the transcript and
   tap **Send**. You can type if speech is unavailable.
3. Tap the mic again and say “Make it warmer and shorter.” Repeat as needed.
   The keyboard remembers the two most recent exchanges while the chat is
   open. Tap **Preview** and review the full text, then choose **Insert** or
   **Replace draft**. Sending the final message in the host app remains up to you.
4. For fewer taps, enable **Voice input → Ask AI when I finish speaking**
   and confirm the recipient. Each tap on **Ask** with an empty assistant
   draft sends one final transcript. It never restarts the mic. If you
   already typed part of the question, use **Send** after reviewing the
   combined draft. Tap **Cancel** to discard an unfinished turn. Approving a
   new chat configuration resets this preference.

### Stickers and emoji

Tap the four squares on the keyboard, then the smiling sticker at the
left of the toolbar. Pick one of eight birds to preview it.
**Use sticker** shares a PNG only when the editor accepts images and there
is no unfinished composition. Some apps send it immediately. The separate
text button also works in the local practice field. **Emoji** adds one of
18 reactions to the current draft or assistant message. The built-in
art requires no gallery access, network, or model. Android's [image keyboard
contract](https://developer.android.com/develop/ui/views/touch-and-input/image-keyboard)
lets each host choose which image types it accepts.
