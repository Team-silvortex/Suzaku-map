# Android expanded suggestions and Pinyin selection

28 December 2026 · Working tree based on `da2a849` (0.12.5). The
[typing guide](../../../android/typing.md) describes the new controls.
The published source commit predates this work.

## Try it

| Start | Action | Expected result |
| --- | --- | --- |
| Local Pinyin, `ni` | Pull down on the strip | The keys give way to a list with both pages. The draft and keyboard bounds stay put. |
| Second page, `ni` | Expand, then press Android Back | The second page and the original letters return. Reopen and pick **你** from the first page to insert it once. |
| Local Pinyin, `mingtianxiawuqu` | Pick **明天** | The same composing span now contains `明天xiawuqu`. The keys return. The first two choices are **下午去** and **下午**. |
| The same draft | Pick **下午**, then use Backspace twice | The draft goes from `明天下午qu` to `明天xiawuqu` to `mingtianxiawuqu`. No prefix was committed separately. |
| Local Pinyin, `mingtianxiawuq` | Accept a complete word, then finish the last syllable | The unfinished letters remain editable even when the original page contained only the spelling. |
| AI Pinyin, `mingtianxiawuqu` | Expand, choose **明天**, undo, expand again | One synthetic answer supplies three original choices and two selectable prefixes. The model request count stays at one. |
| AI Pinyin, a separate run | Hold Enter, choose **明天**, release Enter, then type `na` | The old press cannot commit. The next request contains only `xiawuquna`. The editor receives **明天下午去哪** on the new Enter. |
| AI English, `we can` | Choose the second continuation in the grid | The wheel shows **we can confirm the agenda.** The field retains `we can` until explicit approval. |
| AI Japanese, `ashita` | Drag through the grid | **明日**, **あした** and **明日の予定を確認します。** retain their order. The drag inserts nothing. |

## What was checked

The five `pinyinSteps` and six `candidateGrid` cases in
[SuzakuImeTest](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
ran against disposable debug editors. Five existing cases also checked
cancelled presses in both modes, room for paging in either hand, rotation
and page swipes. Each of the four final focused runs passed all 16 cases.
The API 29 emulator used a 320 dp English layout. The
API 35 emulator used a 1080 × 2400 display at 420 dpi with Chinese controls.
Both ran at 100% and 200% font size. The tests compare the grid rectangle to
the original key rectangle, verify page and field contents after dismissal,
and release a held tile after a source change, focus change or rotation.
The one-handed landscape check also measures the side controls. A separate
drag scrolls overflow rows before closing the grid with the spelling intact.

Model replies came from a deterministic test double. Counts above describe
calls to that double. No handheld device, live provider, API key or private
editor participated. This run does not measure model quality, billing,
latency or typing speed.

## Complete runs

The final four runs used fresh x86-64 emulators with the same application
and instrumentation packages. Each run retained the 267 cases from
[0.12.5](release-0.12.5.md) and added eleven. Each result was checked by
case name. The system day and night switch test runs only on Android 10.

| Android | App language | Font scale | Passed | Skipped |
| --- | --- | --- | --- | --- |
| 10 | English | 100% | 278 | 0 |
| 10 | English | 200% | 278 | 0 |
| 15 | English | 100% | 277 | 1 |
| 15 | Simplified Chinese | 200% | 277 | 1 |

The package digests identify the local development artifacts used in these
tests. The app still carries the base version number. The 0.12.5 source
release predates these local builds.

| Local artifact | SHA-256 |
| --- | --- |
| Debug app | `881b0793241a4c91cc649929535f1cbc199a60b6f954ab5b78947004abced569` |
| Instrumentation | `2ff473d897d948bb92dbe72d95517d3291ef63633fe13af08d9d33bb3d2138b8` |

Debug, Online and Preview each passed the same 226 JVM tests. Lint had
zero errors and the previous 14, 12 and 12 warnings respectively. Both
ARM64 and x86-64 libraries exported the 46 declared JNI methods. Package
signatures, permissions and 16 KiB alignment passed local checks. Only
the emulators executed the keyboard. Strict Clippy passed on Linux with
and without the full features and for the development and test profiles of
all four Android targets. The full Rust suite passed 3,880 tests across
155 groups with 43 existing ignores. The headless totals below overlap.

## Checking the remaining letters

A separate offline probe paired words from the built-in Simplified Chinese
dictionary. It ran the Rust functions directly, with the intended conversion
supplied. It checks where to cut a known answer. First-choice ranking was
outside the scope of this probe.

1. Keep word entries with two through four basic Han characters, one
   alphabetic reading syllable per character, in dictionary order. The
   development snapshot had 2,738 such entries.
2. Pair entry `i` with `(37 × i + 211) mod 2738`. For even indices, use
   uppercase letters. Join syllables with apostrophes, double spaces, or
   no separator. Omit the last variant when either entry requires separators.
3. For each prefix of length `n` returned by
   [the Pinyin segmenter](../../../src/languages/chinese/segments.rs),
   compare the remaining reading to the original syllables starting at
   index `n` and check that it is an exact suffix of the typed string.

All 8,213 inputs offered a boundary. All 9,928 cuts preserved the expected
tail. With an unfinished `q` appended, the local word lookup found at least
one complete prefix on every input. Another 41,065 forms with a leading
space or a trailing number, symbol or apostrophe yielded no cut.

## Failures retained during development

* At 320 dp the third Pinyin choice ran past the edge of the strip.
  The first group now shares a measured width budget while retaining the
  touch targets.
* With doubled Chinese text, **你** opened review. Vertical insets left less
  room than the rendered line required. The grid now uses the full tile
  height and checks glyph visibility before direct selection.
* The extra toolbar control could hide the start of the spelling. The
  preview now measures again when the text changes and can use two lines
  within the same height.
* A detached tile could remain pressed across rotation. Cancelling input
  now clears that state. A delayed release must still belong to the current
  grid, source and editor before it can act.
* Two existing tests failed in the first 278-case Android 10 run. Lifting a
  finger outside a local or AI choice opened the grid even when no movement
  event preceded the release. Both reproduced in isolation. A pull now
  needs a downward move. The tests check the old word stays visible after a
  cancelled tap and deliver the successful gesture through the whole dock.
* An additional touch check found that the expand icon in one-handed
  landscape had a 23 dp hit width. The narrow landscape layout now puts
  the action in a 48 dp slot on the suggestions row. The test checks the
  visible hit rectangle before opening the grid.
* One API 35 focused process and one API 29 full process exited with signal
  15 before returning test results. The source of the signal is unknown.
  Neither run contributed to the totals. The same debug and instrumentation
  APKs passed on fresh emulators at both font sizes.
* The first Linux headless run used a temporary directory long enough to
  exceed the Unix socket path limit. Eighteen cases failed. With a short
  private temporary path, the same four binaries passed 1,136 tests with
  three existing ignores. No socket timeout or assertion changed.

## Limits

The grid reads the existing local pages on demand. A partial native bridge
can expose only its current page. In AI mode the original model order and
request limit remain intact. At most two partial choices are derived from a
verified reading. Initials, corrected spellings and unverified endings do
not authorize a cut. New edits end the undo chain. Workspace, password
fields and direct input do not gain this Pinyin action.
