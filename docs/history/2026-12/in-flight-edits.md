# When the keyboard changes under a reader's hand

29–30 December 2026 · [First measurements](reading-and-resuming.md) · [Writing decisions](../../development/writing-decisions.md) · [Contract index](../../functional-network.md#contract-relation-lookup)

Local follow-up on the same working tree over [0.12.5](https://github.com/Team-silvortex/Suzaku-map/commit/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a).
All text here is synthetic. The desktop trials used disposable GTK 3
editors, IBus, X11 and Xvfb. The mobile trials used temporary x86_64
Android guests, local editors and controlled replies. These are local
development observations. They do not qualify a download, a phone update
or a live model. Check the APK pair for each observation. The
[desktop and first full mobile runs](#full-local-results-and-limits)
preceded the [typing level and service checks](#saving-a-level-and-changing-services).
For the later builds, see the [handwriting and editor checks](#reading-the-chosen-word-and-returning-to-the-editor)
and [dictation on short screens](keyboard-readback.md).

| If you saw this | Follow the evidence |
| --- | --- |
| A desktop word moved or became a thin line | [Resize while reading](#keeping-a-candidate-in-view) · [What a click inserted](#a-clickable-strip-with-no-readable-word) |
| A draft disappeared after hiding or inserting | [Hide and return](#returning-before-the-editor-catches-up) · [Two writes](#two-insertions-before-the-next-report) · [Separate reports](#when-the-second-report-arrives-separately) · [Reinsert](#a-report-during-reinsert) |
| An old answer mentioned Thursday | [Edit an invitation while waiting](#changing-thursday-to-friday) |
| A scroll selected the word under the finger | [Grouped moves](#moving-through-a-list-without-selecting-a-word) · [Turn back](#turning-back-inside-a-word) · [Next tap](#the-next-tap-at-the-edge) · [Previous field](#a-reminder-from-the-previous-field) · [Desktop with only one choice](#dragging-back-to-the-only-word) |
| The next letter replaced a spelling | [Refused conversions](#a-rejected-word-followed-by-the-next-two-letters) · [Punctuation](#what-a-stationary-caret-can-mean) |
| Switching back from the assistant blocked the next swipe | [Turn off vibration and choose a word](#the-first-word-after-a-keyboard-setting) · [Change the level during a save](#saving-a-level-and-changing-services) |
| A single digit looked private, then the whole word was sent | [Check the mode before the next letter](#when-a-number-becomes-a-word) |
| A matching answer hid the full word | [Compare widths and return to the start](#a-whole-word-beside-a-shortened-lead) · [Read the two endings](#naming-two-endings) |
| The space bar disappeared or the draft was covered | [A short editor with a number row](#short-input-windows) |
| The highlight named a different word from the one inserted | [One more stroke](#which-handwriting-choice-will-go-into-the-draft) · [Tap a partially visible word](#a-short-tap-at-the-edge) |
| Several tests in a row could not open the editor | [A window handoff](#a-window-handoff-that-failed-on-the-second-pass) |

## Keeping a candidate in view

The first failure was at the end of an expanded list. The next was in
the middle. Checking the end alone had hidden an important distinction.
A person who reaches the end wants the last line. A person reading a
particular line wants to keep reading those words even when more fit.

All indices below start at zero. Window sizes are widths in pixels.

| Surface and input | Earlier observation | Independent check after the change |
| --- | --- | --- |
| Window with 32 synthetic choices | Shrinking 900 → 585 or 1100 → 715 lost Q31. The last visible items were Q19 and Q20. A simulated pinch while pressing the docked card also dispatched its old action. | Q31 stayed visible. Releasing the old press produced no action. A new press selected the expected source. The pinch was an injected window event. |
| GTK with 12 choices for `ni` | Shrinking 900 → 585 in the floating layout left index 8 at the bottom. Shrinking 1000 → 715 in the dock left index 10. | Index 11 stayed at the bottom in both layouts. Fresh choices at the start (**你**), end (`ni`) and index 2 (94 characters) each reached GTK once in full. |
| GTK with 12 choices for `qingwashuwu` | The first visible choice was about a poetry reading. After widening, it disappeared. Both layouts reproduced the loss twice. | Both layouts retained the poetry reading in the first row twice. Each new click delivered the full 26 characters once. |

The middle comparison used the same host, offline pack, driver and
ordered suggestions. Only the panel binary changed. The reader scrolled
down two rows, then used the panel's zoom reset. The fixture checked the
candidate identities, selected item and editor revision while browsing.
The text to look for was **青瓦书屋周五下午三点在一楼大厅举办诗歌分享会欢迎参加**.

| Layout | Visible before widening | Old result | New result |
| --- | --- | --- | --- |
| Follow caret 585 → 900 | 3, 4, 5 | 4–9 | 2–7, with 3 beside 2 |
| Bottom dock 715 → 1000 | 3, 4 | 4–7 | 2–5, with 3 beside 2 |

Four additional sessions checked the distinction between resizing and
choosing a new place. In two, narrowing again returned to 3. A deliberate
scroll down and back up in the wide layout established 2 as the new
start. In the other two, a held mouse button covered a full width change
and return. X11 reported the button held at the same location. The panel
presented the changed frames. Release wrote nothing, then a fresh click
there inserted the 26 characters once. Both holds were under 120 ms.

The first middle comparison could not create its private D-Bus socket.
It recorded no input. A separate early dock test assumed that an
externally resized window would return to its original width on its own.
This did not occur without a window manager. The round trips above
explicitly requested both widths. They establish no automatic resizing,
physical pinch, Wayland behavior or human reading speed.

| Middle comparison | SHA-256 |
| --- | --- |
| Panel before | `0c219dfdc88ecd82b6879f491ef3acb74961530bdefb269b8f3e18e9cf48ddb9` |
| Panel after | `f6d50e717d7a243bc97b9740f0ad0aec9775aa8eb2b78bebd91a4709e86b1413` |
| Shared host | `06a17e40dad8103a9306e14966b48f29f50e1d697b7ea5af6af06d899f6ab65e` |
| Shared pack tool | `dad902ee9865f85ecc3356934acd8a7b29ad44fb96de34caee148029f0ce2fe7` |

## Returning before the editor catches up

An earlier Android 10 run lost the composing span after a second hide.
Five isolated repeats passed. A separate test held back the editor's
first selection report deliberately. It reproduced the symptom, without
establishing the cause of that earlier intermittent failure.

The test editor contained **你好** followed by an unfinished `mingtian`.
The expected marked range was 2–10 in Android UTF-16 units. Another
editor with the same spelling had no right to that draft. A refusal to
supply an anchor left the editor's text intact. Under a real batch edit,
the original keyboard failed on Android 10 and 15. Tracking the caret
alone passed twice through ten cases on Android 10 but still failed on
15. With the pending edit tied to its field, the same ten cases passed
twice on each OS. A later selection report retires the old hint. A
return still requires the exact composing start, text and end caret
within 500 ms of requesting verification and 60 seconds of hiding.

A second test picked **明天** in `mingtianxiawuqu` and hid the keyboard
while a reply was outstanding. One failure lost the mark, another lost
the expected request state. The 18-case follow-up passed on each OS.
Reopening twice kept the previous answer out. Backspace undid the choice
and Enter used the complete visible local choice **明天下午去**. The
fixture counted one request. A separate close-report test reproduced a
lost next letter on both guests with a delayed 2 → 10 notification.

## Reading a word after a small scroll

At rest after a two-pixel move, a 92-pixel slice of a 256-pixel button
could still look like the shorter **明天** in the same row. The first
attempt to update the marker earlier still showed the ambiguous text.
The subsequent check distinguished a moving finger from a resting row.
It kept real glyphs during the drag, then marked the clipped word at rest.
The same test APK (`1c3456ad3933`) failed with `6eeac9a45563` and
`4763a0eedae4` and passed three times with `df807defb78c`. These are
SHA-256 prefixes. Four additional drawing cases passed on each guest.

## Editing while a write is outstanding

The editor can receive a request before reporting what happened to its
cursor. Dispatch, visible text, composing span and selection are separate
observations. The fixtures checked the editor contents and counted the
requests independently. Ordinary use does not read the editor paragraph.

| Earlier observation | Independent follow-up |
| --- | --- |
| An editor refused a replacement. Its source still read `nim`, but the user could no longer inspect the **你好** revision. | A live field can offer **Check**. The original spelling remains there until the writer decides what to do. The first English caption exceeded a 50-pixel slot on Android 10 and was shortened. |
| A held action could insert a newer draft, undo a later change or survive an edit back to the same text. An earlier insertion could also close a newer revision. | On each guest the observer saw five failures in seven cases. The same test APK (`619ef8895425`) passed all seven on each with app `6eeac9a45563`. Returning to the old string did not restore an old press. |
| With `old` selected in `AoldB`, inserting `hello` should leave the field at `AhelloB`. The next two letters were for the workspace. A late cursor report caused the second to enter the app. | Both selection directions, a late original spelling and an explicit retry were checked. Five of eight cases failed per guest on the first pass. An additional batched spelling case failed on Android 15. Ten cases passed on each guest with app `10c853b37693` and test `b8001e6ba394`. A real move into the spelling still ended the old preview. |
| In **周四下午开会**, only **下午** should change. | Returning to quick typing preserved that selection. Reopening Write and inserting **上午** left **周四上午开会**, with one observed write. The 14 cases passed on both guests. The first Android 15 setup stopped at an ADB connection error before instrumentation. Its replacement used a fresh guest. |

## Two insertions before the next report

An editor may publish one cursor move for several edits. Conversely, a
single move can be consistent with two *different* drafts. The six cases
below used an editor which could delay reports, accept a write or refuse
it. We counted dispatched texts in that editor and compared its buffer
with the passage in Write. An offset alone would have missed the error.

| What happened while the report was delayed | Earlier result | Expected and observed on the new build |
| --- | --- | --- |
| Hold **Reinsert** as the editor reports accepting `hello` | A single held press sent `hello` twice. | Release sent nothing. A fresh insert of `go` left `hellogo`. |
| Revise to `go` before the first report and insert after it | The last key entered the field. Its composing mark was at 7–8. | The field kept `hellogo`. Write held `goxy`. |
| The editor accepted a retry of `hello` and refused the revision `go` | The last key entered the field at 5–6. | The field kept `hello`. The next two letters stayed with `go`. |
| Both inserts succeeded with a single report from 0 to 7 | The last key entered the field at 7–8. | The field kept `hellogo` with no extra write. Write held `goxy`. |
| Only `hello` reached the field. The later `world` also has five letters. | The review reminder disappeared at 0 → 5. | **Check** reopened `world`. The field still contained `hello`. |
| The person moved to position 6 inside `hellogo` | The association ended. | It still ended. The caret stayed at 6. |

With test APK `6ec6b0f4bbc7`, five of the six failed on each guest with
app `10c853b37693`. App `0d0b79c36dde` passed all six twice on each guest
at double font size. The comparison covers a current attempt and its
immediate predecessor on the same target. Android cursor reports contain
neither the passage nor proof that the receiving app saved it. They
cannot reconstruct an arbitrary sequence of writes.

## A clickable strip with no readable word

A GTK run once showed one host candidate and no visible target after
expansion at 900 × 193. We could not reconstruct the original window
events. A controlled experiment established a narrower result. These
sessions used the same synthetic `qzxv` input, a follow-caret panel,
Xvfb at 1024 × 768 and Vulkan on llvmpipe.

1. Open the on-screen keyboard, observe 900 × 345, then restore the
   former height of 193 externally. In two sessions `f6d50e71` had no
   target after four seconds. In two with `9b9dad32` the panel recovered
   the original candidate pixels at 345. A fresh click in each wrote
   `qzxv` once. There is one correction for a lost height. A second
   constraint can still leave the window short.
2. After that correction, hold the height at 298. On `9b9dad32` the
   card was 3.45 pixels high. A click at panel position (230, 288)
   inserted `qzxv` into GTK even though no word could be read there.
3. An intermediate fix (`86fd1852`) removed the strip but still
   advertised a click. It also lost a six-choice page in a short
   window. The existing panel wake check failed. Two rendering cases
   then pinned down the misleading hint and the missing choices.
4. On `170a8bb8`, a page that can fit in more columns keeps its full
   choices. At 900 × 298, where even that single row could not fit,
   there was no strip, hint, page control or candidate target. Folding
   the keyboard restored the readable choice at 900 × 193. Clicking
   it inserted `qzxv` once.
5. In a separate session a press at (230, 288) spanned the change from
   345 to 298 and back to 345. The X button mask and pointer position
   confirmed the hold. Release left the composition intact and GTK
   empty through 550 ms of observation. One new click wrote `qzxv` once.

The six-choice checks used generated scenes. The real editor received
the one-choice case. The panel can yield the candidate surface to IBus.
These runs did not verify the appearance of a system popup.

### What the observer could establish

One run stopped when the reader decoded a partial UTF-8 character in an
unfinished record. The private drivers now consume complete lines. Tests
split records at byte boundaries and still reject malformed complete
records. A separate experiment initially required a duplicate event even
when the panel returned to the same content. We instead compared X window
geometry, redraws, visible pixels and an independent editor receipt.
Neither recording issue establishes what caused the earlier timeout.

The keypad coverage guard caught an unintended difference from its frozen
pre-navigation file. The new reader had replaced an inline loop there.
The comparison now restores that one exact loop for the original digest.
Missing or duplicate calls, reading a different process and inverting the
window check all fail the comparison. The original baseline and keypad
assertions are unchanged. The documentation check also rejected a
207-line testing guide. Removing repeated build advice kept it under
the original 200-line limit.

## Changing Thursday to Friday

A writer typed `join us on thursday` in Android Write and requested an
ending. While the test provider held that request, the writer changed
the day to `friday`. The old ending was then released. No answer appeared
for Thursday. The field was still empty and the fixture had received one
request. The writer tapped again. The second request contained
`join us on friday` with no preceding paragraph or full-passage grant.

The second reply placed the obsolete Thursday version ahead of
`join us on friday for lunch.`. The writer could review and adopt the
Friday version. **Undo** removed only ` for lunch.` and left Friday intact.
Only **Insert** put `join us on friday` in the field. The other editor
stayed empty. There were two explicit requests. This exercised the
[existing Write interaction](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeWritingCases.kt)
with a controlled provider. It gives no evidence of model quality or
automatic task resumption.

## When the second report arrives separately

A writer explicitly requested `hello` twice, then reopened Write and
typed `x`. The test editor received both insertions. While it held the end
of its batch, the fixture published the first caret at 5. A press already
in progress could no longer reinsert the passage. The editor then reported
the second caret at 10. On the earlier build the keyboard treated this
move as a reason to leave Write. The next key, `y`, appeared in the app as
a new composing span at 10–11.

An unchanged retry can still retire **Check** after the first matching
report when the workspace is closed. If it has been reopened on the same
draft, one more exact position can account for the second insertion.
The revised test observed `hellohello` in the field, `helloxy` in Write
and exactly two dispatches. A real cursor move to the identical offset
cannot be distinguished from a report by position alone.

### A report during Reinsert

One Android 10 run left **Check** visible after the editor had received
`hello`. A separate run reproduced it as the first case. Both the actual
button and its accessibility label still read **Check**, with editor and
window focus intact. Those runs did not record the order of the callbacks.

[The controlled case](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeWriteBackCases.kt)
refused the first attempt, accepted a deliberate retry and reported the
caret at 5 before the second call returned. The original button was still
attached. The keyboard mistook it for a fresh review and waited for
another report. The fix distinguishes a new visit to that particular
attempt from the panel that sent it. Neither report initiates a write.

With test APK `b43d0e67201e` the controlled case failed on both guests
against `3c343e763d1f`. Against `9c3d2b18c4af` each guest passed all four
cases three times at double type size. These include the original retry,
the controlled callback, the split reports above and two different drafts
of equal length. Matching offsets alone still cannot identify which draft
an editor accepted.

## Moving through a list without selecting a word

During a complete Android 10 run, the keyboard opened the candidate list
for `ni`. A window-level swipe then timed out waiting for the scroll
position to advance. The guest still had focus. The recorded observations
do not say how the window delivered the motion samples. A separate
controlled test kept the starting point on a real tile, grouped five
positions in a single move and paused at the end before lifting. In both
guests the content stayed at zero despite the upward movement of 58 and
225 pixels respectively. In the revised grid the first move contributes
only the distance beyond the system's touch slop. The native scroll
view continues to handle subsequent motion. An upward drag and the
return drag each moved the list. A fresh tap then selected **你**.

All four scenarios used test APK `f0363adab95f` at double font size.
With app `0d0b79c36dde`, both guests failed the split-report and grouped
motion checks. The invitation and the separate window-level **你们**
selection passed. App `66405f021920` then passed all four twice on
each guest. The invitation case already worked before the fixes.
Neither a passed repeat nor the controlled reproduction identifies the
cause of the original window-level timeout.

### Turning back inside a word

The next check used one finger throughout. Start at the centre of
**你**. Move up by the system touch slop plus three pixels and return to
the centre, all within the button. Hold still, then lift. Separate moves
cancelled the tap. Delivering the same path in one move with history
selected the word on both guests. The text was still in the same place.

The expanded list now checks previous points in that move when Android
has left the event with a word. Crossing the threshold and coming back
disarms the tap without inventing a scroll. The negative control stops
one pixel below the threshold and still selects **你**. The other check
still needs the list to move out and back on two separate drags.

At double font size, test APK `4fa2643c91c3` reproduced the accidental
tap with `66405f021920` on API 29 and 35. Both checks then passed twice
on each with `d05b78c451a4`. Another run on API 29 at normal type and on
API 35 at double type passed all five checks including the invitation,
the split reports and the window swipe. The gesture with grouped points
was delivered to the real view hierarchy in a test. The separate window
swipe did not prescribe how Android grouped events.

### The next tap at the edge

The return drag above exposed a different failure on Android 15. In a
full run the list stayed open even on the next light tap. The editor
still held `ni`. In a repeat with extra observations the first press
reached the word and the next two never armed it. The grid remained
attached at scroll offset zero throughout.

A [separate check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeCandidateGridCases.kt)
uses two distinct presses at the top of the same list. One goes three
pixels beyond the system's drag threshold, returns and lifts. The next
starts 30 ms later in event time, moves one pixel less than the threshold
and returns. Both are dispatched before another frame. The second press
never armed **你** on Android 15. The same case passed on Android 10.

We disabled overscroll feedback only in the expanded grid. Test APK
`46164d9b958f` checked both app builds. Android 15 failed both the new
check and the original return case with `9c3d2b18c4af`. With
`d7ec6de47628` each guest passed all four checks four times. They cover
both return paths, a grouped drag and a separate swipe through the input
window. These tests cover event handling on the two virtual devices,
without measuring how often people make the gesture.

### A reminder from the previous field

A window swipe failed again in a longer Android 10 run. The same
installation later failed a sequence of six cases. The last gesture
started over a word in a 132 px viewport. Its vertical coordinate moved
from 104 to 20, yet the maximum scroll offset stayed at zero. The
original grid was still attached. All events in the window trace,
including the initial press, went unhandled.

A diagnostic version of the test observed a second fact. The first press
had Android's obscured flag and lay inside a still-visible **Check**
reminder belonging to the previous field. The receiving grid correctly
declined that press. A separate two-case sequence failed even
earlier, while opening the grid. The earlier runs without a window trace
cannot establish that every missed gesture had the same cause.

**Check** now stays with the reopened passage. The keyboard keeps the
field reminder, the **Reinsert** label and the spoken warning. No
separate reminder window follows the user into a new editor. The grid
still rejects obscured touches. With test APK `25817c31a0ce` and app
`d7ec6de47628` the six-case sequence failed on Android 10. With the same
test and app `1784a40d3345` it passed four times. Each guest also passed
the two-case sequence three times. A separate control on each guest
started a fling, stopped it with a press and checked that only a later
choice wrote **你**. This control covers the start of a programmatically
requested fling.

The [permanent scenario](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeWriteBackCases.kt)
uses an ordinary refused insertion, opens **Check** and moves directly
to a second editor without a settling delay. It pulls down on the first
choice for `ni`, scrolls if needed and selects **你们**. The first field
stayed empty with one attempted insertion. The new one received **你们**
alone and returned to the keys at the same panel height. The temporary
window observer was absent. With test APK `994b15d24b96` the two guests
each passed the eleven focused checks at double size and nineteen at
normal size. Neither run used a physical touch screen.

## A rejected word followed by the next two letters

The synthetic Android editor records the requested **你**, refuses it
and keeps the mark under `ni`. This exercises a dispatch that the
keyboard sees as successful. If the next **x** replaces that marked
range, the field has one character and a 0–1 mark. The intended result
is `nix` with 2–3 marked, then `nixy` with 2–4 marked. Exactly one
request to commit **你** is allowed in either case.

On app `d05b78c451a4` with test `0d731f333baf`, both Android versions
failed the model and local paths. The first failure on each showed
length 1 and a 0–1 mark. An auxiliary focus probe lost the disposable
guest during teardown. A separate API 29 run with the same APKs
recorded the same range for the local choice. An edit to `nihaox` and
back to `nihao` kept the local first choice. We kept that counterexample.

[Quick typing](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt)
now requests the end of the previous mark **after** dispatching a
replacement to the same editor. Ending it before dispatch could append
a conversion after its spelling. The workspace keeps its separate
**Check** flow. A field that refuses to end a mark as well is outside
the trial. No assumption about the field's acceptance triggers a retry.

With `1a130ad062e1` and test `1af68c997371`, both guests passed seven
focused checks, including refused local and model words, immediate
typing after a successful conversion, the local tap during a reply,
two workspace checks and the edit back to the same spelling.

### What a stationary caret can mean

An independent review found a side effect of that change. Finishing
`hi` followed by a comma and a space can produce separate positions
`2 → 2 → 3 → 4`. A stationary caret can also follow a shorter word and
a comma reported together. Consuming the unchanged position as an
abandoned mark lost the later punctuation. One of 27 JVM checks failed.
[The same tests](../../../android/app/src/test/java/dev/suzaku/android/ime/SuzakuNextWordTest.kt)
then passed when the expected edit sequence took priority. The recorded
positions are synthetic. A cursor report cannot establish what an
editor saved.

## A whole word beside a shortened lead

In Hybrid mode the user could read `我读到这一页了` while a request was
waiting. The moment a reply proposed the same sentence, the readable
copy vanished. In the [local editor exercise](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridLeadCases.kt)
the first reply timed out and the tester explicitly requested another.
At twice the normal font scale the API 29 device gave the answer 91 px.
The model held all seven characters. The label showed only the beginning.
On the larger API 35 guest the answer fitted and the same case passed.

The strip now removes a matching local conversion only if the model's
whole choice fits where it can be accepted. A prefix, a continuation and
a whole-word action can still have different effects. The clipped answer
remains available for inspection. The test APK starting `1af68c997371`
failed with app `d05b78c451a4` on API 29. With `6a5b673fd27d` both guests
passed the seven related cases. Each run checked the editor after Enter.

A separate test exercised a reader already browsing alternatives. It
reduced the space for the answer from 120 to 72 dp with the local row
scrolled 12 px. The strip stayed put but never offered the full word
again on return. The failure report shows the two endings and the raw
spelling. A second case in the same batch failed the relative text size
check on API 29 and the visible ending count check on API 35. The passive
observer recorded both failures per guest. The runner surfaced the
timeout first.

Returning to the start now reconciles the visible copy after a press
ends. A clipped preview uses a smaller size and a group keeps its count
in view. With the same test APK (`81963f35da73`), app `0acda04eda6b`
passed all five cases on each guest after the failures on `d40832aa0cb0`.
The resize used a single reply and Enter inserted the full sentence.
These examples establish legibility and selection on those layouts.
They say nothing about which sentence a model would produce.

### Naming two endings

On the wider phone the complete answer still sat beside a cropped copy
of its opening. That second control opened two endings. With test APK
`fc47c73b0fc2`, the API 35 case identified the repetition on app
`0acda04eda6b`. With `68c80432a102`, each guest passed the five cases.
When the displayed conversion also begins the very next group, the
control can read **More ×2** (续写 ×2). The [comparison](../../../android/app/src/main/java/dev/suzaku/android/ime/HybridCandidates.kt)
allows a connecting comma or trailing space. A different phrase or a
question mark keeps its own group opening. The wheel still uses the
unmodified texts in their original order.

The screenshots caught a second issue. The command on API 35 used
76.125 px type beside a 42.90 px answer. At a controlled 120 dp model
width on API 29 the English command lost nine characters. Test APK
`d1d9520ff7d5` failed one case per guest with `68c80432a102`. With
`3c343e763d1f` both guests passed the same five cases and produced seven
keyboard drawings. At double font scale, the compact English caption
fitted. On the Chinese interface the count stayed within 1.25 times the
size of the complete answer and its target stayed at least 48 dp on each
axis. Opening the wheel showed `我读到这一页了，我先做个记号。`.
Cancel left the spelling in the editor. Enter then wrote only
`我读到这一页了`. The fixture counted two calls, the original timeout
and the explicit retry. No new request was needed to look at the endings.

## Dragging back to the only word

The first Android example of a slide that returned to its starting point
suggested a desktop comparison. The existing [GTK test](../../../scripts/test-linux-native-candidates.py)
already moved the pointer 15 pixels down and back over the first word of
a multi-page list. What if there was no list to open?

The same script (SHA-256 starting `8d5a95a6570`) drove a held left button
over the sole English choice `qzxv`. The test held each moved position
for 40 ms. In a private GTK text view the expected buffer was empty.
With panel `170a8bb8`, the follow-caret and bottom layouts each recorded
one insertion of `qzxv`. A separate rendering check showed that a single
page still displayed two disabled arrows. Those arrows had no active
targets. They did not cause the insertion.

[The panel](../../../src/bin/panel/candidate_list.rs) now remembers
movement outside the configured tap margin even when there is no list
to pull open. The single-page counter stays visible without the arrows.
The final page of seven choices still has a way back even though that
page contains only one word.

Panel `b7cd8294` preserved the composition and empty editor on release.
The next deliberate click inserted exactly one word. The follow-caret
(38 cases), bottom (47) and automatic (50) suites each passed in two
separate GTK sessions, once with the default event delivery and once
with synchronous delivery. These are two observations of the same
workflows. They used XTest on a private X11 display. Actual touch motion
and events that never reach the window remain outside this evidence.

## The first word after a keyboard setting

A local [assistant command](../../../android/assistant.md#keyboard-settings-with-the-assistant)
turns off vibration after review. Immediately type `ni`, pull down on the
first word, scroll if needed and choose **你们**. The spelling should stay
editable until the tap. Only the first field should receive **你们**, and
the keyboard should return at its original height.

With app `1784a40d3345` and test `248f249deaa8` the first swipe on the
320 dp Android 10 guest left the offset at zero. The other two gestures
in the group passed. The Android 15 guest passed two rounds. Both used
double text size. The first diagnostic found an obscured press but could
not identify the notice from an accessibility window query. A separate
test build (`2e8479670577`) checked the app's own visible message window
at press time. The point (153, 104) in the 306 × 132 px grid lay inside
**Keyboard settings updated**. Android flagged the touch as obscured.
This reproduces a second case of [a notice covering the next gesture](#a-reminder-from-the-previous-field),
this time within a single editor.

After a successful change, [the assistant key](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardDock.kt)
briefly shows a check in place of the emblem. It keeps the assistant
label and includes the save result in the accessible description.
The existing obscured-touch filter stays in place. App `4a29e1723d86`
passed the original three cases three times on each guest with the
same test APK `248f249deaa8` and no window observer.

A separate appearance test initially failed because it cast the new
icon container to a layer list. The [appearance check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeAppearanceCases.kt)
now inspects the visible drawable, compares the check with its themed
reference and still compares all four emblems and collapsed buttons
with their original references. A [second check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeAssistantCases.kt)
keeps `hi` composed, checks the same controls and bounds, reopens the
assistant and changes editor. The save notice did not carry over. The
same app with test `0f07fa2afdbe` passed all nine focused checks on each
guest. Comparing the original keyboard drawings before and after saving,
the changed pixels fit in a 19 × 19 px area on Android 10 and 65 × 63 px
on Android 15. The tests inspect the accessible label and live region.
They do not establish what a screen reader spoke or how a phone vibrated.

## Full local results and limits

These independent runs followed the fixes above. The two x86_64 Android
Debug APKs had the same SHA-256 digests across all four full runs.

| APK | SHA-256 |
| --- | --- |
| Application | `4a29e1723d8619803dc218de6a80056b949a62f333947d28cb021afe1f85b816` |
| Instrumentation | `0f07fa2afdbe842d7fea3126f6fbaa6eca97aafe03c3a8579e8df43e7ea72c96` |

| Guest and interface | Default text | Double text |
| --- | --- | --- |
| Android 10, English | 356 passed | 356 passed |
| Android 15, Simplified Chinese | 355 passed, one skipped | 355 passed, one skipped |

The [runner](../../../scripts/android-emulator.py) exercises the system
theme toggle only on Android 10. That was the sole skip on Android 15.
Another 25 overlapping cases passed at 1.3× in English on Android 10
and at 1.5× in Simplified Chinese and 2× in English on Android 15. They
included keyboard settings, long labels, language menus, the wheel and
the first gesture back. The Android JVM suite passed 253 tests with
no skips. The Debug and Online lint reports retained their earlier
14 and 12 warnings respectively.

The Linux follow, bottom and automatic layouts passed 38, 47 and 50
workflows respectively on panel `b7cd8294ebce`. Each suite also passed
with synchronous GTK input. On those binaries the private desktop
checked 47 stock popup cases, 49 keyboard cases and four keypad groups,
seven assistant cases and seven delayed-response cases. The assistant
suite also passed with synchronous input. These runs share scenarios.
The delayed replies came from a local fixture.

The separate UI check stopped after eleven passes on a discrete Vulkan
device. The main surface reported device loss at 900 × 480. Its cause
remains open. A later run limited to Mesa llvmpipe passed all 26 UI
tests. All 28 device initializations in that run used software rendering.

A previous Rust run stopped after 74 result groups with a termination
signal. The reason is unknown. The later all-feature run completed in
one process invocation with 155 distinct result groups, including
documentation tests. It passed 3,896 tests with zero failures, 43
existing ignores and zero filtered tests. Formatting and strict
Clippy also passed.

## Saving a level and changing services

A save has two outcomes worth checking. Did the intended setting take
effect? Could the writer use the next word immediately? These checks use
the same disposable editors as above. Short APK identifiers below are
the first 12 hexadecimal digits of SHA-256.

On Android 10 with app `4a29e1723d86`, two separate keyboard messages
intercepted the next gesture. The editor stayed focused throughout.

| Action before the gesture | Where the keyboard's message overlapped the next touch | Result |
| --- | --- | --- |
| Apply Quick while using local words | (153, 104) in the 306 × 132 px expanded list | One upward swipe left the scroll offset at zero. |
| Replace the service while composing `ni` and tap the source control | (24, 24) in the 48 × 48 px first word | A pull failed to open the grid. The same pull worked without the tap. |

Temporary probes `215ea62c2f56` and `cd080f389f46` compared the touch
with the bounds of the matching message in the test app's windows.
Android marked both presses as obscured. The remedies keep that filter.
A successful save changes the emblem on the assistant key. The key still
opens the assistant. An old spelling in Quick typing displays **AI next**
in the space usually occupied by the source switch. It can still offer
local words. Choosing **你们** and then requesting `nihao` sent just
`nihao` to the fixture.

Instrumentation `80c54d92c963` recorded three failures in five checks on
Android 10 and one on Android 15 with that earlier app. The Android 15
failure was a missing named confirmation. The blocked gestures were
specific to the Android 10 reproduction.

An intermediate fix passed those five checks on Android 10. On Android
15 the two-line label needed 84 px inside 78 px. The keyboard used
Simplified Chinese, but the confirmation named the level in English.
The final label uses the keyboard language, with more vertical space
inside the same button.

One new assertion compared an empty preview to a nonempty one. On the
wide guest, typing made room for a 126 px expand button. Saving did
not move it. The check now accounts for that entire width and compares
the same text before and after save. App `b9525cb08513` and tests
`28c92e802c92` passed 11 overlapping checks three times per guest at
double text size.

### When a number becomes a word

Three drafts can all have local words on screen. Only one of these
examples can start a request just by adding letters.

| What the writer did | What the fixture observed |
| --- | --- |
| In automatic English typing, press `1` and then type `book` | The number alone made no request. The complete spelling `1book` qualified on pause. |
| At `1`, choose Local and return to AI before typing `book` | The mode changed to tap. The scheduler test checked there was no timer. The editor test requested `1book` explicitly. |
| Bring the old service's `ni` into Write, choose **你**, then type `hao` | No model action appeared for **你hao**. After clearing the workspace, an explicit request for `zai` sent just that reading with empty prior context. The original field still contained `ni`. |

In the first build, the number carried a promise that the draft would
stay local. The same key was disabled, preventing a switch to Local.
Write promised AI on the next word even when the whole draft was
protected. The first Write test also tried to clear a collapsed draft.
After expanding it first, all three product discrepancies reproduced
on Android 10 with app `b9525cb08513` and tests `ba3096b2ee9a`. The same
tests passed on both guests with app `da0a577d1074`. Later tests checked
the actual label, action, context and reading. The Hybrid test at first
expected `1book club` in the suggestion slot. The slot shows **club**.
The review must show **1book club** with the original field unchanged.

### A second choice during a save

The writer chose Quick, then selected Deep while the first save was
queued. The earlier request could no longer replace Deep. On Android
10, the failure message still covered the next swipe. A separate probe
on app `da0a577d1074` with tests `d454cbad8f8e` confirmed the same
(153, 104) overlap and the same zero scroll offset. That gesture
failure did not reproduce on Android 15.

The assistant key now shows **!** if a save cannot be confirmed in
the same field. The writer can keep typing, then open the assistant
to see the level read on that visit. The fixture reported **Deep**,
preserved `hi` in the original editor, and dropped the notice on a
new visit or in another field. Both guests passed the seven focused
checks with app `565339f27a71` and tests `e9d97f7720f9`. This established
the first read on opening. It did not test a further change with the
assistant still open.

### When the level changes again

First we compared the keyboard with the same word under the finger
before and after a successful save. With app `6b3362933e61` and tests
`e9d97f7720f9`, both guests passed 18 overlapping checks three times
at double font scale. The changed pixels in each pair fit inside the
assistant emblem. The bounding rectangles measured 19 × 19 px on the
320 px English keyboard and 65 × 63 px on the 1,080 px Chinese keyboard.
This comparison says where the visible feedback appeared. It cannot
tell us whether a person noticed it.

The same app failed three new checks on Android 10. The writer kept
the assistant open and changed the level through the settings store.
The fixture did not navigate to another app.

| Where the writer was | What stayed behind | What to look for now |
| --- | --- | --- |
| Reading **Deep** after a conflict | The caption still called Deep current after a switch to Balanced | The caption expires. The original spelling remains editable. |
| Looking at **Commands** | Balanced stayed selected after a switch to Deep | The three presets retire in place. The language keys remain available. |
| Reviewing **Quick** | The old Apply button was still enabled | The review loses authority. A writer can dismiss it and keep typing. |

The third failure concerned the available button. We did not observe
an old change overwriting a new one. The identical tests `6108cac246a9`
passed on both guests with app `9cb9673e6d24`. Later checks also ask
for a readable explanation, a fresh selection on reopening and no
revival of the old approval when a setting returns to its earlier value.

App `a07796f42778` and tests `7c4d2f9107c9` passed those stronger checks
in a set of 21 cases repeated three times per guest at double font scale.
The first result is specific to the opened conversation. The writer
could keep using the editor without applying or retrying an earlier
change. These checks used the standard display heights.

## Short input windows

The height mattered even when the width, density and text scale stayed
fixed. A shorter guest helped separate three different failures. The
regular test displays were 320 × 640 at 160 dpi and 1080 × 2400 at
420 dpi. These additional runs used the same images and 200% font scale.

| Display and language | What the writer could see | Evidence |
| --- | --- | --- |
| 320 × 520, English | Commands had no visible explanation. This also affected the local command list with no model enabled. | App `a07796f42778` failed all four selected checks. |
| Same display, first layout change | Sharing the action row made the message visible. It wrapped to three lines, 51 px in 44 px. | All four still failed with `023b925ad9fe`. With shorter English text, app `563a200c311e` passed the four. All three checks used test APK `7c4d2f9107c9`. |
| 1080 × 1260, Simplified Chinese | After a language preview the handwriting canvas lost 60 px at its lower edge. | The visible rectangle was 418 px high for a 478 px canvas on `563a200c311e`. |
| 1080 × 1320, Simplified Chinese | The taller guest could open Commands and pass the earlier tests even though the space bar was cut off. | A new check found 72 of 128 px visible on that key with `563a200c311e`. The test APK was `d9d266b193b1`. |

The stronger checks also caught missing space below two lines of
Chinese at 1080 × 1260. The text occupied 108 px. With padding the
view needed 124 px in a 116 px row. All six cases failed at that
earlier check. An initial attempt had lost contact with the temporary
guest before instrumentation. It contributes no case results.

Restoring the keyboard alone proved insufficient. With the same
`d9d266b193b1` tests, app `522cc1a5ef6e` passed the six cases at all
three shorter heights. The space bar and the handwriting canvas fit.

A separate test (`3ad0c95b6920`) checked where the original text
actually appeared. The editor reported the line as visible at both
Chinese heights. Its top and bottom were at 89 and 204 px on the
screen. The keyboard started at 74 px, **above the entire line**.
The first check with the number row on failed at both heights, before
opening Help. The English guest passed this single extra check. A check
confined to the editor or to the keyboard would have missed the overlap.

The next attempt (`88e268814868`) reserved a line during a second
layout pass. With tests `fc8aca0cdff9`, all six cases passed on
Android 10. All six failed at each short Android 15 height. At
1080 × 1260, a four-row keyboard occupied 492 px but only 342 px were
visible. At 1080 × 1320, the five-row case still covered the last
26 px of the line. These tests also require every row to fit
and occupy at least 30 dp, including the space between keys.

Using the window height once (`3196b8026116`, same tests) fixed
the clipped keys. The English guest passed all six. Only the editor
check failed at each Chinese height. The editor started at 63 px
and the line ended at 195 px, with the keyboard already starting
at 168 px. Resizing the display by 60 px made no difference to
those 27 px of overlap.

App `d8157604eddc` passed all six cases at each of the three
shorter heights with the unchanged test APK `fc8aca0cdff9`.
A stacked assistant now allows for the status bar above the editor
even when the keyboard's own window reports no top inset. The
five-row test checks the line while Commands is open and again
after Help closes. It compares the key area before and after Help,
returns to the original spelling `hi` and inserts a space.
The view captures show only the keyboard. The line check uses
both windows on the temporary display and the known test editor.
This says nothing about a different app's scroll position, a physical
phone or how comfortable the shorter keys feel.

The 23-case selection ran three times on each standard height at
double text size. All passed. The six short-window cases passed twice
more per height on the same app and test APKs. These are repeat
observations, not new cases.

## Which handwriting choice will go into the draft?

On three Android 10 captures, the status named `wave` while the
adjacent strip looked empty. The test had waited for a child to be
attached. At that point the chip could still be transparent. A stronger
check waited for a laid-out, fully opaque word with the complete label
in the viewport. This passed on both guests with the same app
`d8157604eddc`. The initial pictures alone do not establish loss
of candidates.

The second word exposed two other issues. All inputs below are
synthetic horizontal lines. The small built-in recognizer provides
the same choices for the first and second strokes.

- With tests `f1b15e511670`, Android 15 selected `line`, then
  highlighted it even after another stroke had automatically selected
  `wave`. Adding the result to the assistant put `wave` in the message
  draft. The field outside the assistant still held `hi`. The Android 10
  test stopped **before** that sequence. Requesting the rectangle of
  the second word had left the viewport at zero.
- Tests `d2b494ee9ebd` moved the test viewport to make `line` fully
  visible before selecting it. On Android 10 the next stroke left
  32 px of the 98 px `wave` off the left edge. The animation had
  finished. On Android 15 the earlier highlight failure repeated.
- Tests `a683ac6b214d` added a press held across a change of choice.
  Both guests left handwriting on release, even though a different
  word was selected after the press began. The failure here was the
  unexpected departure from the drawer. This check did not read the
  inserted word on the failing build.

The latter six-case set had two failures on each guest. With app
`474a5b381f5b`, the **same** test package passed all six on each
guest. The old press no longer closed handwriting. A fresh press
put `line` into the assistant and left `hi` in the original field.
After a new stroke, `wave` was visible again and only that choice
had emphasis. These checks ran at double text size.

### A short tap at the edge

An accessibility click and a finger can reach the same label through
different paths. The first attempt to check a touch in the normal
editor had two problems in the test itself.

1. A reusable drawing helper had been put among the scenario entries.
   The scenario check rejected it before instrumentation. The helper
   now lives with the shared test interactions.
2. A centered, single-line label reported its visible rectangle in
   scrolled text coordinates. One 75 px word gave a horizontal range
   of 524289 to 524339. Giving the midpoint to the view as a touch
   coordinate missed the key. The failures on `474a5b381f5b` with
   tests `e027c73e0fdf` and `3d3354ec6fa0` and the trial change
   `3bf57aeda172` do not establish how a real tap behaves. The
   diagnostic was on the Android 10 guest.

The corrected case puts a word at the edge and dispatches a press and
release through the horizontal scroller at the center of the visible
part of that word. Restoring the earlier source produced an APK with
different bytes. The original identity check stopped before any tests
ran. We recorded the rebuilt app separately as `50278cbf1569`.
With the corrected test package `d90551e32f3d` on both displays,
a quick tap left the first word selected. The second word had no
pressed highlight at the time of the down event.

On app `3bf57aeda172`, the same test reached `line` in both
editors. The word itself was still cut off. This isolates the
difference between accepting a tap and making the chosen word readable.
The app can use Android's ordinary tap handling here, allowing for
its delayed pressed state inside a scrolling view. Completions supplied
by the editor keep their immediate release behavior.

With app `42121dc58731` and the same tests `d90551e32f3d`, the label
came fully into view. Starting another stroke temporarily disabled
insertion. Cancelling it kept `line` selected. **Use text** left
`line` in the ordinary editor with no active composition. Seven
handwriting cases passed on each guest at 200%. This is a touch event
sent to the real keyboard scroller on an emulator. It gives no estimate
of a person's tapping accuracy, handwriting quality or preferred key
height.

## Reading the chosen word and returning to the editor

These checks used the following x86_64 Debug pair. Both files kept the
same digests between runs. The earlier 356-case results above apply
to a different build.

| APK | SHA-256 |
| --- | --- |
| Application | `42121dc58731b7531f0fdccf6720d917979e7a0ea9c8c4985dc054ad339cf9a5` |
| Instrumentation | `d90551e32f3d2c66fd670d33f4402a8b29f8393ab0b50fb523072fa04919ee79` |

At double text size the 33 focused cases passed three times each on
Android 10 in English and Android 15 in Simplified Chinese. Each pass
produced 32 keyboard drawings. A keyboard drawing covers the IME
surface alone. It cannot establish whether the editor above it was
visible or which text the editor accepted.

### A window handoff that failed on the second pass

On a 1080 × 1260 Android 15 guest, all twelve short-window cases passed
once. On the second pass, case two timed out in
[window cleanup](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TestActivityWindows.kt)
after the typing level review. The last check reported `detached=true`.
The test did not observe a focused application window with an acceptable
ID within 15 seconds. It did not record whether the ID was missing or
unchanged on the last poll.

The next ten cases each reported two failures, one opening the editor
and one closing it. Each field had view focus but lacked window focus,
so the fixture never requested the keyboard. Later samples showed the
test app in front while the input dispatcher had no focused window.
One sample also marked the editor surface `NOT_VISIBLE`. These observations
explain why those ten cases could not exercise their intended actions.
They do not establish the cause of the first timeout. The 21 failure
events belong to eleven cases in a failed pass.

On a fresh guest of the same size the same pair completed both
twelve-case passes. A 320 × 520 Android 10 guest and a 1080 × 1320
Android 15 guest each completed the same two passes. All three checks
used double text size and recorded 15 keyboard drawings per pass.
The change to 1320 px was an additional comparison. The independent
run at 1260 px kept the original height, assertions and time limits.
The first failed run remains unexplained.

## One keyboard container in both layouts

On 30 December the first local two-ABI build completed successfully
and the three Android variants passed their unit tests. Comparing the
lint reports exposed a new `CutPasteId` warning in
[SuzakuKeyboardDock](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardDock.kt).
The side and stacked layouts looked up the same drawer separately
in one measure pass. The keyboard now keeps the view bound at inflation
as it moves into a side layout. It still reads the current visibility
on each measure pass. There was no evidence linking this warning to
the earlier lost focus.

| Variant | JVM tests passed | Initial warnings | After binding once | Declares Internet permission |
| --- | ---: | ---: | ---: | --- |
| Debug | 255 | 15 | 14 | Yes |
| Online | 255 | 13 | 12 | Yes |
| Preview | 255 | 13 | 12 | No |

The same 255 cases ran in each variant with no failures, errors or
skips. The only warning removed in each comparison was `CutPasteId`.
Debug and Online also match the warning sets from the earlier 253-case
build. The three APKs passed signature verification. Each contains an
arm64-v8a and an x86_64 native library. Online and Preview have the
same library bytes for each ABI.

The x86_64 emulator build used a separate output directory. All 96
entries in that Debug APK had the same uncompressed contents as their
counterparts in the two-ABI Debug APK. The only additional member was
the arm64-v8a library. The instrumentation APKs were byte-identical
between those two builds. The pair below differs from the earlier
handwriting build. Neither the arm64 binaries nor the two distribution
variants ran on a phone.

| Pair after binding once | SHA-256 |
| --- | --- |
| Application | `a2fb9dcb8bdfad7c6fd2075e504c465b7fc2a8a2b59416e728293916b79a1dce` |
| Instrumentation | `7ae9685e8138e10cea88f3c6eb9038f466d6801bb528a8cfee96068f0e3a7601` |
