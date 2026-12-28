# Android touch and recovery checks

27 December 2026 · Local changes on `e920866` · [Typing guide](../../../android/typing.md) · [Feature network](../../functional-network.md)

A wrong tap can send a message, remove text or leave the keyboard in the
way. These checks start with those costs. They use synthetic editors, speech
events and model responses on disposable emulators. The [K50 trial](android-live-input.md)
predates these changes. No phone, user input, provider account or paid call
was involved in this pass.

For a quick check, follow [two thumbs on a word and a letter](#selecting-a-word-with-the-other-thumb-already-down),
[hiding and reopening](#repeating-the-round-trip), or
[returning to another keyboard](#returning-to-another-keyboard).
The [build checks](#build-and-test-boundaries) distinguish the shipped
trial configurations from the instrumented test app.

## Full emulator runs

Both guests used the same debug APK and instrumentation APK. Each
receipt was checked for one start and one outcome per test, including
the names of all 129 tests in the 0.12.4 run. The first run with the
overlapping word and letter fixes added 109 cases relative to 0.12.4.
After the punctuation and deletion changes the list had 122 additions.
Of the 251 tests in that list, 219 exercised the IME.

| Local build | Android 10 | Android 15 |
| --- | --- | --- |
| Word and letter in the same frame | 238 passed | 237 passed, 1 skipped |
| Immediate corrections and rapid Backspace | 251 passed | 250 passed, 1 skipped |

The skipped test, `systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor`,
uses the real system theme tile. The launcher enables it only on API 29,
where it passed. The first API 35 launch of the 238-test build ended
with status 143 before the test runner returned its results. A fresh
emulator ran the complete catalog with the same APKs and the original
1,200 second limit.

| Tested APK | SHA-256 |
| --- | --- |
| Debug, 238 tests | `156594f050513cf273fcf937b0b2634655e54ad4a171c4c47b28f1d28125916f` |
| Instrumentation, 238 tests | `6d6043b7ef39313075ecf8d53759201242f7977c357328ef6291e0646efb96c8` |
| Debug, 251 tests | `3548de8f15ff79cdb267b725fa2a0e4289d6cd402d4012f8d00ed367d0589649` |
| Instrumentation, 251 tests | `d05f779ae6b2bb053eeb472ea922868ec0985c4ed8ffc6863ef4193350ccbd81` |

### Checking the runner

In copies of the 238-test Android 10 receipt, repeating one case in
place of another, removing a start or changing the index mid-test all
left the totals unchanged. The previous runner accepted all three.
The updated [runner](../../../scripts/android-emulator.py) rejects each
copy. Both readers agreed on all 248 unedited local receipts checked,
including earlier failures. That comparison covers the reader and
does not add any emulator passes to the table.

## Reproductions

| Contract | Earlier behavior | Acceptance check |
| --- | --- | --- |
| R18 · Uncertain cursor | A late closing notification could clear the first new letter. | Refuse the cursor request, delay it past the next letter or switch to an identical second field. Keep the app's literal spelling. Ignore a replayed anchor and a retired key. |
| R18–R20 · Return | A swipe or Back could lose the second page. An old release could end a new press. | Touch N and I in the IME window, go to page two and swipe from S to J. Tap the same editor window. Page two returns. Type `hao`, tap **你好** and check that it appears once. The second editor stays empty. |
| R20 · Two thumbs | A held deletion could cross a draft boundary or erase the neighbor of a selection. | Check either selection direction and a declined edit. Hold Backspace through a language change, press it again and release the old press. Page both ways and choose one word. |
| R20, R25 · Submit | A second tap could submit before the new Send face appeared. Moving the caret or editing with the other thumb could leave Send armed. | Check a fast second tap, an action held across each edit and a fresh Send. A plain line break still follows release order. |
| R22 · Service review | Large text clipped the details of a pending typing grant. | Read all of a long synthetic address and model ID. Scroll to the disclosure without moving Cancel or the action describing the chosen trigger. Replace a typing credential during a blocked request. Retain the spelling and the independent chat grant. No dispatch on opening or cancelling. |
| R22, R30 · Setup tabs | At 320 dp and 150% font scale, Service and Advanced occupied two lines in 69 dp controls. Balanced grew to 75 dp. On the Chinese Android 15 guest a 58 px line for 青龙 had 57 px of space. | After saving a fixture, require complete one-line captions and at least 48 dp targets for both navigation strips, setup modes and typing levels. Every theme name and emblem must fit before and after changing the active theme. |
| R22 · Two services | A typing profile can change while a question is in flight. | Hold a chat reply, replace the other service's typing profile and deliver the reply. Only the question reaches chat. The old spelling stays local. Only a new spelling with a fresh tap can reach the new profile. |
| R24 · Interruption | After Stop and a change of source, the keyboard could still say busy after the worker returned. | Preserve the spelling. Release the old worker and check that Retry is available without any replay or new answer. |
| R25–R26 · Edge choices | A partly visible label could be written by tapping it, or accepted by Enter. | Check visibility at press and release. A cut-off word opens review. Enter keeps the spelling. Verify a fully visible short choice separately. |
| R27 · Write | A boundary can fall next to a supplementary character. | Fill 4,096 scalar positions including an editable two-letter reading. Check the exact 256-scalar suffix, expand to the full draft and return. Reject a stale choice and a choice exceeding capacity. Convert, then undo. |
| R27 · Accent at the boundary | The 256th scalar from the end of one draft was the combining accent in `Café`. An emoji immediately followed it. | The accent stays with its letter outside the highlight. The full emoji begins the selected 255 scalars. Compare the actual highlight offsets with both fixture requests and the chosen continuation. The editor prefix stays out of all of them. |
| R28 · Speech | The language menu could leave listening or an automatic question armed. | Interrupt dictation and a spoken question. Keep a completed preview or a typed question. Reject delayed events after a field switch. |
| R29 · Image or text | On a 320 dp guest a second tap anywhere within the old image button at (123,555)–(311,596) landed inside the original grid at (71,510)–(313,640). Large text clipped the holiday alternative. An older font rendered a missing emoji. | The two actions use the tab region. Check both rectangles against the entire grid. Refuse a PNG, enter a text-only field and replay the old controls. Only a fresh text tap inserts anything. Require 18 distinct visible glyphs. |
| R30 · Settings | Two spoken proposals can meet an intervening change that restores the same values. | Simulate a three-part proposal and correct only the hand. Change and restore the hand through the same preference store used by the app. Neither old confirmation may apply. Confirm a fresh proposal once and retain `ni` on page two. |

## Rotation, confirmation and recovery

Two of seven rotation checks originally failed on both Android 10 and
Android 15. The spelling survived but the two model choices disappeared.
A pending request also lost its tap-to-retry state. Retaining the visible
choices through the immediate view rebuild passed seven checks on Android
10. Both failures remained on Android 15. A separate restart check then
showed why the first change was insufficient. Android can replace the
editor connection just after the view changes.

The replacement must pass the same ownership, suffix and caret checks as
the original spelling. Only then can a ready answer or a manual request
prompt move to the new view. A changed typing service invalidates the
answer. A worker that was still running cannot submit a late response or
initiate a second request. With both paths covered, eight focused checks
passed on Android 15 and seventeen on Android 10. The Android 10 restart
case keeps existing text literal when the connection changes.

The next regression run repeated three portrait and landscape round trips
with two choices for `nihao`. The fixture received one request. A separate
case exposed a submission error on Android 15. The test kept page two
visible as the editor closed the span, then activated ✓. Clearing the old
page repainted the button as Send within the same click. The editor
received a Send action. This was the sole failure in that 14-case run.
The keyboard now captures the intended action before retiring the page.
The same 14 tests then passed on Android 15, with 20 passing on Android 10.
The corrected test requires zero submissions after ✓ and another letter,
then exactly one submission after the distinct Send action.

The writing test also rotates after accepting a branch with a combining
accent at the recent-context boundary. The old Undo button must have no
effect. The new one restores the prior draft, the selected context can
change again and the request count stays at five.

## Capitalization and repeated taps

Two accessibility click actions on ✓ could bypass the touch-only frame
check and activate Send before it was drawn. Both activation paths now
require the new action to be painted. The tests check zero early sends
and one fresh submission. A separate fixture covers a duplicate caret
notification between a manual Shift and the first of two overlapping keys.

Both Android guests returned `8192` at the start of an empty sentence
field. Android's [initial capitalization mode](https://developer.android.com/reference/android/view/inputmethod/EditorInfo#initialCapsMode)
can indicate the start of a word even in a sentence field. The original
keyboard and the first diagnostic assertion both expected the sentence bit.
The regression compares the initial mode to the platform's
[`getCapsMode`](https://developer.android.com/reference/android/text/TextUtils#getCapsMode(java.lang.CharSequence,%20int,%20int))
for that exact input, then requires an uppercase H followed by lowercase i.
The keyboard uses the initial answer without an extra synchronous query.
Later reads run off the input thread and a manual Shift takes priority.
Only an active query and the newest pending one are retained.

Four of eleven cases failed on each guest before these changes. The same
cases and the expanded return checks passed together, 23 on each. This
includes the [double Shift gesture](https://support.google.com/gboard/answer/2842292?co=GENIE.Platform%3DAndroid&hl=en)
and the new-action draw check. The first two-letter timings varied between
guests. The measurements describe this scheduling check only.

### Two thumbs and Shift

On Android 10 and 15, the first of five checks produced `HihI` for two
attempts at `Hi`. The left thumb pressed Shift before H in both attempts.
In the second attempt H lifted first, so Shift changed the following I
instead. The remaining four checks passed. The key row now remembers
which letters joined the held Shift. Each letter takes its case from
that contact even if Shift lifts first. A standalone tap still acts
on the next letter. Lifting off a cancelled modifier cannot arm a tap.

The regression swaps the release order and expects `HiHi`. Another
test holds Shift across A and B, releases it and types C, then locks
capitals and temporarily lowers D. Dragging the modifier off its key
while F is still down must leave F capitalized. A tap then unlocks
capitals for G. The expected result is `ABcdEFg`. All 13 checks in the
expanded set passed on each guest, including the original five.

### Timing the first two letters

Two diagnostic runs each alternated newly focused plain and sentence
editors 12 times, pressing H and I in one UI turn and checking both the
text and composing span. Times for the pair below exclude focus transfer,
the next frame and host delivery. The first observed pair also includes
finding the keys, so compare only the two warm columns.

| Guest | First observed sentence pair | Warm plain median, elapsed / CPU | Warm sentence median, elapsed / CPU |
| --- | ---: | ---: | ---: |
| Android 10, English | 17 ms | 8.76 / 5.98 ms | 8.52 / 6.21 ms |
| Android 15, Chinese | 37 ms | 18.78 / 7.73 ms | 28.37 / 10.28 ms |

Both runs reported zero initial cursor queries. Neither run passed its
entire group. The gesture failures below remain separate from these
timings. The difference on Android 15 needs a handset trace before drawing
conclusions about speed.

## Workspace boundaries

Both guests checked every possible cut in a joined emoji with skin tone,
a national flag, a skin-tone modifier pair, a keycap, a variation sequence
and a family emoji. A cut inside a cluster omits the entire cluster.
In a longer Chinese draft the 256-scalar boundary fell on the joiner in
👩🏽‍💻. The preview and the task fixture agreed on the 247 following
scalars plus the seven letters of the reading. Switching to the whole
draft included the complete emoji. After rotating, undoing and parking
that draft, a second editor opened with an empty workspace and recent
context selected. The first editor kept its original text. The five
fixture requests excluded both surrounding editors.

Another run used a paragraph with Chinese and Arabic, a Brazilian flag
and a line break typed with the keyboard. A naive cut retained the last
indicator of the flag. The recent range excluded both indicators. The
whole range contained the pair. The editor still owned only its original
sample text after a rotation, undo and change of field.

### Backspace in a draft

The former deletion helper disagreed with six of 15 examples, including
decomposed Hangul and an ordinary letter after a joiner. A regular
expression for extended clusters passed all 15 on a desktop JDK and on
Android 15. On Android 10 it split six sequences, including a family
emoji and a flag. The system [character iterator](https://developer.android.com/reference/java/text/BreakIterator)
found the required boundaries on that guest. Older desktop JDKs without
the same grouping use a forward scan with the
[extended cluster matcher](https://developer.android.com/reference/java/util/regex/Pattern).

In the first shared implementation, Kotlin selected the iterator's empty
text instead of the draft. The third case in the Android 10 contact run
crashed at `isBoundary`. The compiled call accepted a character iterator.
The corrected call explicitly passes the string. These checks cover
Suzaku's own composition, assistant and workspace. They make no claim
about deleting committed text in arbitrary apps.

The next run passed all 27 checks on each guest, including the 15
deletion examples, mixed-direction context after a newline, both
language controls, clipboard changes and a return from a pending dialog.
The three 12-iteration boundary measurements on long samples took
0.90–3.96 ms per batch on Android 10 and 4.12–12.20 ms on Android 15.
These are only string operations on the emulators.

## The last chance to cancel

On the 320 dp guest, Stop occupied the same rectangle as Use at
(212,362)–(310,406). An incoming reply could put Use under a thumb
aiming at Stop. The original overlap check measured their positions.
Exiting Use or a sticker
action on the last touch event could also insert content. Three tests
failed at each of the two font scales.

Stop now replaces Continue. The slot for Use stays unavailable while
waiting. The test selects the second of two similar endings, holds Stop
until a single reply replaces the pair, then returns to the earlier
selection. Two fixture requests, no commits. The contact tests deliver
both a final release outside and an excursion packed into a single move.
They cover a continuation, a picture, its text alternative, workspace
insertion and clearing, the typing grant and an assistant proposal.

At 150% font scale two other checks failed. A 36 px sector held only one
Chinese character per line. Ten lines took longer than the original
reading check allowed. In landscape the theme summary took 93 px in an
82 px viewport. Fitting a pair of characters to the arc and fitting only
the short local decision above the controls restored both checks. The
scroll pace, check deadline and provider text size are unchanged. The
expanded set of 22 checks passed on each guest. It also changed chat
credentials during a typing request and typing credentials during a chat
request. Neither change authorized a replay.

## Press, interrupt and release

Releasing just outside a local or model choice committed two Chinese
characters and ended the five-letter spelling `nihao` on both guests.
Leaving the mode control could open an approval. With synthetic speech,
lifting off the microphone started listening. A final transcript arriving
under a held Stop could turn that release into another recording. The
checks also delivered a click after the label changed but before repaint.

The contact must now stay on the action through release, including movement
reported in a single batch. A change of action cancels pending clicks and
waits for its first frame. Changing editors also retires presses on the
shared toolbar. A held microphone and a held mode control both demonstrated
why cancelling only the rows was insufficient.

The Android 10 rerun passed 43 checks at 150% text. A rotation on Android
15 left the test waiting for a folded toolbar that had already unfolded.
The wait now looks for either the visible tool or its overflow control,
with the same deadline. All 47 checks passed on Android 15 at 130%.
An earlier build process exited 143 after printing its success line.
The emulator checks ran from a new build that exited normally.

## Clipboard replacement and the original spelling

A test reader supplied only generated samples, including an empty result.
No test used the guest or host clipboard. Six initial checks failed on
Android 10. Its large text pushed the controls below the first frame.
Sliding off the toolbar could still open the clipboard or a panel. A
clip marked sensitive was visible on this older Android version. Four
checks failed on Android 15. In the replacement case, a five-letter
composition became 88 committed characters without a chance to review
the new copy. The simple control with unchanged `!` kept the spelling.

The drawer now reads plain text on opening, refresh and an explicit paste.
It checks the whole item, sensitivity and timestamp. Both ends of a long
preview remain recognizable. Substituting a different item refreshes the
drawer and leaves the spelling editable. The editor receives a deliberate
insertion in one write. Empty, intent-only and URI-only samples disable
Paste. See Android's [clipboard guidance](https://developer.android.com/develop/ui/views/touch-and-input/copy-paste).

The first repair passed ten checks on Android 10. An Android 15 process
exited 143 during instrumentation without producing results. A fresh run
of the identical APK pair passed ten checks. Inspecting the short preview
at 150% text then revealed a cropped line under the longer warning.
The short layout uses one centered line and keeps both actions visible.

## An editor in a different app

A temporary offline app ran in a separate process and UID on both guests.
It had no requested permissions. Its three editors accepted PNG, refused
PNG and accepted only text, respectively. A first build lacked an offline
resource repository. Declaring the Gradle repositories in that temporary
project resolved the cached Android resource tool.

* Tap the first sticker twice at the same screen coordinates. No content
  arrives. Choose the image explicitly. The accepting app receives one
  512 × 512 PNG. Read access starts after requesting the grant, excludes
  the neighbouring sticker and ends on release. The app has no write access.
* Repeat in the refusing field. One image attempt, no subsequent text.
  In the plain editor, explicitly choose the text alternative once.
* In each of two editors type `ni`, turn to page two, swipe away from a
  letter and tap the same editor. The same page returns. Add `hao` and
  accept 你好. The final checks require exactly 你好 in each field and
  no active composing span. The two runs use opposite swipe directions.

The Android 10 and 15 trials used 150% and 130% text respectively.
Both guests also passed a second run with a deferred read. The receiving
app held the grant, focused its plain field and activated the old
image button through its retired accessibility node. The plain field
received neither an image nor text. The first field still read its one
PNG and released its grant. Access checks apply to the receiving app's
UID. Delivery counts apply to the individual fields.
These are separate exploratory results. The temporary recipient is
outside the repository test suite. See Android's
[image keyboard contract](https://developer.android.com/develop/ui/views/touch-and-input/image-keyboard)
and [temporary grants](https://developer.android.com/reference/android/view/inputmethod/InputContentInfo).

### Two thumbs in another app

An independent editor started with `ok ` already committed. Overlap
H/E, L/P, D/E, S/K and X/Backspace. Alternate which finger lifts first
and move up to 29% of a key width. Expect ten changes in release order,
`ok helpdesk` with span 3–11 and a collapsed caret at 11. Then hold
Backspace 300 ms past the end of the spelling. Exactly `ok ` must remain
at caret 3. Repeat in both one-handed layouts and return to full width.

Android 10 passed the first synchronous run. Android 15 timed out
during the first burst, before per-event records were available. Three
fresh Android 15 launches with event records passed all three layouts.
One additional launch stopped at the occupied emulator port. These
results cannot explain the original timeout.

The asynchronous check requested an 18 ms gap between touch events.
Two Android 15 checks stopped before the first press. The second saw
the rows at y = 2634–3146 on a 2400 px screen, then at 1806–2318.
The fixture now checks animation state, the uncovered screen area and
the row bounds before and after locating the keys, within the same
deadline. Each of the six resulting sequences had the ten expected
changes. Times include event injection and emulator scheduling.

| Guest | First pair through final edit, full | Left | Right |
| --- | ---: | ---: | ---: |
| Android 10, 150% text | 598 ms | 623 ms | 567 ms |
| Android 15, 130% text | 951 ms | 780 ms | 801 ms |

### Suggestions supplied by an editor

Two Android 10 checks delivered a host record after its target changed.
One held the record while the other thumb typed. The other moved the
caret before release. Both used `InputMethodManager.displayCompletions`
and observed the ID at the receiving editor's `commitCompletion`.

The first fix invalidated the batch, but reused its pressed view as a
non-clickable hint. The release checks failed on that view. The keyboard
now retires it together with the record. Pressed offers must disappear
before the host acknowledges a typed letter. A second and third record
can have exactly the same visible caption. The test switches to numbers,
selects the third ID once and verifies that no prior click reaches the
next field. An interrupted run returned seven raw passes before the
outer process exited with status 143. It is excluded from the totals.
Both record checks passed as part of a fresh five-case set on each API.

Discarding every list on a selection update also discarded a valid
suggestion. In the Android 10 reproduction the app received `b` and
published **Book** from `afterTextChanged` before the new caret arrived.
The item was gone when the test tried to tap it. An edit now retires
the old batch before dispatch. A caret update in the same field only
replaces the touch targets. The positive check requires a fresh tap on
**Book** to deliver ID 8 once and leave exactly `book` in the editor.
All eight editor and keyboard handoff checks passed on each emulator,
including that order of events, both stale contacts and a letter held
over a connection restart.

### Selecting a word with the other thumb already down

Hold **你好** and **H**, then release the word before the letter in
the same UI turn. Both API levels initially dropped the simulated AI
choice. The local test missed the first word because the test driver
ignored the label's own scroll offset. After fixing only the test
coordinates, three of twelve cases failed on each API. Both local and
simulated AI input produced `nihaoh`. The app-provided **Book** received
zero completion calls.

Android posted the click while letter keys acted immediately. The dock
now finishes dispatching the release to both fingers, then delivers one
word click before the next event. A long press still opens review. A
slide off the label cancels. Releasing **H** first still edits the spelling.
In a separate app, four combinations of press and release order across
three widths passed on each emulator. The receiving field saw either
`ok 你好` followed by `ok 你好h` with a composing range of 5–6, or just
`ok nihaoh` with a range of 3–9. Both other fields stayed empty.

A fresh Android 10 guest passed all twelve checks. Android 15 passed
eleven. After an AI choice, `你好h` was visible with the caret at three
but no composing span. Five of six follow-up cases on Android 15 lost
the new underline, including a conversion-only field, deletion of the
last letter and confirmation of raw spelling. A space followed immediately
by a letter reproduced the problem separately. Android 10 passed all
seven checks with the same application.

When a spelling ends, the keyboard now records the expected old and new
caret offsets in UTF-16 units. It can also account for one literal space
or punctuation mark. It accepts only the exact closing acknowledgement
with no composing range, once. A replacement with an unknown start, a
selection, a different range or a rejected write cannot claim that event.
The check stores no text and requests no surrounding content.

The focused set passed all 27 cases on each API. For simulated AI, the
editor kept `你好h` with just the last character underlined. Continuing
with `ao`, choosing **好**, then typing and choosing **你好** again
produced `你好好你好`. The only fixture requests were `nihao`, `hao`
and `nihao`. In the conversion-only field, the second choice was local.
The host-provided test delivered ID 8 once and left `bookh`.

In manual AI mode the old word can turn into a request button under
the finger. Release **H** first, then let go of the old word. The fixture
must see only the original `nihao` request. A separate tap must submit
`nihaoh` once and leave the spelling editable. This and eight other
checks passed at 200% text on Android 10 and 130% on Android 15.
An earlier Android 15 launcher exited with status 143 without a result.
Only the complete run in a new guest counts.

### Punctuation and immediate corrections

In a separate app, start with `ok `. Release a period, Space and H,
or finish `hi` with a comma and follow it with Space and H. In both
cases the first thumb lands on H while Space is still held. Four more
cases start with Backspace and H overlapping. Delete a single letter,
one 🌍, or a two-letter selection in either direction. In every case
check the exact text, selection and underline on H. Then type I and
check that both letters belong to the same new word. Two other fields
must stay empty.

The independent editor ran each case at its normal speed and once
with a 180 ms pause in its first text change. Repeating in full,
left-hand and right-hand layouts gives 36 cases per guest. Android 10
used 320 × 640 dp and 150% text. Android 15 used 1080 × 2400 px at
420 dpi, Chinese labels and 130% text. The pause runs in the fixture.
The keyboard does not wait for it.

| Keyboard | Android 10, H underlined | Android 10, HI together | Android 15, H underlined | Android 15, HI together |
| --- | ---: | ---: | ---: | ---: |
| One separator, no host deletion tracking | 8/36 | 8/36 | 7/36 | 6/36 |
| Consecutive separators and host corrections | 35/36 | 35/36 | 36/36 | 36/36 |
| Check the first offset after a restart | 36/36 | 36/36 | 36/36 | 36/36 |

Every editor contained the expected letters. A text-only comparison
would have missed the broken composition. The second run's Android 10
failure followed a period and a space in the delayed right-hand run.
The receiving APK is a local, test-only fixture. Its SHA-256 is
`949be30adbac7bfa9a34b6b6f46705f653949b1ea088b15c3007ba46b7bd7891`.

Six in-repository cases put the key releases in a single UI turn.
The deletion cases also put an exclamation mark immediately after
the original edit. The caret must stay before that mark. All six
initially failed on Android 15 with no marked range. All six passed
after tracking the original selection and the offsets of consecutive
edits. A different test in that 18-case run failed to insert a space
and a line break after a connection restart.

An offset trace on a test-only build reproduced the remaining period
failure with the left hand. A dedicated run then repeated the delayed
period, space and H sequence 18 times per layout. Three of the 54
readings split. Each time the app had reported a caret at 3. A restart
of that same field supplied an initial caret of 7. The actual edits
arrived as 3 → 4 → 5. The keyboard had expected 7 → 8 → 9.

On a matching app, binding, field and flags, the first callback can
identify which reported offset preceded the keyboard's separators or
single Backspace. An unrelated position or a marked range retires that
hint. It cannot move the cursor, transfer a selection, restore a draft
or authorize a candidate. After removal of the diagnostic probes,
the unchanged Android 10 editor kept both letters underlined in all
54 delayed sequences. The first attempt to launch the mixed Android 10
run found the previous emulator port still occupied and stopped before
any touches. The third table row uses complete runs on fresh guests.

The line-break investigation had a separate setup problem. One launch
lost focus in the first blank editor before the first key. In a fresh
18-case run all 25 line breaks arrived. In a 60-round attempt the
seventh pair failed. The app was active and the keyboard had a live
connection, but its editor information lacked the current test marker.
Changing the input type can trigger an extra restart. The test now
waits for the marker it assigned to the explicit restart. The 15-second
deadline, expected text and requirement for a new editor connection
remain in place. No key is replayed across connections. Each system
then passed all 18 focused checks, including 60 successive space and
line break pairs with the complete buffer checked after each pair.

### Two fast Backspaces

Use `ok ` followed by `xy`, `x🌍`, `🌍y` or `🌍🌍` in a second app.
Tap Backspace twice and overlap the second tap with H. Then type I.
The editor must contain `ok hi` with a single composing span at
3–5. Check both neighboring fields. Repeat in all three layouts.

The first 12 ordinary edits passed on each system. With a 180 ms
pause in the editor, all 12 new words split on each system. All
three rapid-tap tests in the same process passed on Android 10 even
with the affected keyboard. Holding the app's notification and
delivering each deletion separately after H reproduced the failure.
The second acknowledgement detached H. Tracking each outstanding
Backspace at the same caret fixed this case. The test APK stayed
identical, and all 22 focused checks passed on both guests.

The first independent rerun passed 24/24 on Android 10. Android 15
timed out on the delayed pair of globes in the left-handed layout.
That receipt did not include the final lengths. A separate experiment
delivered the first edit between the second press and release. Both
systems timed out on the first such case, starting with `ok xy`.
The UTF-16 lengths went from 5 to 4 to 5. H arrived, but one letter
remained before it. The first edit arrived 43 ms into the second
gesture on Android 10 and 61 ms in on Android 15. The gestures took
174 and 212 ms, both below the 380 ms repeat threshold.

The first deletion used to cancel a press that had not yet repeated.
The keyboard now checks for its outstanding unmarked deletion at the
same reported caret before cancelling the new tap. A subsequent move
without another edit cancels the press. Once repeating starts, only
the current hold can account for a deletion. The keyboard never queries
the preceding characters to resolve the two possible scalar widths.

The receiving fixture held the first change until the second Backspace
was down. Both guests then completed all 24 edits, including the 12
deliberately interleaved cases. The latter took 172–191 ms on Android 10
and 196–378 ms on Android 15, measured from before injection to the
test driver's return. These intervals check gesture ordering and include
the artificial delay. They do not measure keyboard latency.

The original, separate editor with a 180 ms stall then passed 24/24 on
both systems, including the earlier timeout. That timeout has no length
trace to prove its cause. The checks that control the order of the
replies reproduce the missed tap separately.

Two of the next 24 Android 10 instrumentation checks failed. In this
app, the first tap had already moved the reported caret from 7 to 5
before the next press. The fixture then sent 7 → 5 a second time. A
test-only trace confirmed zero outstanding deletions. After removing the
trace, the fixture held automatic reports in a batch and delivered the
first one during the press. It also tested a further move to 3 and a
duplicate 7 → 5. Both must cancel the held tap. The earlier keyboard
failed all three controls by cancelling on the first valid report.
Using the same instrumentation APK, the corrected keyboard passed all
25 focused checks on each guest. These included all three controls and
60 consecutive Space and Enter pairs. No automatic repeat was added
to compensate for a cancelled tap.

| Independent editor | Android 10 | Android 15 |
| --- | --- | --- |
| Ordinary and delayed double deletion | 24/24 | 24/24 |
| First deletion delivered during the second press, with ordinary controls | 24/24 | 24/24 |

The two receiving test APKs had SHA-256 digests
`533ea3343d451a896c8fa2bf57d017950bb45aef167a9cd57cab7d5e2b82cc02`
and `cdce18a60d4f05660077ecfa6425e53295c7eb720155f5b56451b27e087c84fa`
respectively. Neither is installed outside the disposable guests.

### Returning to another keyboard

A second offline test used three packages on a fresh guest. A temporary
keyboard with one button could select Suzaku only while the two-field
test app owned the editor. Both fixtures had empty permission lists.
All touches targeted the fixtures, the Suzaku keyboard or the known
fixture entry in the system picker. Neither shortcut permission was
granted.

On Android 10 the globe went back to the fixture directly on all three
attempts. The first trip kept the caret between two spaces. The next
trip left literal `ni` at the original caret after viewing the second
page. With the second editor selected, the third left literal `hao`
and no live span. Four entries into Suzaku and three returns produced
no Send action, no bubble and no previous page in the second field.

On Android 15 the first fixture lacked visibility of the test keyboard.
Giving the fixture an IME query and separating the editor and keyboard
packages allowed it to select Suzaku. The direct-return check still
failed. Short taps opened the system picker. Declaring a subtype,
removing the preliminary selection of Suzaku and leaving the app in
English all reproduced this. Only the disposable test runner checked
history. The current keyboard was first in the list, followed by the
fixture. The [Android 15 implementation](https://github.com/aosp-mirror/platform_frameworks_base/blob/android-15.0.0_r1/services/core/java/com/android/server/inputmethod/InputMethodManagerService.java#L3836-L3911)
can decline a return to the same keyboard and subtype. Suzaku keeps
the system picker available and never chooses a keyboard by list order.

The first picker harness looked for a system or keyboard window. This
image reported a focused application window owned by Android. With
that corrected, the first pick returned to the fixture. On the second
trip, cancelling the picker kept the text and caret at offset 5 with
zero sends. The composing span at offsets 3–5 and page two disappeared.
They were still missing at the end of the 15-second check.

An isolated diagnostic build recorded a declined return, a span close
with a stationary caret, then finish and start of the same field with
`restarting=false` in the next 8 ms. The input window stayed visible.
The ordinary build now handles that immediate transition after opening
the picker. It keeps the existing span-close snapshot only until the
next main-loop turn and checks the original binding, field, flags,
language, caret and exact suffix. It can mark the existing letters. It
never inserts them. Hiding, unbinding or changing the target retires
the offer.

The same three-package test on Android 15 passed with the ordinary
debug build. It required three explicit choices of the fixture and one
cancellation. After cancellation the span was again 3–5, the caret
was at 5 and page two was visible. Both fields completed with zero
sends. Two in-repository checks also cancel Android's picker after a
long press. On Android 15 the original field retains page two or the
two synthetic model choices. The fixture sees one request. On both
Android versions a second field with identical text inherits neither
the original spelling session nor the answer. Android 10 cannot verify
an initial suffix across the same connection replacement.

## Screen coordinates and moving keys

During the first blank instrumentation bind on Android 10 the system
once tried to show a keyboard with no window token. The stack ended in
`SoftInputWindow.show` before the first edit. The next run reached the
text tests. The Android 10 path now checks the window attributes in
[onShowInputRequested](https://developer.android.com/reference/android/inputmethodservice/InputMethodService#onShowInputRequested(int,%20boolean)).
It declines an unbound request without scheduling another show. The
regression compares a pending dialog with the attached IME and reopens
the keyboard from its editor. It cannot force the original system race.

A separate Q run later failed all twelve cases **before the first key**.
Starting instrumentation stopped the IME process. The system forced two
reconnections 78 ms apart and reported input shown. The service reported
no window token and no started input view. The editor had focus but no
keyboard appeared. After a rejected initial show the fixture now waits
for the window or its existing single restart at 3.5 seconds. It still
requires an accepted show, a matching active field and a fresh candidate
strip in 15 seconds. The seven-case follow-up took the restart path.
This change applies only to the first blank test editor.

In a subsequent 27-case run the first show after `restartInput` was
rejected. All 26 later cases passed. Returning from that method did
not establish window readiness. The first editor now waits for its
already requested window before asking again. Two new Q guests took
the restart path and completed all 27 and all eight checks respectively.
The failed run is excluded from the passing totals.

The initial window test sometimes ended with four letters or five with an
incorrect spelling. A temporary probe inside the two test windows recorded contact
states, positions and lengths. On Android 15, the fifth trial aimed at the
center of the 128 px H key. Its screen position mapped to y = −133 px
inside the moving key at press and −76 px at release. The app was already
reporting the final 865 px inset. The next press arrived at y = 8 px and the
one after that at y = 64 px. This demonstrates a mismatch between screen
and window coordinates in the automated gesture.

The screen test now follows [Android's IME animation callbacks](https://developer.android.com/develop/ui/views/layout/sw-keyboard)
before targeting fixed positions. A separate test routes all three letters
directly through the moving dock in one UI turn as soon as the composition
returns. Neither test inserts a sleep between letters. Production input has
no animation wait.

### Repeating the round trip

A different Android 15 failure appeared before the first page. The
six other checks in that run passed. A probe saw a press and release at
the center of N (52, 64 within a 105 × 128 px key) on round 23. The
press cleared before release. In a second run the editor information
and input connection both changed between those events on round four.
The next letter arrived normally. The fixture had called both
`setText("")` and `restartInput` to prepare each round. With two actual
Backspace taps and no explicit restart, 30 rounds completed.

Each round now clears the two committed characters through Backspace.
The default repeated run still requests a new connection before typing
again. A continuous run stays in the same connection. A separate check
presses N, restarts the editor and releases N. Only fresh presses may
start `ni`. The test never forwards a release across connections.

With the timing probes removed, Android 15 completed 30 rounds with a
restart between rounds and 30 continuous rounds. Android 10 completed
12 rounds with restarts. The same five checks passed in each run.
One launch between guests stopped at the occupied-port check before
starting any tests. It is excluded. The repetitions exercise the
same synthetic route. They do not measure a person's error rate.

### System navigation and the bottom row

The Android 15 guest at 1080 × 2400 px left 19 px between the key row
and the gesture navigation area. The reported navigation inset was 63 px
at the bottom in portrait and both landscape orientations. With three
buttons the 126 px inset moved from the bottom to the right and then the
left. The row remained inside the usable rectangle, including both end
keys. Android 10 checks the visible viewport at 320 × 640 dp and in both
landscape directions. These measurements do not describe a physical phone.

## Settings checks

With a tap-only service visible, hold its confirmation button, register
a different fixture service with automatic typing and remove the first
one. Release, open the new review and replay the original click. The
second service must still need its own confirmation. Neither task may
be enabled, the local spelling must stay editable and no request may
leave the keyboard. This passed at 150% on the 320 dp guest and at
200% on the 1080 × 2400 guest. One other check in the latter set failed
because the page count did not fit its button.

The setup, preference and service tests ran on new emulator instances.
The Android 10 guests at 280 × 520 dp with 130% text and 320 × 640 dp
with 150% text each passed all 20 checks. The Android 15 guest at
1080 × 2400 px and 420 dpi with 130% text and Chinese labels passed all
20 as well. Only the Typing and Theme pages were captured on this path.

The first post-change 320 dp run aborted after test 15. The crash buffer
reported `OutOfMemoryError` in a system process, with a 16 MiB growth
limit. The full 20-test rerun used the same APKs on a new guest. The
interrupted run is excluded from the count. An earlier interruption in
a candidate test had no comparable crash trace.

The expanded set holds a spoken correction while the settings activity
is recreated. An independent settings handle then changes the typing hand.
The pending reply and the detached Apply button must leave that single
revision intact. Both the 320 dp large-text run and the Chinese Android
15 run passed 21 tests each. One earlier attempt stopped before starting
the test guest while its console port was still occupied.

### Narrow windows and 200% text

At 280 dp the hand control lives in **More**. A first test compared the
expanded toolbar with the closed one. The corrected check measures the
panel before and after sliding off that control while **More** stays open.
Closing **More** must also restore the original bounds. All 14 cases passed
at 280 × 520 dp with 130% text.

On the 1080 × 2400 guest at 200%, the first run failed three of 31 cases.
The first AI conversion had a 110 px line inside a 106 px area. This could
turn a tap on a short answer into a preview. The pill now uses the full
line height for text and keeps the inset for paint. The next set failed
one of 26 cases. A one-handed page count needed 77 px and had 73 px.
The arrow and count now move together inside the same 48 dp target.

On Android 10 at 320 × 640 dp and 200%, the runner printed eight failures
in 44 cases before the outer command was interrupted. Four were short
service reviews. The others involved the sticker controls, first AI result,
changed clipboard and **Write** label. The review now measures the service
and trigger together with the title. A short review can adapt to the
available height. A long address still scrolls above fixed actions.

A new whole-line check failed once in a 19-case follow-up. The first local
choice looked legible but its line box was too tall for direct selection.
Both sources now reserve space for fallback fonts in the candidate row.
The check covers both pages of `ni`. An initial 44-case rerun stopped at
case seven with an Android 10 system process allocation failure in
`ActivityManager:kill` (16 MiB heap limit). That run does not count as a pass.
A new Android 10 guest completed all 44 cases with the same APKs.

### Keeping the test editor alive behind settings

On the next Android 15 run the first 20 cases passed. Case 21 opened
**Typing** and timed out on return. The remaining 23 cases never acquired
a focused editor window. The window manager reported the test activity
in front while the input dispatcher had no focused window and marked
the activity surface `NOT_VISIBLE` with alpha zero.

The [debug editor](../../../android/app/src/debug/AndroidManifest.xml)
used [`noHistory`](https://developer.android.com/guide/topics/manifest/activity-element#nohist).
Waiting for settings to cover the editor completely reproduced the first
failure in isolation. The original editor reached `DESTROYED`. Returning
quickly had sometimes let the test pass before Android stopped the editor.
There is no evidence that this flag alone explains all 23 subsequent
window failures.

The debug host now stays on the back stack. It is private, excluded
from Recents and closed at teardown. The test requires the original
activity to reach `STOPPED` and the settings page to have focus. The
same original field must retain its spelling and caret when a second
field starts using the changed number row, hand and haptic preferences.
All seven focused cases passed on each API at 200%. The launcher and
the shipping IME manifest are unchanged.

Two fresh runs at 200% completed all 45 cases on each API. Each run
captured 35 keyboard frames. **Local** now has a separate check that
opens the control panel with a live `hello` spelling, lets the test
editor stop, then uses Android Back. It requires the original spelling,
the original caret and an empty second field on return.

### Full catalog at 200% text

The earlier large-text samples did not exercise all of the paths through
the assistant, dictation, local initials and long drafts. Adding
[`--font-scale 2.0`](../../../android/development.md#validate-with-an-isolated-emulator)
to each full command kept the same APKs and 1,200 second limit. The
251-test build that passed at normal size failed 16 tests on Android 10
and two of the same tests on Android 15. The second guest also skipped
the system theme test.

| Path | What the first pass found |
| --- | --- |
| Write | Four checks stopped at **Whole draft**. The label used 52 px in a 48 px control. A separate landscape check found one line of text taking 49 px inside a 48 px viewport with a 1 px scroll offset. |
| Dictation | Three notices needed 76 or 79 px and had 41 px. **Append to draft** also wrapped beyond its 48 px target. |
| Assistant | Two command hints did not fit above the shortcut strip. A review of five changes pushed the bottom row out of view. |
| AI choices | Three short conversions could not appear together. Two checks required the last option to be visible and the original order to be preserved. |
| Local initials | The second four-character reading ended at 249 px in a 216 px viewport. On Android 15 both readings fit horizontally but the first one failed the height check. |
| English phrase | The fixture removed the first word of `hello, how are you?` when the rank was spoken only. The test now matches the exact numbered caption or the full text with its exact ranked accessibility name. It still requires the same scroll offset and insertion. The corrected test passed against the earlier app on Android 15. |

The first Android 10 rerun passed 15 of those 16 tests. Increasing the
landscape preview height by a pixel made the keyboard 229 px tall,
exceeding the 228 px portrait height at minimum key size. The draft now
borrows that space from its internal padding. The key rows keep their
original dimensions.

The revised 16-case selection passed on both profiles at 200%. On a
separate API 35 guest the same checks for the phrase and the local strip
ran with the earlier app. The phrase check passed. The first local label
needed 110 px plus 20 px of padding in 126 px and failed.

The next complete large-text run passed 251 on API 29. API 35 recorded
249 passes, one failure and the theme skip. In
`collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft` the folded
control had moved over 100 px before the test timed out looking for its
accessible bounds. A separate four-case run on the same APKs passed.
The [keyboard module record](android-iteration.md) distinguishes this
failure from the later first-editor layout issue and records the follow-up.

## Build and test boundaries

The first combined build failed the `WrongConstant` check in the sticker
panel. The text wrapping option now uses the expected
`LineBreaker.BREAK_STRATEGY_BALANCED` constant. The subsequent 225-test
run passed 225 on API 29 and 224 on API 35 with the theme test skipped.
It predates the overlapping word and letter cases above.

A later build stopped with status 143 while preparing lint. It did not
produce a final result. A complete run with one Gradle worker and a
1,350 MiB heap limit passed with the same source inventory. Each variant
then reran the same 183 unit tests with zero failures or skips. After the
punctuation and Backspace fixes the three variants each passed all **190**
JVM tests in 28 classes on a forced rerun. All 159 names from 0.12.4
were present. All four Android Rust checks passed with warnings denied,
covering the library under the development and test profiles for ARM64
and x86-64.

| Check | Debug | Online | Offline preview |
| --- | --- | --- | --- |
| Lint errors | 0 | 0 | 0 |
| Existing lint warnings | 14 | 12 | 12 |
| Declares internet access | Yes | Yes | No |
| Contains the private test editor | Yes | No | No |

The comparison used a separate build of `e920866`. All 1,580 source
paths, contents and modes matched Git before and after that build.
Lint messages, file paths, issue IDs and severity matched the reference.
All four APKs passed archive, alignment and signing checks. App IDs,
declared permissions and signing certificates matched the reference.
Both architectures in each app had the same library bytes as their
rebuilt counterparts, all 44 expected JNI entry points and 16 KiB
alignment in both the ZIP and ELF load segments. The test editor stays
out of Recents.

The old local comparison copies of the three apps identified themselves
as 0.12.3, build 72. They were excluded from the 0.12.4 comparison.
Only the rebuilt debug APK reproduced the recorded 0.12.4 whole-file
hash. The rebuilt online, preview and instrumentation APKs had different
hashes. The reason is unconfirmed. These checks establish a source
baseline. No release was signed or published.

## Interpreting the evidence

The horizontal stroke starts on a letter. Page gestures stay on the
candidate strip and the space bar remains available. This is a Suzaku
gesture. [Gboard](https://support.google.com/gboard/answer/2842292?co=GENIE.Platform%3DAndroid&hl=en)
uses the space bar for cursor movement and
[SwiftKey](https://support.microsoft.com/en-gb/swiftkey-keyboard/how-do-i-hide-or-minimize-my-microsoft-swiftkey-keyboard)
documents a downward gesture. Starting inside the keys also leaves the
[system edges](https://developer.android.com/develop/ui/views/touch-and-input/gestures/gesturenav)
available for Back.

A voluntary hide can keep a quick spelling for at most 60 seconds in memory.
A matching field and binding are necessary. The host must also confirm the
exact caret and composing span within 500 ms on return. Private fields and
the local practice field skip retention. A result can be restored without
a new model call. An unverified return never retypes the spelling. See the
[privacy guide](../../privacy.md) and [test setup](../../../android/development.md).
