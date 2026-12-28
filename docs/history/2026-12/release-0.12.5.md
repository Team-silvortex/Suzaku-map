# 0.12.5 source preparation

28 December 2026 · [0.12.5 / build 74](../../releases/0.12.5.md) · Parent
`e92086663743b424eecf660baefb08b88c48a940`

The public Linux Alpha remains [0.12.0](../../releases/0.12.0.md).
This record covers local checks on a source update.

## Before the version change

- [Touch and recovery](android-ergonomics.md) covers overlapping presses,
  hiding the keyboard, restoring a spelling and leaving a field.
- [Keyboard modules](android-iteration.md) records the split of the
  views and test cases, the Android build dependency check and the
  limits of selecting tests by filename.
- [Typing replay](android-typing-replay.md) separates nine local model
  requests on Linux from the replay of those replies in Android editors.
  The replay does not measure live model latency on a phone.

The three new wheel cases used the same instrumentation APK on both
sides of the comparison. At 200% text size, all three failed on the
earlier keyboard on both Android 10 and Android 15. On the 320 dp
screen, 14:45 could appear as 4:45. A third suggestion could keep the
selected meeting time out of view. A Japanese line following English
text needed 9 more pixels on Android 10 and 18 more on Android 15.
These are line box differences. The cases measure the first frame
and check the original selection indices with synthetic labels.

One Android 15 comparison stopped with exit 143 before a receipt.
A new guest produced the three original failures. An intermediate fix
then scrolled a two-line preview to the bottom too early. Keeping the
lead-in when the changed line fits restored the pause gesture. All
16 focused checks passed on both guests at 100% and 200% text size.

## Version consistency

The Cargo manifest and lockfile, the Android project and both macOS
bundle templates agree on 0.12.5. Android and macOS use build 74.
Only eight version values changed across the five files. Dependency
versions and checksums stayed the same.

## Android build 74

The first Gradle run stopped with Rust error `E0463`. The explicitly
named 1.95.0 installation lacked the Android standard library. The
installed stable toolchain had the same Rust 1.95.0 compiler revision
and the required targets. The full offline build passed with that
toolchain and one Gradle worker.

Debug, Online and Preview each passed the same 220 JVM tests in 31
classes without skips. Lint reported zero errors. The 14 Debug, 12
Online and 12 Preview warnings matched the previous reports by issue,
message and source file. Gradle still reported deprecated behavior.

The three apps and the instrumentation APK passed signature and ZIP
checks. An initial comparison found build 72 in a directory labeled for
0.12.4. The comparison used a separate set verified as 0.12.4 / 73 by
its manifests. Application IDs, signers and permissions match that set.
Debug and Online declare Internet access. Preview omits it.

ARM64 and x86-64 passed the 16 KiB ZIP and ELF alignment checks. Each
library exported all 44 JNI methods declared by Kotlin. Online and
Preview contained identical native code for each architecture.

Android Clippy passed with warnings denied for both the development
and test profiles on ARM64, x86-64, ARMv7 and x86. The two 32-bit
architectures were compile checks only.

## Android 15 rotation investigation

In the first full Android 15 run, case 250 of 267,
`clipboardActionsFitTheFirstFrameWithLongTextAndStayInsideTheirEditor`,
timed out waiting for `toolClipboard` after rotation. The focused
fixture had a usable viewport and an enabled, laid-out button. The
accessibility query could not find that button. The timeout happened
before opening the clipboard. The fixture supplies synthetic data.

On another guest the preceding dictation case, the clipboard case and
the [earlier landscape assistant case](release-0.12.4.md#android-build-73)
passed together in five consecutive instrumentation processes.

A separate diagnostic APK compared the live button with the test
service's view of the same window. In 23 of 30 turns to landscape,
the first window list lacked an IME. On turn 30, an extra immediate
query lost sight of a button that had just been visible, ending the
probe. A second probe observed the transition over 72 rotations.
In 53 of 72 the first list lacked an IME. All 72 reached the visible
button check without clearing the accessibility cache. These brief
gaps do not explain the original 15-second timeout. Its cause remains
open. The probes contributed no tests to the release counts.

## Complete Android runs

Every run below used a fresh x86-64 emulator and the full 267-case
catalog. The app and instrumentation APKs matched the originals by
SHA-256, including after the diagnostic build. The normal-size Android
15 row is a complete second run. The first had 265 passes, the one
timeout above and one skip. No assertion or deadline changed.

| Android | App language | Text size | Passed | Skipped |
| --- | --- | ---: | ---: | ---: |
| 10 | English | 100% | 267 | 0 |
| 10 | English | 200% | 267 | 0 |
| 15 | English | 100% | 266 | 1 |
| 15 | Simplified Chinese | 200% | 266 | 1 |

The system day and night switch runs only on Android 10. It passed at
both sizes and accounts for the Android 15 skips. All 129 earlier
case names remain in the catalog alongside 138 new ones. Only Debug
ran on the guests. These runs did not use a phone or a paid model.

## Rust regression

The full run passed 3,876 tests in 155 result groups, including
doctests. No test was filtered out. The 43 explicitly ignored tests
matched the build 73 list. The separate headless run passed 1,132
tests in four groups, with the same three ignores as before. The
two profiles overlap. Both passed strict all-target Clippy with
the locked dependencies and one build job. The headless tools built
successfully.

The full run included the [helper exit regression](android-typing-replay.md#a-linux-regression-found-during-verification)
and a check that a Pinyin correction belongs to the original Android
draft. With the outdoors pack installed, swapping letters in
`yuecuh` can suggest either 月初 or 月出. The merged pack test
verified that this ambiguity suppresses the correction.

## Linux input

The [private desktop run](../../../scripts/test-linux-ci.sh) passed 26 UI
cases. Both the default IBus presentation and opt-in inline preedit
passed the lifecycle, composition, recovery and fallback sessions.
Each ran 20 English, 20 Chinese and 13 Japanese inputs against a local
HTTP 503 fixture and a timeout, for 106 fallback checks per mode.
An earlier inline run ended without an exit status before the machine
restarted. Only the subsequent complete run counts here.

The separate custom shortcut and delayed settings checks passed, as
did all 14 offline pack workflows. The [GTK3 run](../../../scripts/test-linux-apps.sh)
passed 24 input and presentation workflows. These sessions used
private displays and buses.

## Source checks

Rust formatting and 486 tests across 25 supporting Python scripts
passed. The [functional tensor](../../functional-tensor.json) covers
90 functions and 105 associations. A clean source export passed the
documentation, package link, Android case inventory and Cargo manifest
checks. GitHub Actions and binary publication are separate from this
local record.
