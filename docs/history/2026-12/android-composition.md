# Same caret, different spelling

30 December 2026 · [Android development](../../../android/development.md) · [Writing decisions](../../development/writing-decisions.md) · [Previous trials](keyboard-readback.md)

In the control build, a writer could type `nihao` and see the caret
in the right place, yet get extra letters on the next tap. The editor
can change which letters are active without moving the caret. We checked
[the next key and a held press](#the-next-key-after-a-range-change).
The [editor assertions](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt)
compare the text and composing range. They do not measure how an app
draws the underline.

These are local builds based on [0.12.5 / 74](https://github.com/Team-silvortex/Suzaku-map/commit/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a).
The checks used dedicated text fields on temporary x86_64 emulators,
English on Android 10 and Simplified Chinese on Android 15. Input and
model replies were synthetic. Identifiers below are SHA-256 prefixes.

## When the caret stays put through a turn

With app `2a544a0b1192` and tests `01a2c600e099`, Android 10 passed
383 checks. The Android 15 run hit its 20-minute limit after 372 starts
and 371 finishes. Two checks had already failed. One waited for the
original spelling in landscape. The other waited for a visible grid
after pulling down on a local word. The run also recorded one skip.

The [restart checks](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeRestartCases.kt)
use `nihao` with the caret at position 5. The first replay called the
restart callback synchronously on the same connection. On Android 15
three of 13 checks failed on the control and two on the revised build.
Both builds failed when the editor closed its composing span just before
or just after the turn. That replay could vary callback order
but could not show what a fresh connection would report.

The revised checks ask Android to reconnect the editor for those two
cases and for changes of range. The tests directly delivered the
configuration change and range reports, including `[2, 5)`. Android
handled the reconnection. The second rebuild still tests a pending
check on the same connection. All three runs below used test APK `b0ae930bcb61`.
The control matched the earlier app's signer and all 96 uncompressed
entries. Two ZIP offsets differed.

| Local emulator | Control `fd37eb402609` | Revised `eccbe5ed0262` |
| --- | --- | --- |
| Android 15 | 10 passed, 3 failed | 13 passed |
| Android 10 | Unchecked | 13 passed |

On Android 15 the control lost its composing range after an early
close and after a second rebuild. It also restored all five letters
as active after the test reported only `hao` during the turn.
The revised build kept `nihao` without a composing range. When the
same field and spelling could be verified, releasing the old key left
`nihao` intact. A fresh press chose **你好**. The reply fixture ran only once.
Android 10 kept the letters without restoring a composing range.

For [protected `ni`](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHideCases.kt),
moving 1 ms before the long-press threshold opened the grid on release.
Moving exactly at the threshold left the strip alone. Both 54 dp pulls
ended 100 ms after the threshold. Only event timestamps varied. No
long-press callback ran. A separate pull through the window reached
**你们** on both builds. The earlier failure has no recorded first-move
time. Its cause and the original rotation callback order remain unknown.

The revised pair then completed all 391 checks on Android 10.
On Android 15, 390 passed and the Android 10 theme test was skipped.
The next three examples were outside that suite.

## The next key after a range change

In rows one and two the test changed the editor’s actual composing
span and reported it directly to the keyboard without moving the caret.
Row two extends `[1, 4)` to `[0, 4)`. Rows one and three both reach
`[2, 5)` after `[0, 5)`, but row three includes a deliberate choice
and new typing inside a single batch edit. We checked the field after
the batch without assuming how many notifications the editor sent.

| Interaction | Control `eccbe5ed0262`, Android 15 | Corrected `0f20b692593e` |
| --- | --- | --- |
| During a keyboard rebuild, narrow `nihao` to `hao`, then type `a` | 8 characters with 6 still composing | `nihaoa` with only `a` composing |
| After choosing **你**, type `hao`. Hold the finish key while the editor extends the range over **你**, then release | Length fell from 4 to 3 | `你hao` remains. The next `a` starts a new spelling |
| Choose **你好** for `nihao` and immediately type `hao` | The new spelling could be selected | Choosing **好** leaves **你好好** |

The control failed the first two of these checks. The failure reports
record lengths and ranges only. They cannot identify the changed letters.
The [selection policy](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCompositionSelectionPolicy.kt)
retires the previous spelling when an established start changes.
[Choosing a word](../../../android/app/src/test/java/dev/suzaku/android/ime/SuzakuCompositionSelectionPolicyTest.kt)
ends the previous spelling, so the next one may start elsewhere.

Both builds used test APK `dd2d3ffd28a1`. The corrected pair passed
the 16 restart checks on Android 15. Android 10 passed 62 at double
text size, including all 16 and the writing and writeback groups. These
checks cover the reported range and editor contents. They do not
establish what a third-party editor will report.

## Catching a broken test plan before a guest starts

In the [plan for a single file](../../../scripts/android-checks.py),
`ImeRestartCases.kt` selected only Android 15. A change to
`SuzakuInputMethodService.kt` sent the restart group only to Android 10
because the plan also included the system theme check. Each plan missed
one side of the spelling check. A separate plan for `WritingTarget.kt`
passed `--night-mode` without selecting the theme check. The emulator
runner rejected the command before starting a guest.

We grouped the 283 Android source and test paths declared in the tensor
by the set of owners for a single edited file. We then passed the
commands through the real argument parser, stopping before device access.
Each of the 86 distinct plans counted once.

| Check | Before | After |
| --- | --- | --- |
| Generated emulator commands | 142 | 149 |
| Commands rejected by the parser | 9 | 0 |
| Plans omitting the restart group on one image | 23 | 0 |
| Candidate width plans missing the narrow, double-size check | 4 of 30 | 0 of 30 |

A rejected command can also leave a group uncovered. Counts overlap.
[Regression checks](../../../scripts/test-android-emulator.py)
combine restarts with theme and writing changes. Focused runs keep
the system theme check on Android 10. The standard full commands did
not change. Running the restart group on both images leaves some
editor-specific cases in other groups for the complete suite.

We also paired `SuzakuViewUpdates.kt` with one file from each of the 86
sets, in both argument orders. Previously, selecting the shared file
replaced the double-size checks with two standard runs. Of these
combinations, 55 needed the extra narrow run and all 55 now include it.
In the first revision of this change, the plan for `CandidateSizing.kt`
did restore writeback but still omitted the candidate width checks.
All 30 combinations involving candidate width now include both
`candidate` and `overlap`. We then grouped all 39,903
unordered pairs of different paths by their combined owners. One
example per set gave 1,961 plans and 791 distinct emulator commands.
Their selections covered the declared cases and required display
profiles. Parsing does not establish a device result.

For a smaller [first look at candidate layout](../../../android/development.md),
we ran the same seven cases at double text size on short displays. The
Android 10 run took 49 seconds and Android 15 took 74 seconds, both with
a fresh guest, installation and five drawings. All seven passed on each
image. These are individual wall times on one host. They say nothing
about the time from a keystroke to a suggestion.

## Complete runs and installed content

We kept the `0f20b692593e` and `dd2d3ffd28a1` pair fixed across
the following runs. The first new Android 15 run ended with status
143. The last sampled event showed check 250 starting. There was no
final report or recorded assertion failure. We could not identify
who sent the signal. A fresh run started from the beginning with the
same 20-minute instrumentation limit.

| Separate temporary guest | Selected | Passed | Skipped |
| --- | ---: | ---: | --- |
| Android 15, normal text | 394 | 393 | 1 system theme check |
| Android 10, normal text | 394 | 394 | 0 |
| Android 10, double text, candidate, overlap, writing and writeback | 90 | 90 | 0 |

The system theme check ran on Android 10. The last row uses the
additional run planned for `SuzakuViewUpdates.kt` together with
`SuzakuCandidateRow.kt`. It overlaps the full suite and the earlier
62 checks.

We also built three separate APKs for x86_64 and arm64-v8a from the
same sources. Each passed the same 257 JVM tests. Lint reported the
same warnings as the earlier build.

| Variant | APK SHA-256 prefix | Declares Internet permission | Lint warnings |
| --- | --- | --- | ---: |
| Debug | `e25233e28485` | Yes | 14 |
| Online | `9e1f5057a15d` | Yes | 12 |
| Preview | `ffb918581dab` | No | 12 |

The dual-ABI Debug APK contained the same 96 files as the emulator
application plus the ARM64 library. The separate test APK
(`e20526c89784`) matched the installed test package's signer and all 11
uncompressed members. Nine archive offsets differed. The isolated
checks did not exercise an ARM phone, a personal editor, live speech
recognition or a remote model.
