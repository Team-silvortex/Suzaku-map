# Everyday typing on Android

[简体中文参考](../docs/zh-CN/android/typing.md) · [Android start](README.md) · [Smart mode](smart-mode.md) · [Assistant](assistant.md)

Start with **Local practice** in suzaku-map. Use an ordinary text field to test
editor behavior. For an app that suppresses predictions, see
[local conversion](#when-an-app-turns-off-suggestions).

## Try the keyboard

Use **Local practice** for these examples. In an ordinary text field, tap
**Local** if AI typing is active. If the switch says [**AI typing**](smart-mode.md#start-on-the-keyboard)
or **Hybrid**, local suggestions are already selected. The keyboard opens expanded.
**Slide left or right across about three letters** and lift to hide it.
Slide back to cancel. You can also tap the down arrow. Tap the text field
to reopen. Try [returning to an unfinished word](#hide-and-return-to-a-spelling)
in an ordinary field, since Local practice clears its draft when hidden.

On small phones the four-square icon opens the tools. Tap the keyboard icon
to return. For the first examples, start in English.

| Action | Expected result |
| --- | --- |
| Type `hel` and tap **hello** | The suggestion replaces the spelling once. |
| After choosing **hello**, type a space and `w` | **world** follows the spelling. Tap it to complete **hello world**. |
| Type `Hlelo` | Tap **Hello** to correct it, or press Enter to keep **Hlelo**. |
| Type `nihao`, hold **EN** and choose **中** | The spelling stays in place. Tap **你好** to convert it. |
| In **中**, choose **Local** and type `wyzg` | Choose **我要这个** or **无欲则刚**. Press Enter without choosing to keep the letters. |
| Hold **中**, choose **日** and type `sumimasen` | Choose **すみません** or a longer suggestion. |
| Tap **日** once, then tap **中** | The keyboard switches to Pinyin and back to Romaji. Hold to select English again. |
| Type a phrase with spaces | Spaces stay in the draft. Pull down on the suggestions to see them together. |
| Type `mingtianxiawu` in Pinyin | Tap **明天下午** for the short conversion, or open the fan with two continuations. Try **明天下午我会提前到。** |
| Swap two letters in Local Pinyin | Try `nihoa`. Tap **你好** to use the second choice. Press Enter to keep `nihoa`. |
| Type `please send` in English | Swipe left along the row until you see **please send me…**. Open its fan to compare three endings. |
| In Pinyin, type `ni` and pull down on the suggestions | Tap **你们** in the expanded list. The keys return with **你们** in the text field. |
| Tap the width icon beside the down arrow | Cycle through full width, left hand and right hand. The setting survives switching fields. |
| In a one-handed layout with room beside the keys | Use the two side buttons to switch hands or restore full width in one tap. |
| Tap the check mark while spelling a word | In Local mode this keeps the spelling. [AI typing can accept a visible short choice](smart-mode.md#try-a-sentence). To submit, wait until **Send** appears and tap again. |
| Hold **Send** while editing with the other thumb | If you change the text or the app reports a cursor move, lifting your thumb won't send. Review the change and tap **Send** again. |
| Hold Backspace while spelling a word | Deletion stops at the start of this draft. Lift your thumb and press again to delete earlier text. |
| Select text in the app, then press or hold Backspace | The selected text is deleted once. The characters on either side stay in place. |
| Move the cursor while holding Backspace | When the app reports the move, deletion stops. Press again to delete at the new position. |

### See more choices or take just the first word

Try these steps in an ordinary text field with [0.12.6](../docs/releases/0.12.6.md).

* **See all suggestions.** Type `ni` in Local Pinyin. Pull down on the suggestions
  or tap **Show all suggestions** (lines with a down arrow). Look under
  **More** on narrow phones or beside the suggestions in one-handed landscape.
  When the button is in **More**, the tools temporarily take the place of
  the suggestions. Keep typing or tap **More** again to bring them back.
  The choices replace the keys at the same height. Your spelling stays at
  the top. Scroll vertically if needed. Tap **你们** to use it and
  return to the keys. **Back to keys** or Android Back keeps the spelling and
  the original page. In the expanded list, a long suggestion may end
  in **…** after two lines.
  Tap it to read the full sentence. Choose **Use** to accept it
  or **Cancel** to keep your spelling.
* **Take one word.** Type `mingtianxiawuqu`. Tap **明天下午去** to finish, or
  choose **明天** to keep editing `xiawuqu`. Tap **下午** and choose **去**
  to finish in steps. **明天下午** takes you straight to `qu`.
* **Undo a step.** Press Backspace immediately to recover the spelling before
  that choice. Consecutive steps undo in reverse order. Once you type again,
  Backspace edits the new text as usual. The prefix and the remaining letters
  stay in one composition until you finish.

Word choices appear only for verified Pinyin boundaries. Local mode can also
offer a complete word while the last syllable is unfinished. In
[AI typing](smart-mode.md#try-a-sentence) the steps come from the first answer.
With [Hybrid](smart-mode.md#hybrid-suggestions) you can pick a local word
while the model works. Pull down to see more choices without making a request.

Changed your mind mid-pull? Slide back up before lifting your finger to
keep your spelling. If AI offers just **你** for `ni`, a short downward drag
on the word leaves `ni` in place. Tap **你** to choose it.

Prefer a single row? Scroll along it. Local suggestions come in groups of
up to six. Swipe outward once more at the edge to change groups. A screen
reader offers the available previous and next actions on the strip.
Editors without a full list keep the page controls.

In Local Pinyin, the [dictation preview](assistant.md#dictate-a-sentence)
takes the place of the keys. A short downward drag on a word keeps both
your spelling and the transcript. Try `nihao` with two groups of words.
Tap the arrow to see the second group. Tap it again to return to the
first. Choose **你好**, then tap **Cancel** in the preview. The keys
return with **你好** in the field. Type `n` to start the next word.

If you tap a word cut off at the edge, read the whole word in
the preview and choose **Use** or **Cancel**. A fully visible short word
still takes one tap. Browsing leaves the spelling untouched. If speech or handwriting
returns the same draft again, the current page stays open. Editing the text
or switching languages returns to page one.

On compact keyboards with little space or large
text, the words can appear without rank numbers. Their order stays the same.
Short portrait windows fold the extra tools
behind the grid button so they leave room for the spelling.

As you add or delete a letter, the first two positions follow the engine's
best matches. Other suggestions that still fit on the first page keep their
slots where possible. When you scroll to read a sentence, the strip anchors
the most visible surviving suggestion. A pending tap is cancelled if the
strip changes underneath it.

### Compare long continuations

Long suggestions on the same page can share one fan icon and a count.
Tap the icon or its label. Follow the curved track between the center
and the labels with your thumb, or tap a sector. The handle follows your
finger and the selected ending grows. Lifting your finger keeps the
selection for review.

The center highlights what sets the selected ending apart, even when
two of three suggestions share a longer opening. The preview keeps a
little context when there's room. If two meeting times are followed by
the same reminder, the sectors can show just **14:15** and **14:45**.
The preview and screen reader labels keep the entire sentence.

Switching sectors moves to the new ending. If more text follows, it scrolls once
after a pause. Touch the center to stop automatic scrolling.
The other sectors stay still. With animations disabled or touch exploration
active, use manual scrolling. Select **Full text** to read from the start,
then **Wheel** to compare again. An unusually long suggestion without
alternatives opens directly in the full view.

**Use** applies one original suggestion. You can change your mind while
pressing the button. Slide off it before lifting your finger to keep the
preview. **Cancel** returns to the unchanged spelling. Editing, paging, changing
language, rotating or leaving the field closes the wheel. On short displays
it temporarily takes the letter keys' space. The feature uses the keyboard
window and requires no overlay permission.

On an **AI** wheel, **Continue** asks the approved typing service for one
more round. Each tap can incur a charge. In quick typing the selected
ending's last 256 Unicode code points and its language go with the task
instructions. In Write, the [selected context](smart-mode.md#choose-how-much-to-share)
applies. The result must preserve the editable prefix
exactly. A failed request keeps the current round. While you wait, **Stop**
takes the place of **Continue** and **Use** is unavailable. Stopping the
wait cannot cancel a charge the provider has already made.
**Previous** restores the selected sector from up to
12 prior rounds. Closing the wheel discards its branches. A complete
branch can contain up to 4,096 code points. The offline wheel stays local.

The [grouping rules](app/src/main/java/dev/suzaku/android/ime/SuzakuContinuations.kt)
derive a display order from one native page. The [wheel](app/src/main/java/dev/suzaku/android/ime/SuzakuContinuationFan.kt)
keeps every source slot intact. It never constructs a replacement from a
prefix or a shortened sector label. Private fields and app-supplied
completions do not enter this path.

### Local suggestions while typing

For a familiar Chinese phrase, try one lowercase letter per syllable.
For example, `mtxw` gives **明天下午** and `mtzj` offers **明天再见** and
**明天再交** before longer suggestions. This works for phrases in the
dictionary with 3–12 syllables. Use full Pinyin for short words and for
readings that require a separator, such as `xi'an`.

An explicit tap can guide the next spelling in the same field. English
requires a space after the choice. Pinyin and Romaji use the next conversion
directly. Try **请问** followed by `xianzai` for **现在方便吗？**, or **日本語**
followed by `wo` for **を勉強しています。** Only the new part is inserted.
The keyboard uses one short choice in memory. It discards the link on a
field change, cursor move, language switch or deletion of the whole draft.
It never reads the app's surrounding text for these suggestions.

English can offer a single spelling correction when the ordinary list
has only the typed text. It checks adjacent letter swaps, nearby keys
and repeated letters. Valid words, unfinished dictionary prefixes and
ambiguous nearby-key matches keep their ordinary behavior. Corrections
require a tap. They never change the spelling on Space or Enter.

In **Local** Pinyin, if the keyboard would show only the typed letters,
it can offer a second choice for two letters typed out of order. Try
`mingtianxiauw` for **明天下午**. Only one swap of neighboring letters
is considered, and only when it points to a single dictionary reading.
If AI has no useful answer, tap **Local** to check the same spelling
without making another model request.

When the strip has just a spelling and one alternative, a narrow keyboard
can hide the slot numbers and shorten the middle of the spelling to show
the alternative in full. Tap a shortened spelling to review it first.
Screen readers still get both slot numbers and the complete text.

Try `could you send me the` in Local English. On a narrow screen, look
for **…details** next to your draft. Tap it to read the complete sentence
before choosing **Use**. The keyboard keeps the space before `details`.

### Layout and editor boundaries

On short screens, the tools move up next to the draft. The app stays in
view. Rotating with the same editor connection keeps the draft and page.
An app can restart its input connection during rotation or while you type.
If the letters remain but the composing underline disappears, Android 11
and later can supply an initial snapshot. For up to one second, the
keyboard can mark those letters again if Android reports a restart of the
same field and the binding, options, language, caret and spelling match.
That check only compares the suffix against the keyboard's own spelling.
It never retypes the draft or forwards the snapshot to a model. If the
app starts composing a different part of the word, the keyboard leaves
the old spelling alone even if the caret stays put. A different field or
an unverified restart starts a new session. On Android 10, a new connection
leaves existing letters in the app and starts a fresh spelling.

If an AI answer was already visible, a verified return can show it again
under the same typing settings. A pending answer is cancelled. Tap to ask
again. A check mark on a retiring page only finishes the spelling. Wait
for **Send** or **Next** to appear before tapping the app action.

In narrow windows the one-handed layout uses the available width. Pressed keys
light up even when **Haptic feedback** is off. Vibration also depends on the
device and system preferences.

In English, an app can ask for a capital at the start of a sentence.
Tap **Shift** once to reverse the case of the next letter. Tap it twice to
lock capitals, even when the keyboard already shows an automatic capital.
Tap it again to unlock. A delayed cursor update leaves your choice alone.

With two thumbs, hold **Shift** and tap letters with your other thumb.
Press Shift first. The letters change case even if you lift Shift first.
Try holding Shift for `a` and `b`, then letting go and typing `c`. You get
`ABc`. With Caps Lock on, hold Shift for a lowercase letter without
unlocking.

Letter keys allow a little drift. Enter, Backspace and the globe require a
release inside the key. Sliding off cancels the press even if your thumb moves
back. With two thumbs, short words, letters and deletions take effect in
release order. For example, after typing `nihao`, release **你好** before
**H** to start a new spelling at `你好h`. Release **H** first to keep
editing `nihaoh`. The old suggestion can no longer replace it.

Choosing a word disarms a held Enter or Backspace. Changing language, switching editors or
rotating cancels held keys, including a pending repeat.
In **Handwriting**, look for the highlighted word before tapping
**Use text**. The keyboard brings a short word at the edge
into view when you pick it. Cancel a stroke to keep the previous word.
Finishing a new stroke selects the first result again. If the selection
changed while you were holding **Use text**, lift and tap again.

Each letter and deletion updates the editor and offline engine immediately.
If the previous suggestions still await layout, the next UI turn displays
the newest result. The keyboard ignores taps on outdated suggestions and
page controls during that interval. Leaving the field cancels the update.

The initial keyboard leaves the tools drawer unbuilt until you open a tool.
The keyboard gear opens the app without starting dictation. In a field that
supports composition, one background worker prepares the selected language's offline
indexes using fixed samples. It never receives editor text. The first key
can still wait if it arrives while an index is being built. Password and
direct input fields skip this preparation.

### When an app turns off suggestions

In an ordinary text field with Android's
[`TYPE_TEXT_FLAG_NO_SUGGESTIONS`](https://developer.android.com/reference/android/text/InputType#TYPE_TEXT_FLAG_NO_SUGGESTIONS),
hold the language key and choose **中** or **日**. The keyboard converts the
reading locally. For example, `ni` offers **你** and `nihao` offers **你好**.
Tap a conversion to replace the spelling or keep the original letters.
For a draft longer than 256 Unicode code points, the original spelling is
the only choice. Convert shorter segments as you type. English keys enter
text directly when the draft is empty. Predictive completions, corrections,
follow-up suggestions and the assistant stay off in this field.

Passwords, numbers, phone numbers, dates, email addresses and URLs use direct
input. An app that explicitly supplies its own completions retains control of
the candidate strip. If you type another character or move the cursor while
holding an app suggestion, lifting your finger won't choose the old item.
Tap the current suggestion again to select it, even if its label looks the same. Switching editors
discards the previous composition and pending results.

The offline candidate engine runs locally alongside optional
[smart completion](smart-mode.md#smart-mode-with-your-own-api-key). It does not load a desktop model
configuration, store candidate preferences or require an account.
To [try dictation](assistant.md#dictate-a-sentence),
open **Home → Voice input**. Local practice keeps the mic off. The device's
speech service may use the network.
Speech, handwriting and physical keyboards have separate acceptance requirements.

## Check a paste

Open **Clipboard** in the keyboard tools. Check the preview and tap **Paste**.
With `nihao` still underlined, pasting `!` inserts `nihao!`. To get `你好!`,
choose 你好 before opening Clipboard.

* To see a more recent copy, tap **Refresh**. The preview can shorten long
  text and combine spaces. Paste keeps the original text.
* If the copy changes after preview, the first tap updates the preview and
  leaves your spelling in place. Check it before tapping **Paste** again.
* Sensitive clips stay hidden. Paste still inserts them into the current
  app. Use this only in a field you trust. Files and pictures without an
  accompanying text value do not enable Paste.

## Hide and return to a spelling

In the regular keyboard, start on a letter and slide left or right across
about three keys. Release to hide, or slide back to cancel. A second finger
cancels the gesture. Swipe along the suggestion row to scroll it, or pull down to see all choices.
You can also tap the down arrow or use Android Back. These actions leave
the keyboard selected. They do not turn on the floating switcher.

Try this in an ordinary text field. Type `ni` in **中**. Swipe left to the
end of the suggestions, then swipe left again to reach **你们**. Hide the
keyboard and tap just after `ni` in the same field. If the app confirms
the same underlined spelling and caret, you can continue with `hao` and
choose **你好**. Suzaku remembers the page for up to a minute. Returning
does not send another AI request.

In 0.12.6, try the same with
`mingtianxiawuqu` after choosing **明天**. When the same composition
returns, keep typing after `xiawuqu` or press Backspace to undo **明天**.
For an AI draft, tap to ask again. Switching the source or service
retires the old model choices and their undo history.

If you move the caret, the editor changes, or verification takes too long,
the app keeps its text and Suzaku starts a fresh spelling. **Local practice**
does not retain a hidden draft. Finish important text in **Write** before
leaving the field.

## Switching keyboards and moving the bubble

Tap the globe to go back to the previous keyboard. If Android cannot
switch back directly, choose the keyboard in the system picker. Hold the
globe to open that picker yourself. **Previous keyboard** on the home
screen works like a tap. Under **Tools**, open **Keyboard details** to
check the build and local engine.

The two settings under **Keyboard shortcuts** work independently.

- **One-tap activation** is optional on Android 11 and later. Turn on the
  **suzaku-map · Quick switch** service in Accessibility settings. Leave
  its separate **shortcut** off. That shortcut adds a second, system-owned
  button. If you see two buttons, turn off just the system shortcut.
  **Activate suzaku-map** selects this keyboard only after you tap it.
  Without the service, use **Choose keyboard**.
- **Floating switcher** needs permission to display over other apps.
  Drag the bubble to move it. Tap it to switch keyboards, open setup or
  turn the bubble off. It runs until stopped by you or Android. After an
  update or restart, turn it on again if needed.

Hold the down arrow to fold the keyboard into a draggable bubble.
This works without either permission. The folded keyboard
takes over from the floating switcher until you expand or hide it. Tap to
expand. Dragging never applies a suggestion. The switcher also hides on
the lock screen and during credential management and pairing.

While you type in suzaku-map, the floating button stays above the keys
and the continuation wheel. On a short landscape screen it steps aside
if less than 48 dp is available. Closing the wheel or hiding the keyboard
lets it return to your saved position. This adjustment uses only the
height of suzaku-map's own keyboard.

Try moving the caret between the letters in `ni` before changing keyboards.
The switcher leaves the editor in charge of its text and selection. Android
may finish a composing span when the input connection changes. The keyboard
never replays the old draft into a new connection. If the previous keyboard
is no longer available, choose one from Android's picker.

## Keyboard themes

Open **suzaku-map → Theme** to choose a guardian. The keyboard's gear
opens **Typing**, one tab away. The four marks on the selector, the
assistant button and the collapsed keyboard follow the chosen skin.
The launcher keeps the Suzaku bird so you can still find the app.
The [asset generator](../examples/guardian_assets.rs) exports both sizes
from the same [guardian vectors](../src/ime/gpu/guardians.rs) as the desktop.

Turn on **Follow system light and dark modes** for two independent choices.
The default pair is Suzaku for light mode and Xuanwu for dark mode.
Turning this option off restores the last manual choice. The setting
follows Android's light/dark signal, including a scheduled change.
It does not use the clock, location or a background alarm.
