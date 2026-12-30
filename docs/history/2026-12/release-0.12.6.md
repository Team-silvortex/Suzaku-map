# 0.12.6 source preparation

30 December 2026 · [0.12.6 / build 75](../../releases/0.12.6.md) ·
[Parent da2a849](https://github.com/Team-silvortex/Suzaku-map/commit/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a)

The public Linux Alpha remains [0.12.0](../../releases/0.12.0.md).
This record covers local checks. GitHub Actions evaluates the pushed
commit separately.

## Before the version change

These experiments used development builds based on 0.12.5 / 74.
The records identify the particular builds and preserve failed attempts.

- [Pinyin and expanded suggestions](android-expanded-candidates.md) covers
  choosing a prefix, undoing a step and returning to the keys.
- [Hybrid suggestions](android-hybrid.md) distinguishes 37 live synthetic
  generations on Linux, replay in editors and a separate Redmi K50 trial.
  The phone ran an earlier build. Its provider use was not metered by the
  test. No phone or paid service was used to verify build 75.
- [Reading and resuming](reading-and-resuming.md) and
  [edits during another action](in-flight-edits.md) cover overlapping
  presses, focus changes, old replies and the visible text in a desktop
  candidate list.
- [Keyboard readback](keyboard-readback.md) covers dictation, accidental
  taps during a pull and clipping on the second line of a suggestion.
  [Composition changes](android-composition.md) separates a real restart
  from a controlled report of a changed spelling at the same caret.
- [LeseLang 0.5.2](leselang-052.md) compares both CLI builds with the
  previous and current Linux workers. The shared capability description
  cannot identify the executable.

## Source identity

The Cargo manifest and lockfile, Android Gradle project and two macOS
bundle templates changed in eight version fields. All five agree on
0.12.6. Android and macOS use build 75. The dependency entries in
Cargo.lock stayed the same.

## Build 75 checks

### LeseLang 0.5.2

The desktop and headless tools each passed 65 tests with the pinned
worker. A fresh offline worker build from the registered sources passed
the same 65 tests. Its interface checks covered four catalogs with
21 task descriptions and ten upstream nesting cases.

With both tools, the 20 results from the ten checked-in examples matched
the earlier comparison byte for byte. Nine private IBus protocol
groups ran without committing text or using the daily desktop session.

### Linux input

The first window check stopped before exercising the UI. The test
launcher and the project script used different temporary roots. The
script's isolated config path failed the temporary directory check.
With the script's usual `/tmp` root, all 26 window cases passed on
a virtual display. No assertion or time limit changed.

Both default IBus presentation and inline preedit passed the complete
native run. In each mode, the local HTTP fixture returned an error or
timed out for 20 English, 20 Chinese and 13 Japanese spellings. That
gives 106 fallback checks per mode. The separate custom shortcut, slow
settings and 14 offline pack workflows passed.

[GTK3](../../../scripts/test-linux-apps.sh) ran in both default and
synchronous modes. Each mode passed 24 input workflows, 38 candidate
list and caret checks, 47 bottom layout checks and 50 automatic layout
checks. The keyboard checks covered 49 ordinary, four keypad and seven
custom groups. Local model fixtures exercised edits during a delayed
reply, adoption, undo and a single insertion in English, Chinese and
Japanese.

The first Assistant run stopped at the missing JWM prerequisite. A
temporary copy of JWM 2.4.6 from a cached package matched the Ubuntu
package index. The complete follow-up run passed both GTK3 modes and
the Assistant handoff checks under Xvfb. Switching back restored the
caret. Escape left the document unchanged.

Two private editor processes verified the saved text after switching
focus. Further runs passed 47 stock popup, 21 application lifecycle
and 13 private bus startup and restart checks. All six mixed-language
batches passed in a GTK editor, covering 167 vocabulary workflows and
six additional sentence and selection checks.

### Rust

The full run passed 3,896 tests in 155 result groups including doctests.
It filtered out none and retained 43 explicit ignores. The name and
outcome of each test matched the final pre-bump run. The headless run
passed 1,139 tests with three explicit ignores across four groups.
These runs overlap. The desktop and headless profiles passed strict
all-target Clippy. Android Rust passed strict library Clippy in dev and
test profiles for ARM64, ARMv7, x86-64 and x86.

One local launcher used an invalid command name and exited with
status 127 before Cargo started. The corrected invocation built all
four Linux programs used in the private sessions.

### Android

[The device catalog](../../../scripts/android-emulator.py) grew from
267 to 394 cases. All previous names remain. Each complete run used a
fresh x86-64 emulator with the same Debug app and test APKs. The table
counts one result per case in each environment.

| Android | App language | Text size | Passed | Skipped |
| --- | --- | ---: | ---: | ---: |
| 10 | Emulator default | 100% | 394 | 0 |
| 10 | Emulator default | 200% | 394 | 0 |
| 15 | Simplified Chinese | 100% | 393 | 1 |
| 15 | Simplified Chinese | 200% | 393 | 1 |

The first Android 10 run at 200% stopped with exit status 143. The
last observation recorded case 167 starting. There was no final
test receipt or reported assertion failure. The cause remains open.
The table uses a complete run on a new guest with the same APKs,
assertions and time limit. No partial results were combined.

The system theme transition runs only on Android 10. It passed at both
sizes and accounts for the two Android 15 skips. The extra large-text
run on Android 10 repeated the 90 candidate, overlap, writeback and
writing cases selected by the change report. At 200%, ten cases passed
in short windows on each version, at 320 × 520 px on Android 10 and
1080 × 1260 px on Android 15. These repeat checks add no new cases to
the catalog.

Debug, Online and Preview each passed 257 JVM tests across 33 suites.
Android Lint reported the same existing warnings as the pre-bump builds.
Debug had 14, Online and Preview had 12 each. No variant had lint errors.
Gradle 9.5.1 still reports deprecated features ahead of Gradle 10.

The three app builds included ARM64 and x86-64 libraries. All 96 entries
in the emulator app matched the dual-ABI Debug build after decompression.
The additional entry was the ARM64 library. The two test APKs matched
byte for byte. Only the test APK included the shared typing fixture.
Signatures and permissions matched the earlier development builds.
Online and Debug declare Internet access. Preview omits it. Only Debug
ran in the emulators.

All three builds passed the 16 KiB ZIP and ELF alignment checks for
both architectures. Online and Preview included identical native code
for each architecture.

The first local comparison counted methods in one Kotlin file. The
expanded check matched all 36 bridge methods and 10 pairing methods
against each library's 46 exported JNI names. No app change was needed.

## Source checks

Rust formatting passed. The 27 supporting Python suites passed all
541 tests. The CI entry points for the five guarded suites also passed.
Those suites overlap the preceding count.

The [functional tensor](../../functional-tensor.json) covers 92 functions
and 109 associations. Its source digest includes the version fields.
The evidence entries retain the versions used in the earlier trials.
