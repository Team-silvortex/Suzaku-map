# Everyday typing on Android

[简体中文参考](../docs/zh-CN/android/typing.md) · [Android start](README.md) · [Smart mode](smart-mode.md) · [Assistant](assistant.md)

Start with **Local practice** in suzaku-map. Use an ordinary text field to test
editor behavior. For an app that suppresses predictions, see
[local conversion](#when-an-app-turns-off-suggestions).

## Try the keyboard

Use **Local practice** for these examples. In an ordinary text field, tap
**Local** if AI typing is active. If you see the [**AI typing** star](smart-mode.md#start-on-the-keyboard),
local suggestions are already selected. The keyboard
opens expanded. The arrow folds it into a [draggable bubble](#switching-keyboards-and-moving-the-bubble).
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
| Type a phrase with spaces | Spaces stay in the draft. Scroll the candidate row to see more choices. |
| Type `mingtianxiawu` in Pinyin | Tap **明天下午** for the short conversion, or open the fan with two continuations. Try **明天下午我会提前到。** |
| Type `please send` in English | On page two, open the fan for **please send me…** and compare three endings. |
| In Pinyin, type `ni` and tap the right arrow next to **1/2** | The second page starts with **你们**. Tap it to replace `ni` once. |
| Tap the width icon beside the fold arrow | Cycle through full width, left hand and right hand. The setting survives switching fields. |
| In a one-handed layout with room beside the keys | Use the two side buttons to switch hands or restore full width in one tap. |
| Press Enter with a local draft | Accept the spelling. A second press can trigger the editor's action, such as Send. [AI typing has different rules](smart-mode.md#try-a-sentence). |
| Delete the final draft character | The composition disappears from the app and keyboard. |

Each page shows up to six local suggestions. Scroll to an edge, then
swipe outward again to change pages. Arrows give the same control without
a gesture. Browsing leaves the spelling untouched. If speech or handwriting
returns the same draft again, the current page stays open. Editing the text
or switching languages returns to page one. The arrows disappear for a single page.

In a narrow window with a source switch, a two-page list puts the page
count and its one available arrow in a single button. Tap anywhere on
the button to change pages. Short portrait windows fold the extra tools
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
selection for review. The center previews the full replacement and
highlights the ending. A long selection scrolls once after a pause. Switching
sectors restarts the preview. Touching the center stops automatic scrolling.
The other sectors stay still. With animations disabled or touch exploration
active, use manual scrolling. Select **Full text** for a wider, scrollable view,
then **Wheel** to compare again. An unusually long suggestion without
alternatives opens directly in the full view.

**Use** applies one original suggestion. Releasing a finger never commits
it. **Cancel** returns to the unchanged spelling. Editing, paging, changing
language, rotating or leaving the field closes the wheel. On short displays
it temporarily takes the letter keys' space. The feature uses the keyboard
window and requires no overlay permission.

On an **AI** wheel, **Continue** asks the approved typing service for one
more round. Each tap can incur a charge. In quick typing the selected
ending's last 256 Unicode code points and its language go with the task
instructions. In Write, the [selected context](smart-mode.md#choose-how-much-to-share)
applies. The result must preserve the editable prefix
exactly. A failed request keeps the current round. **Stop writing**
cancels the wait. **Previous** restores the selected sector from up to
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

### Layout and editor boundaries

On short screens, the tools move up next to the draft. The app stays in
view. Rotating with the same editor connection keeps the draft and page.
An app can restart its input connection during rotation or while you type.
If the letters remain but the composing underline disappears, Android 11
and later can supply an initial snapshot. For up to one second, the
keyboard can mark those letters again if Android reports a restart of the
same field and the binding, options, language, caret and spelling match.
That check only compares the suffix against the keyboard's own spelling.
It never retypes the draft or forwards the snapshot to a model. A different
field or an unverified restart starts a new session. On Android 10, a new
connection leaves existing letters in the app and starts a fresh spelling.

In narrow windows the one-handed layout uses the available width. Pressed keys
light up even when **Haptic feedback** is off. Vibration also depends on the
device and system preferences.

Release a key slightly outside its edge and it still registers. Sliding farther
away cancels that press, even if your thumb moves back. With two thumbs, the
keys take effect in release order. Holding Backspace starts repeat deletion.
Switching editors or rotating cancels held keys, including a pending repeat.
Cancelling a handwriting stroke discards only the unfinished line.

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
the candidate strip. Switching editors discards the previous composition and
pending results. The keyboard does not move drafts between apps.

The offline candidate engine runs locally alongside optional
[smart completion](smart-mode.md#smart-mode-with-your-own-api-key). It does not load a desktop model
configuration, store candidate preferences or require an account. The optional
clipboard drawer reads the current clip when opened. To [try dictation](assistant.md#dictate-a-sentence),
open **Home → Voice input**. Local practice keeps the mic off. The device's
speech service may use the network.
Speech, handwriting and physical keyboards have separate acceptance requirements.

## Switching keyboards and moving the bubble

Tap the globe to return to the previous keyboard. Hold it for Android's
keyboard picker. **Previous keyboard** on the home screen does the same
as a tap. Under **Tools**, open **Keyboard details** to check the build and local engine.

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

Folding the keyboard works without either permission. The folded keyboard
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
