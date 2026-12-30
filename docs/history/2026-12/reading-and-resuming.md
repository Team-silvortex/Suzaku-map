# Reading a choice and resuming a draft

29 December 2026 · [Writing decisions](../../development/writing-decisions.md) · [Architecture](../../development/architecture.md) · [Functional network](../../functional-network.md)

This is a local development record over
[`da2a849`](https://github.com/Team-silvortex/Suzaku-map/commit/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a).
The working tree included the [expanded candidate list](android-expanded-candidates.md)
and [Hybrid typing](android-hybrid.md) before this review. The public Linux
download remains [0.12.0](../../releases/0.12.0.md). This review used
synthetic text, disposable Android emulators, controlled model replies and
an isolated Linux desktop. No phone update or live inference took place.

For later trials with the same starting point, see [candidate reflow and delayed editor reports](in-flight-edits.md).

## Keep a decision while editing another part

Select **明天** in `mingtianxiawuqu`. The editor now has one marked range,
`明天xiawuqu`. Open **Write** by tapping the spelling. The earlier version
kept all the visible characters but lost which of them had been chosen.

| Observation on Android 10 at 200% | Before | After |
| --- | --- | --- |
| Local conversion in Write | The separate **下午去** button could not be selected. | Choosing **下午去** produces **明天下午去**. Undo, return to quick typing and press Backspace to recover `mingtianxiawuqu`. |
| Hybrid followed by an explicit request in Write | The fixture received `明天xiawuqu` in the replaceable part of the second request. | The reading is `xiawuqu`. The fixture offers **下午取** and adoption results in **明天下午取** in Write. |
| Destination and request count | The old hybrid check stopped at the wrong reading. | The original field retains the marked text until **Insert**. Returning to quick typing and reopening Write adds no call. The fixture received two calls in total, the initial one and the explicit one. |

[WritingDraft](../../../android/app/src/main/java/dev/suzaku/android/ime/WritingDraft.kt)
takes the boundary of a choice made in the current composition. It
does not infer a choice from the characters. In quick typing the chosen
part stays on device during later spelling requests. In Write the
highlighted excerpt may supply it as context on an explicit request.
[Unit cases](../../../android/app/src/test/java/dev/suzaku/android/ime/WritingDraftTest.kt)
check the distinction, an unrelated prefix, stale replies after undo
and a local draft with no permission to send. Both
[editor scenarios](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeWritingCases.kt)
passed in two successive focused passes on a fresh emulator.
Their scripted choices establish the resulting text and request count.
They do not measure which suggestion a person would prefer.

## Readable controls

The first 16 scenarios passed on both Android 10 in English at 200%
and Android 15 in Simplified Chinese at 100%. Reviewing the 31 keyboard
drawings from each run revealed issues a successful tap alone could miss.

| What failed | What the next check established |
| --- | --- |
| In the narrow assistant view a two-line local hint used an 82 px view in a 50 px viewport. The first text-fit change still failed. | A layout pass when the hint changes size keeps its full text visible. The next draft preview uses the requested 15 sp body size. |
| After choosing Chinese in the language menu in Write, only 44 px of a 48 px language key were visible. A separate check failed on the handwriting status. | The writing row and tool headers now fit without trimming the language key. Eight focused cases passed. |
| At width 320 the Linux Shift drawing spanned 72.5% of the key height. The small bottom layout failed the choice-to-counter comparison. The active tool and assistant both had a solid fill. | Shift and Backspace keep their targets. The glyph bounds occupy 40% to under 60% of height at widths 320, 900 and 1440. The assistant retains the solid fill. |

On Android the limit applies to fixed controls and short status text.
Draft and response text retain their own size. The
[desktop drawing tests](../../../src/ime/gpu/bottom_dock_tests.rs)
check the same Chinese choice against its counter at three text sizes
in both placements. Opening the list keeps the height and centers the
word within one pixel of its target. Actual candidate selection was also
checked in GTK. These observations cannot establish physical comfort,
first-use discovery or behavior on every device font.

## Checks before the edge marker

The Linux library, panel and seven integration suites passed 1,773
tests with 34 explicitly ignored. A separate isolated run passed 26 UI
checks. The focused 53 drawing checks overlap the larger run. Strict
Clippy passed. In a private Xvfb session the GTK, IBus and XTest workflows
passed 37 follow-caret, 46 bottom and 49 automatic layout scenarios.
These suites share scenarios. The checks did not cover a physical touch
screen or a native Wayland session.

All Android runs used x86_64 Debug builds with synthetic fields.
The first full checks below used these APKs. The last column records
their SHA-256 digests.

| File | SHA-256 |
| --- | --- |
| `app-debug.apk` | `28e70761136b7555349826ef5680e94989b5733f359ec656d6a8344723811ef4` |
| `app-debug-androidTest.apk` | `a045cca6d37364b7764c6555754e159472e78f932436da7185e1db69282e7759` |

The full Android 10 run used a fresh 320 dp guest, English and 200%
text, including the system theme transition. It passed all 314 tests.
A focused sample on a separate guest passed 21 tests and exported
35 drawings. The scenarios overlap the full run.

After the settings failure recorded below, a separate full Android 15
run on a fresh 1080 × 2400 guest at 420 dpi used Simplified Chinese
and 200% text. All 314 cases reached a result. It passed 313 and
skipped only `systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor`,
which uses the Android 10 theme tile. This was a complete run with the
same APKs. It took no results from the earlier run.

A separate Android 15 sample at regular text size passed 21 cases and
exported 35 drawings. On Android 10 at 200%, seven cases covering a
late reply, rotation, source changes, focus and partial Pinyin choices
passed three consecutive times. These observation runs used the same
pair of APKs as the first full checks.

## Interrupted and incomplete observations

An earlier combined run stopped with signal 15 and no final test
receipt. Its cause is unknown. In a separate 212-case run on Android
10 at 200%, case 120 failed at the second voluntary hide in
[`hidingCannotReplayARequestOrReplaceTheVisibleAnswerWithALateReply`](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeSmartSessionCases.kt).
The field retained `你好mingtian` and caret 10, but the marked range
was absent instead of 2–10. Five consecutive focused runs with the
same build passed. The late-answer checks after the failed assertion
were not reached in that run. No causal explanation or fix is claimed.
The owner, caret, composing text and time checks remain in force.

A later 214-case run reached drawing export and failed there. It
reported 130 drawings against a maximum of 128. Keep this run separate
from the smaller visual sample and fresh acceptance runs. The exporter
limit and test assertions were unchanged.

On a new Android 15 guest at 200% with a Simplified Chinese app,
the first full run failed in case 26 of 314. During teardown of
[`examplesRequireTheVisibleReviewAndAnUnchangedSnapshot`](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/KeyboardSettingsTest.kt)
the panel had detached. [The check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TestActivityWindows.kt)
could not confirm a different focused application within ten seconds.
That receipt establishes a failed handoff check. It does not identify
a failure of the number-row change or the reason for the missing focus.
On a fresh guest the same two APKs passed all nine settings cases
in three consecutive instrumentation processes. The original failure
remains open. The focus requirement and deadline are unchanged.

## The fourth word on the first row

At normal text size on Android 15 the row for `mingtianxiawuqu` showed
**明天下午去**, **明天**, **明天下午** and what looked like **明天** again.
The [instrumented check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridCases.kt)
failed against the unchanged app APK. The last word was **明天下午确实**.
Only 90 of 256 px were visible. The cropped glyphs still occupied 38
rows of pixels. Only the second entry was the two-character choice.

The [strip](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuTouchFeedback.kt)
paints an ellipsis when only a narrow fragment of a later word would
be visible at the starting position. It keeps each label and touch
target intact. [The check for a cut word](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateChips.kt)
leaves the first word, selected word, fully visible text and host
completions alone. Scrolling reveals the existing words. Chinese and
Japanese samples passed the drawing check after the change.

With the marker in place, 21 focused scenarios passed on each guest.
They exported 35 drawings on Android 10 and 36 on Android 15. A full
Android 10 run passed 314 tests. A separate progress observer ended
early. It did not own the test result. An Android 15 run at 200% stopped
with signal 15 after its observer had seen 57 starts and 56 finishes.
The cause of that interruption is unknown.

## How much of the editor a preview covers

Choosing the marked word on the 1080 × 2400 guest at normal text size
opened a single preview as tall as the entire selection wheel. A new
[check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestInteractions.kt)
failed on the same application APK. The preview used 686 px for 56 px
of text and a 126 px action row.

The [single local preview](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuContinuationFan.kt)
now measures the text at the available width above the keyboard. On the
same example the extra height fell from 686 to 274 px. The keyboard
without a preview remained 865 px high. Cancel and Use retained their
48 dp targets and the letter keys kept their screen coordinates. The
wheel and multi-round review keep their space so changing the current
choice does not move actions under the finger. This example measures
the editor area left visible. It says nothing about how often a person
will make a mistaken selection.

At 200% with the English interface on Android 10, **yuanzeshangbuixng**
was shortened in the first row to keep **原则上不行** in reach. Tapping the
shortened spelling opened its full text. Cancel kept the draft available
for further editing. The [spelling case](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeCandidateCases.kt)
checks the same target sizes and key positions when the label needs
shortening.

## Checks on the fitted preview

The focused sample passed all 22 cases and exported 37 drawings per
guest. Android 10 used 200% text in English. Android 15 used normal text
in Simplified Chinese. Each guest used the same application and test files.

| File | SHA-256 |
| --- | --- |
| `app-debug.apk` | `9ec5df78a25f5fe18a96adb01cf4316d87b35159933e82b26bd6622ac44586b6` |
| `app-debug-androidTest.apk` | `b69f77469a6eca29714d3796894fcb4c5d8ac4532d86b4c913ce123a09c00082` |

The first full Android 10 attempt with this pair stopped with signal
15. Its separate observer ended at the same time after recording the
start of case 195. There is no result for that case in this attempt.
The local cgroup counter for out-of-memory kills read zero when
checked afterwards. The cause remains unknown. All 41 source and test
files and both APKs matched their saved digests before a fresh run.

Two new guests used 200% text. The full Android 10 run in English
passed 314 tests with no skips. On Android 15 in Simplified Chinese,
313 passed and only the Android 10 system theme case was skipped. The
two runs used the fitted-preview APKs listed above. They ran the full
test plan independently. The 239 JVM tests passed. Android Lint reported
the same 14 Debug and 12 Online warnings as before, with no errors.

## How to read the calibration

The [tensor](../../functional-tensor.json) records F91 for visible actions
on Android and desktop, and F92 for partial choices and revisions on
Android. R38–R40 have scoped implementation and regression evidence.
The earlier 105 associations keep their scores. The four new associations
leave field acceptance unknown. F92 includes R41 for navigation. Tracing
R41 by itself yields one design reference and no implementation score.

The first draft of the inventory classified a shared view helper as
an owner of only the keyboard label checks. A planner regression caught
a proposed subset of 73 device cases which dropped Android 15. The helper
retains shared Android ownership. R38 names it directly. The same three
example edits now select the complete Android 10 and 15 plans.
The planner result does not certify execution.

The source digest for the fitted-preview snapshot was
`18d57d9154e22636765494b68f4ff199506dafd982944ca528f9056b3588df70`.
The impact query on the 41 source, resource and test files changed
during this review identified 24 implementations and 13 contracts.
These counts exclude earlier edits that were already in the working
tree. The digest names the code covered by the inventory and excludes
prose. It gives no release or device qualification.
