# Android keyboard trials in December 2026

These are dated observations from the former Android README. Each result
applies to the build, device and scenario described in its section.

[Current Android setup](../../../android/README.md) · [Test instructions](../../../android/development.md) · [Development history](../README.md)

## Daily input checks on 2026-12-24

On a Redmi K50 running Android 14, a data-preserving update installed
the online trial. In the empty practice field we opened the toolbar,
checked both sticker tabs and confirmed that the holiday sticker offered
text only. **Try AI Assistant** showed the inline mic and local commands.
The original keyboard was restored and both practice fields were empty.
The test did not grant microphone access or install an API key.

At 320 × 640 dp and 130% font size, an instrumented test caught the clipped
**返回** label on the earlier assistant button. With the adjusted layout,
17 focused checks passed in each of English and Simplified Chinese on
Android 15. The full debug suite ran before and after the adjustment.
Both times all 61 tests passed on Android 10 and 60 passed on Android 15.
The optional dark tile test ran only on Android 10. The physical K50
retained the earlier trial. The layout update was tested on emulators.

The Android 15 emulator used synthetic speech to revise a Christmas
greeting, cancel dictation and switch editors. With the signed online APK,
a separate app with its own UID and no network permission received the
holiday sticker as a 512 × 512 PNG (63,060 bytes). It verified read-only
access to the selected URI, no grant for a sibling sticker and no remaining
grant after release. When the app declined the picture, the text alternative
stayed available. Only tapping it inserted the text.

The Linux workstation separately exercised the mobile Rust adapter with
fixed synthetic inputs and a live OpenAI endpoint. Across 37 attempts,
28 returned usable responses, eight hit a local deadline and one unsupported
reasoning profile returned HTTP 400. The attempts cover different models,
deadlines, instructions and tasks. Use the times to compare individual
examples. The counts cannot estimate a success rate for the trial.

| Example | Observed result |
| --- | --- |
| Write a greeting, then make it shorter | Sol Medium returned both chat replies in 5.60 s and 2.45 s |
| Continue an invitation twice | Terra with reasoning off added an alternative date and then suggested discussing the location, in 2.39 s and 1.54 s |
| Try Pinyin, Romaji and English | Terra with reasoning off returned three options per example in 1.79 s, 1.73 s and 2.18 s |

The checks used no personal drafts or recordings. They do not measure
phone network latency, microphone accuracy or compatibility with a
specific messaging app. The development builds keep separate package IDs.

## Conversion checks on 2026-12-24

On a Redmi K50 running Android 14, the empty Gemini composer advertised
`inputType=0x000ac001` and `imeOptions=0x40000006`. The 0.12.0 online trial
showed **Direct input**. After an in-place upgrade to a local 0.12.1 build
with the fix, the same field showed **Pinyin · conversion only**. Five
soft-key taps produced `nihao` with **你好** first. Five Backspace taps
cleared the spelling and the strip. No candidate was committed and no
message was sent in Gemini.

The [instrumented test](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
uses the same editor attributes in a private field. It checks the composing
span across rotation, deletion to empty, explicit replacement with **你好**
and **日本語**, literal English input, password isolation and English completion
in the next ordinary editor. This flow passed on Android 10 and 15 emulators.

On a 320 × 640 dp Android 10 emulator, four rotation checks originally
timed out waiting for a shorter keyboard. In portrait the keys were already
at their 30 dp minimum. The keyboard occupied 242 dp in both orientations.
The checks now require four minimum-height rows, a replacement dock and a
visible focused editor at that size. On the 360 × 640 dp control, rotation
still has to reduce the height. The measured change was 278 to 254 dp.

## Keyboard handoff checks on 2026-12-22

These checks used synthetic text in dedicated editors. The phone and
emulator runs exercised several local builds of the 0.12.0 personal trial.
Each final build variant passed the same 101 JVM tests. The Android 10
emulator ran 37 device tests including the system night-mode tile. The
Android 15 emulator ran 36 with the optional tile check skipped.

| Environment | Observed behavior |
| --- | --- |
| Redmi K50, Android 14 | A globe tap returned to the original keyboard with the same editor, 13 letters and caret at position 10. With the floating switcher running, its return action also preserved the caret between the letters in `ni`. Folding replaced the overlay with one draggable keyboard bubble. Expanding brought back one overlay. |
| Redmi K50, input | Short taps exchanged the recent languages. Holding the language key exposed all three. Cancelling the Chinese wheel after previewing the second ending and leaving the assistant preserved `mingtianxiawu`. |
| Android 15 emulator, personal online build | Activation from the launcher and floating switcher worked with the optional service enabled. Return through the launcher, switcher or globe selected the original keyboard at the same caret. Folding survived rotation. Leaving the editor restored one switcher. |
| Android 15 emulator, separate network harness | Three fixed assistant messages ran through the Android request lifecycle with a host-side provider. Editing and moving the caret, switching fields and awaiting an answer in place did not insert a reply. The three provider calls took 1.75–3.55 seconds. A separate host check took 3.17 seconds. No provider credential was installed on a device. |

On the Android 15 emulator at 420 dpi, closing the old editor connection
removed the composing span on rotation. The replacement connection now
marks the verified range without inserting text.

The new dock can appear before the replacement connection is ready.
While the same editor restarts, the local page can remain visible with
selection and paging suspended. Closing the old span still clears the
active composition. A verified restart can restore it within the original
one-second window. The [draw and input checks](lese-keyboard-settings.md#a-page-can-disappear-for-a-frame)
cover both orders of the close and restart callbacks.

At 21 minutes in the first extended run, rotation 69 left `daijoubu` and
its caret intact but dropped the candidates. A separate trace reproduced
the failure on turn 99. The old connection reported the missing span after
the new one had restored it. When that report is still pending, the IME
now processes queued selection events before restoring the verified range.
Moving the caret, changing fields or typing cancels the pending restore.
Replaying that ordering failed on the first turn before the fix and passed
12 Japanese and 14 English turns after it. The replay used a temporary
test build. The regular device suite also edits `daijoubu` in landscape
and continues it in portrait. A separate run on the signed online build
kept the same eight letters, selection and composing range through 136
consecutive changes of orientation.

The keyboard also lost 63 pixels of its last row when the navigation
inset arrived after the first measurement. Reserving it at attachment
kept the AI button in place on the first edit. Tests measure the laid-out
keyboard under the focused editor, outside the window animation.
The 320 dp Android 15 check now measures each row before rotation.
The keyboard reserves space for the navigation bar even if it is still
hidden at attachment and follows the insets as the window opens.

Rotating with the switcher on the left put it over the globe
key. The switcher now measures the rotated window on the next frame.
With `please send` on page two, the same turn kept the 11-character
composition and the page. The switcher cleared the keys, stepped aside
for the landscape wheel and returned to its saved spot in portrait.

To check the folding animation, drag the folded bubble near the bottom
right. Reopen the keyboard, fold and reopen it four times. With the old
fade, the folded bubble appeared by the toolbar before dropping to its
saved position. The dock now gives the incoming view its final bounds
before the first frame. In the Android 15 recordings, the icon appeared
at the intermediate spot in 20 of 105 frames before the change and in
0 of 103 after it. No frame showed both app bubbles. A short gap remained
while Android exchanged windows.

The phone also showed Android's own accessibility shortcut alongside
the app bubble. After the system shortcut was turned off there was one
app bubble. The optional service was off during the handset return tests.
The system picker opened and cancelled cleanly. On a later pass the
vendor picker did not expose a selectable suzaku-map row to the test,
so direct activation on the phone remains unverified.

The Android 15 emulator completed two uninterrupted sessions with signed
online builds. The first took 30 minutes 47 seconds. After the animation
change the same sequence took 30 minutes 46 seconds. Each run stayed in
one process for 27 rounds of English, Chinese and Japanese typing with
98 changes of orientation, 54 folds and 27 visits to the assistant. Each
round also left the app, returned and switched between two practice fields.
Both runs kept the full Japanese composing range on turn 69.

With the optional service off, the final online build also switched from
Gboard through Android's picker and returned to Gboard through the floating
menu. The same field retained `ni` with the caret between the two letters.

Handset checks included pauses. A continuous half-hour session and direct
provider calls on the phone remain untested. The separate network exercise
covered explicit assistant messages only.

## Local check on 2026-12-13

The 0.11.7 development tree was tested on a disposable Android 10
(API 29, x86-64) emulator with software emulation. The first installation
appeared in the package manager before it appeared in the IME list.
On cold boot, Android reported unresponsive system services and terminated
an early Suzaku build while loading classes. The subsequent checks used
platform widgets, a smaller APK and an already booted emulator. Cold-start
performance remains unverified.

The initial debug build included ARM64 and x86-64. All 49 JVM tests passed.
The instrumented editor flow passed on x86-64, including English completion,
Enter confirming a draft without an editor action, Pinyin and Romaji conversion,
stable key bounds during suggestion changes and direct input fields.

During early rotation runs, the app's editor temporarily measured zero
height and lost focus. Reducing the keyboard to 324 dp still reproduced the
problem. Small phones now fold secondary tools and reserve space for system
bars during orientation changes. One intermediate build kept the editor
focused but failed the check that landscape must be shorter than portrait.
On the 360 × 640 dp emulator, the final four-row keyboard measured 278 dp
in portrait and 254 dp in landscape. Both editor tests passed together.
Rotation preserved the focused editor, `ni` composing span and second page.
Choosing **你们** in landscape replaced the spelling once. Switching back to
portrait preserved the committed text.

The initial unsigned release build contained all four ABIs. Each debug and release
library exported all 23 expected JNI methods. No physical phone, haptic
motor, private text, cloud provider, speech service or production signing key
was used for this check.

### Follow-up on continuous typing

The follow-up debug APK included ARM64 and x86-64. Both libraries exposed
all 23 JNI methods. The focused offline Rust suite passed 190 tests,
including Chinese and Japanese sentence tails. All 56 JVM tests passed.

On the new Android 10 emulator, a System UI unresponsive dialog took focus
during the first run. After reboot, one rotation timed out while the window
manager cleared multiple orientation changes. A separate repeatable failure
lost the English prediction between accepting **hello** and typing **w**.
The IME now tracks the expected caret before writing the space and consumes
the pending choice before asking the editor to compose the next letter.

All five instrumented tests passed together on the running x86-64 emulator
with the original 15-second waits. The test corrected `hlelo` to **hello**,
continued to **world** after Space, kept `teh` on Enter and reset suggestions
in the next field. Holding a suggestion through a refresh did not commit
its replacement. The scrolled sentence retained its position. Hand switching
on page two and full-width restoration worked in landscape. The captured
keyboard measured 720 × 556 px in portrait and 1184 × 508 px in landscape
at 320 dpi. The rotation timeout remains a cold-system reliability caveat.

### First use, rotation and fast edits

The next debug build passed 60 JVM tests and 191 focused Rust tests.
The ARM64 and x86-64 libraries each exported all 24 JNI methods. Strict
Clippy checks passed for all four Android targets in dev and test profiles.
All eight instrumented flows passed together on the Android 10 x86-64
emulator. A held letter could not type after rotation or a field change.
The test also confirmed that a cancelled stroke and a delayed recognition
callback could not replace the typed draft.

The table shows medians from three separate app starts per debug build on
the same software-emulated phone. Each run typed `h`, then issued ten clicks
in one main-thread turn, ending with two deletions. The final draft was
`hello w`. The full suite reuses the process and is excluded from the table.

| Measurement | Previous build | Deferred tools and vocabulary warm-up | Final build with combined redraws |
| --- | ---: | ---: | ---: |
| Views under the initial keyboard panel | 105 | 63 | 63 |
| Activity launch to accessible strip, elapsed ms | 21,471 | 18,740 | 14,148 |
| First key, main thread CPU ms | 1,152 | 283 | 188 |
| Ten more clicks, main thread CPU ms | 781 | 959 | 616 |

The intermediate build spent more CPU time on the burst. The final build
keeps each edit synchronous but skips intermediate suggestions when layout
is pending. The final timer includes the queued preview update. Main thread
CPU excludes background vocabulary work. These samples span emulator
restarts with varying system load. They describe the fixture only and do
not establish phone startup time, power use or touch-to-display latency.

Two earlier baseline attempts timed out before the first key with an
Android System UI dialog holding focus. An interrupted emulator process
also required repeating installation. The original 15-second waits and
editor assertions were retained.

### Shared editor lifecycle

On 2026-12-13 the development build passed 64 JVM tests. On a fresh
Android 10 x86-64 emulator, a System UI dialog held focus and six of nine
tests timed out during setup. After the dialog cleared, the same APK passed
all nine tests in one run with the original 15-second waits. The new test
invoked a removed handwriting chip after clearing its strip and after a
field switch. Neither click changed the new draft. Rotation kept the
spelling and the second candidate page.

The [shared event tests](../../../tests/draft_edits/editor_lifecycle.rs) also exercise desktop
and offline dispatch side by side. The device run used a software emulator.
Physical touch, vibration and a live speech provider remain unverified.

### Candidate actions and rendering

On 2026-12-13 the development build passed 68 JVM tests and all nine
instrumented flows in one run on a fresh Android 10 x86-64 software
emulator. A held suggestion stayed cancelled when a letter was typed and
erased before the next render. After rotation, callbacks from the old
page button and scroll view left page two intact. A new tap on the live
strip still delivered the selected text.

Both the ARM64 and x86-64 debug libraries exported the 25 methods declared
by the bridge. The APK passed signature and 16 KiB alignment checks.
The compatibility path for older libraries was checked with snapshot
fixtures only. This run did not measure physical touch latency.
