# Keep dictation controls in reach

30 December 2026 · [Android guide](../../../android/assistant.md#dictate-a-sentence) · [Earlier keyboard trials](in-flight-edits.md#one-keyboard-container-in-both-layouts) · [Writing decisions](../../development/writing-decisions.md)

Long speech now scrolls inside the preview while the actions stay in
place. A writer who chooses a word with the other thumb can still
[review the transcript before insertion](#when-append-becomes-insert).
The same run exposed a separate [pause in a typing test](#one-reading-or-two).
See [what the dictation checks cover](#scope-of-the-checks).
Later trials found that [a short pull could pick a word](#pulling-on-a-word-without-opening-a-list)
and that [a passing test could hide a cut-off line](#when-the-last-line-gets-cut-off).
A later [editor restart](android-composition.md#when-the-caret-stays-put-through-a-turn) left
the letters and caret in place but changed which part could be edited.

These are local changes over [0.12.5](https://github.com/Team-silvortex/Suzaku-map/commit/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a).
Tests supplied [synthetic speech events](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SyntheticSpeech.kt)
to the Debug keyboard. They used a private test editor on temporary
x86_64 emulators. No microphone, personal input, K50 or external model
took part. Short hashes below are the first 12 characters of the APKs'
SHA-256 digests.

## What disappeared

The first attempt at a complete Android 10 run with app `a2fb9dcb8bdf` and tests
`7ae9685e8138` ended with process status 143. The observer counted
226 starts, 225 finishes and two failures, in long dictation and
[Hybrid](#one-reading-or-two). The cause of the interruption is unknown.
That run gave no verdict on the rest of the suite.

1. The initial assertion accepted only a visible, disabled insert button.
   With the same app, diagnostic test `d6cf66d280e6` found no such
   accessibility node or visible control. The editor still had focus.
2. Test `d30939b49fda` measured the button directly after the layout
   settled. On the 320 × 640 English screen the temporary words took
   510 px. A 472 px viewport held 592 px of content. The disabled
   button occupied y = 544 to 592, entirely outside the viewport. On
   the 1080 × 2400 Simplified Chinese screen, the completed text failed
   the check for scrolling inside the reader.
3. Giving the transcript a fixed share of the keyboard
   (`108f039bad93`) passed the same four checks on both displays at
   normal text size and both shorter displays at double size. These
   were one dictation case and three Hybrid cases. We then checked the
   editor and the moving bars as well.

## What the editor could still show

On Android 15 at 1080 × 1260 and 420 dpi, the caret line ran from
26 to 141 px in the editor. Only 26 to 77 remained visible. The buttons
were reachable but the writer could see just 51 of the required 115 px.
On Android 10 at 320 × 520 and 160 dpi, an animated bar reached from
−0.6875 to 20.6875 px inside a 20 px row. Both displays used double
text size. With test `4e7e7a5393a5` the bar check failed on both, the
editor check on Android 15.

App `8a63379f20a3` limited the reader to the space available after
reserving an editor line. The bars could use the existing 28 dp header.
The same tests passed on the short Android 15 display, together with
the five-row command check. The keyboard drawing measured 1040 px
high, down from 1146. The editor assertion used screen coordinates in
both windows. The drawings alone show only the keyboard.

On a taller, narrow phone, a different limit surfaced. Its short side
governs the height of the letter keys during rotation. With a 320 × 640
display and double text, the transcript had 40 px after padding.
Its final Chinese line needed 46. A 320 × 520 trial on the same OS had
passed because the compact layout used the available height instead.

The next test (`a7792fb4686b`) started with `hi`, opened dictation
in landscape and supplied a long Chinese sentence. Two independent
failures appeared with `8a63379f20a3`.

| Display rotated to landscape, double text | Observation |
| --- | --- |
| Android 10, 640 × 320, English | The last line still needed 46 px. It had 30. |
| Android 15, 2400 × 1080, Simplified Chinese | The editor line occupied 26–132 px. Only 26–110 px remained visible. A wide window could show chat beside the keys, so its default geometry left no extra space for the editor during dictation. |

The [voice panel](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuDictationPanel.kt)
now asks for two nominal lines at the current text scale, plus the
actual title, controls, margins and padding. The [keyboard](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardDock.kt)
limits that request to the space below the original editor line.
Landscape can share one header row between tools and spelling. A short
phone may still have room for only one full transcript line.

With the same tests on app `6a4cc88669ce`, the two standard displays
each passed seven cases. Both short portrait displays passed nine
cases apiece. The sets overlap. They used double text throughout.

| Guest | Portrait keyboard at review | Landscape keyboard at review | Short portrait at review |
| --- | --- | --- | --- |
| Android 10 | 320 × 310 | 640 × 236 | 320 × 412 |
| Android 15 | 1080 × 1059 | 2400 × 858 | 1080 × 1040 |

The actions stayed at the same coordinates as the privacy notice gave
way to a temporary result and then to an editable transcript. In portrait a swipe
scrolled the preview alone. In landscape, cancelling the preview left
`hi` editable. Pressing `t` produced `hit`. The [test editor](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestInteractions.kt)
can scroll to the caret. Other apps control their own field placement.

## When Append becomes Insert

The label under a finger can change without the keyboard closing.
We used the [two-thumb fixture](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TwoThumbStroke.kt)
to press **Append to draft** over a finished transcript while `nihao`
was still being composed. The second thumb chose **你好**. The test
first confirmed the editor contained only **你好** and the button now
offered **Insert text**. Lifting the first thumb changed the field again.

One attempt stopped at test discovery. A shared
helper in a scenario file had no corresponding JUnit entry. Moving it
beside the other interaction helpers restored the one-to-one check. On
app `6a4cc88669ce`, test `c054958804c1` then showed the extra change
on Android 10 and 15. Test `42f89c740b77` added a second case. After
a tap, before Android delivered the click, the test appended a punctuation
mark to the editable transcript and removed it. The previous click still
inserted text. This second case controls the order of events directly.
It gives no estimate of how often real users hit that timing.

With the second test APK both cases failed on both Android versions.
An isolated Android 10 replay compared the resulting string to
`你好下周见` and confirmed an exact match, including the unrequested
transcript. The comparison logged a boolean.

The [insert control](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuDictationPanel.kt)
now retires the previous press when its action or the words change.
It reuses the same [draw check](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyTouch.kt)
as Stop and Redo. With the identical tests and app `7ca19cd29bc5` the
first release left just **你好** and kept **下周见** in the preview.
A new tap appended the words once. The edited transcript
also stayed in its preview until the writer tapped again.

## One reading or two

The original Hybrid failure counted calls at the end. It did not record
which spellings had reached the model substitute. Eight separate attempts
at the original gesture passed. Deliberately pausing after ten letters
of `wodudaozheyiyele` reproduced the count mismatch. Calls had lengths
`[10, 16]` before resizing and `[10, 16]` after choosing the word.
This demonstrates how a pause could explain the failure. The original
cause remains unconfirmed.

The [two input traces](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridLeadCases.kt)
now distinguish uninterrupted typing from waiting for `我读到这`
before finishing the reading. They press the actual letter keys without
waiting for an accessibility scan between letters. Both require exactly
the expected ordered language and spelling pairs. The AI slot narrows from
120 to 72 dp, the full local option comes back into view, and Enter must
produce `我读到这一页了`. Neither trace allows an extra generation
during the resize. The keyboard's delay and retry rules are unchanged.

## Scope of the checks

The [dictation cases](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeVoiceCases.kt)
check the last line's required height. On the final pair they also
compare the actual visible rectangle to the text after scrolling.
At least one nonempty line must fit in full, with no ellipsis. The
interim text is a hint. Its check covers the temporary words,
the unchanged editor, the disabled action and the location of the controls.
Only the final result has the line visibility check.

| x86_64 Debug APK | SHA-256 |
| --- | --- |
| Application | `7ca19cd29bc5b42349aa2516f54bc2eeb5517d3b6b817dd837431d99bcbc4a34` |
| Instrumentation | `42f89c740b777fd9fd0f0d423c8fa1b8fc4c31bee97d2f14f4d9bd62e25318a2` |

A double-size Android 15 run ended with status 143. A sample while it
was active had seen 34 starts and 33 completions. Its cause is unknown.
The same 46 cases passed on a fresh guest at the original size and
deadline. Android 10 passed the same selection independently.
Both short portrait guests also passed eleven cases each at double
text size. These overlap with the longer runs. Across 38 comparable
keyboard drawings on the builds immediately before and after the press
fix, the dimensions matched throughout. 27 were pixel-identical.
The remaining differences were confined to the voice meter, the
assistant emblem, or text in a moving wheel preview. None of the
transcript action rows moved.

### Which APK ran?

A separate local build produced the following three signed packages for
both arm64-v8a and x86_64. The same 256 JVM tests passed in each variant
with no skips. Lint found no new issues when compared by ID, message and
file against each variant's previous XML report. The initial comparison
expected two extra counts in the older Preview summary. Reading both raw
reports confirmed zero additions and zero removals for that variant too.

| Variant | APK SHA-256 prefix | Declares Internet permission | Existing lint warnings |
| --- | --- | --- | --- |
| Debug | `35d0a48a768c` | Yes | 14 |
| Online | `9efbd15b9811` | Yes | 12 |
| Preview | `0a8282f77dbf` | No | 12 |

All 96 entries in the x86_64 app matched the corresponding entries in
this Debug build byte for byte. The latter also contained the ARM library.
The two instrumentation APKs failed a whole-file comparison. Both had
valid signatures from the same development certificate and the same 11
entries by name and uncompressed SHA-256. The offset of `classes3.dex`
differed. The separate build's test APK was `0ff0bd5af640`. All emulator
results in [this section](#scope-of-the-checks) use `42f89c740b77`.
These runs establish neither ARM device behavior nor network access.

### Complete keyboard runs

Each row used a new temporary emulator and the same x86_64 pair listed
above. Each of the 379 tests started and finished once per row.
The Android 10 run includes the system light/dark transition.
That case is the only skip on Android 15.

| Emulator and app language | Text scale | Passed | Skipped |
| --- | --- | --- | --- |
| Android 10, English | 100% | 379 | 0 |
| Android 15, Simplified Chinese | 100% | 378 | 1 |
| Android 10, English | 200% | 379 | 0 |
| Android 15, Simplified Chinese | 200% | 378 | 1 |

The targeted checks above overlap with this suite. These results apply
to this pair only. The earlier interrupted runs remain separate.

## Pulling on a word without opening a list

A small drag used to count as choosing a word in two places. With
`ni` underlined, a single model answer, **你**, went into the field.
With **下周见** in a dictation preview, the same motion picked
**你好** in place of `nihao`. In both cases there was no grid to
open. A tap and a request to open a list are separate decisions.

The [sample gestures](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestInteractions.kt)
start at the center of the word. A 16 dp downward move still ends inside
the key. In the development build that movement leaves the spelling
editable. This also holds when the last coordinate arrives only at release.
A 2 dp movement still allows a tap. A separate case keeps the slow pull
to open a list available when there are more choices.

During dictation, moving between two groups should leave the preview
and spelling alone. The active arrow measured 42 × 48 px on Android 10
and 110 × 126 px on Android 15. Each was narrower than the keyboard's
48 dp minimum. The only available direction now shares one square with
the group number. The arrow met the minimum in both directions on both systems.
Changing groups and returning kept **下周见** in the preview.
After choosing **你好**, cancelling dictation and typing `n`, the test
field held **你好n**. All four image pairs changed only within the
suggestion row.

The first attempt at the two [dictation checks](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeVoiceCases.kt)
used the wrong starting point. The checks typed `nihao` but
expected the page for `ni`. The page check now accepts the expected
spelling and leading word. Its earlier callers still require the original
pair. With that correction, the same instrumentation APK `f2d1e8ce26fe`
ran on both sides of the comparison.

| x86_64 Debug, double text size | Android 10, English | Android 15, Simplified Chinese |
| --- | --- | --- |
| Before, `7ca19cd29bc5` | 3 failed out of 5 | 3 failed out of 5 |
| After, `5c05af7e3963` | 5 passed | 5 passed |
| After, shorter portrait window | 13 passed | 13 passed |

The first Android 15 run after the fix exited with status 143 before a
usable result. The cause is unknown. A fresh guest ran those five tests
with the same APK pair and deadline. The shorter runs include the
five focused cases. All replies and motion samples were supplied by the
tests. The checks cover changes in the field and the controls. How often
a person misses a word remains unmeasured.

The complete suite on `5c05af7e3963` contained 382 methods. At both
normal and double text size, Android 10 passed all 382. Android 15
passed 381 each time and skipped the system theme case. Those runs
did not check the bottom edge of the Japanese sentence below.

## When the last line gets cut off

All 13 checks on the short Android 10 display passed. The drawing of
the expanded list still cut through the last line of **明日の予定を確認します。**
The words were present in order. Measuring the last line in its own
button revealed the problem.

With double text size on the 320 × 520 px display, the Japanese and
mixed Chinese and English examples each needed 92 px in an 80 px box.
The Japanese text had no ellipsis. On the 1080 × 1260 px display it fit
on one line. The mixed example needed 220 px in a 191 px box. Both
mixed previews showed an ellipsis but still needed the whole second line.

A [full-width preview](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateGrid.kt)
now uses the height of its actual lines. The list can scroll within the
same keyboard height. The [three checks](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeCandidateGridCases.kt)
distinguish three outcomes.

* In Japanese, read the entire sentence, scroll without choosing and
  tap **あした**. The order stays the same.
* In English, review the second suggestion, **we can confirm the agenda.**
  Use it once and check the text in the field.
* In Hybrid, read a long sentence containing **B 馆** and **ID**.
  The list can shorten it after two lines. The review contains the
  complete sentence. Cancel keeps `ni` under composition. Only one
  synthetic model call occurs.

The first test of the corrected layout failed on both systems. It
expected **你** when the writer had only opened the longer answer.
An earlier example had already selected **你**. This case never did.
The corrected test checks the original `ni` and its composing span
before review, during review and after cancellation.

The comparison below used that same test APK `01a2c600e099` on each
side. The rebuilt control `1c2702132a44` and the earlier
`5c05af7e3963` had matching signers and all 96 uncompressed entries
matched. The ZIP offset of `classes3.dex` differed, so their file
hashes differ.

| Short portrait, double text size | Android 10, English | Android 15, Simplified Chinese |
| --- | --- | --- |
| Control, `1c2702132a44` | Japanese and mixed examples failed | Mixed example failed |
| Corrected, `2a544a0b1192` | 3 passed | 3 passed |
| Broader check on the corrected build | 20 passed | 20 passed |

The 20 include the three examples. The drawings show keyboard content
only. The checks establish the line bounds and the editing outcome on
these two system images. Phone fonts and real touch accuracy remain
open.
