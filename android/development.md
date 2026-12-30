# Build and test the Android keyboard

[简体中文参考](../docs/zh-CN/android/development.md) · [Android start](README.md) · [Developer handbook](../docs/development/README.md) · [Dated checks](../docs/history/2026-12/android-trials.md)

Run Gradle from this directory. For a small change, start with
[one keyboard feature](#work-on-one-keyboard-feature). For editor ownership, see
[input boundaries](#input-boundaries) and [chat lifetime](#mobile-chat-lifetime).
Use an empty debug installation on a dedicated emulator for instrumentation.

## Build on Linux

Use JDK 17, Android SDK Platform 35, Build Tools 35.0.0, platform-tools and
NDK 28.0.13004108. Set `ANDROID_HOME` to the SDK directory and `JAVA_HOME`
to the JDK. The command-line tools also check `ANDROID_SDK_ROOT` and
`~/Android/Sdk`. Set `ANDROID_NDK_HOME` explicitly if several NDKs are installed.

For a fast build on an x86-64 emulator, start at the repository root.

```sh
export SUZAKU_ANDROID_ABIS=x86_64
rustup target add x86_64-linux-android
cargo android-doctor
cd android
./gradlew :app:testDebugUnitTest :app:assembleDebug :app:assembleDebugAndroidTest
```

The app is in `app/build/outputs/apk/debug/app-debug.apk`. To build for
an ARM64 phone, use `SUZAKU_ANDROID_ABIS=arm64-v8a` with the
`aarch64-linux-android` Rust target. A comma-separated list selects more
than one ABI. Unset the variable to include all four targets.

| Android ABI | Rust target |
| --- | --- |
| arm64-v8a | aarch64-linux-android |
| armeabi-v7a | armv7-linux-androideabi |
| x86 | i686-linux-android |
| x86_64 | x86_64-linux-android |

Gradle builds the JNI library for each variant under `app/build/generated`.
Debug and release builds have separate outputs. `:app:assembleRelease` uses
optimized Rust and produces an unsigned APK. A standalone
`cargo android-build-native` writes to `app/src/main/jniLibs` by default.
Gradle ignores that directory to avoid packaging stale libraries.

Gradle always asks Cargo to check the selected targets. [The Android branch of
the build script](../build.rs) has no generated inputs. A Kotlin or XML edit
can reuse the Rust library. Cargo still checks Rust modules and data embedded
by `include_*`. If a future build step reads an additional file, declare it as
a build script input and test changing that file in an incremental build.

### Check both trial variants

For a change to shared keyboard code, build the two trial apps and the
debug instrumentation pair from the same checkout. Install the ARM64
and x86-64 Rust targets first. Run this in `android/` with both targets
available. On a machine with the dependencies cached, add `--offline`.

```sh
SUZAKU_ANDROID_ABIS=arm64-v8a,x86_64 ./gradlew --max-workers=2 \
  :app:assembleDebug :app:assembleDebugAndroidTest :app:assembleOnline :app:assemblePreview \
  :app:testDebugUnitTest :app:testOnlineUnitTest :app:testPreviewUnitTest \
  :app:lintDebug :app:lintOnline :app:lintPreview
```

Check the reports under `app/build/test-results/` and `app/build/reports/`
by variant. The three JVM suites share tests. The instrumented suite runs
separately against Debug with synthetic editors and model fixtures.
Debug and Online both declare Internet access. Preview removes it from
its manifest. Gradle's `--offline` controls dependency resolution only.
None of these tasks installs an app.

## Check Android-specific Rust code

Run Clippy from the repository root with the Android target selected. The
test profile also checks test-only code for that target. Neither check
requires a device. For the x86-64 emulator on Linux with the SDK above,
point Cargo's native dependencies at the NDK toolchain.

```sh
ndk_bin="$ANDROID_HOME/ndk/28.0.13004108/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CC_x86_64_linux_android="$ndk_bin/x86_64-linux-android29-clang"
export AR_x86_64_linux_android="$ndk_bin/llvm-ar"
cargo clippy --locked --no-default-features --lib --target x86_64-linux-android -- -D warnings
cargo clippy --locked --no-default-features --lib --target x86_64-linux-android \
  --profile test -- -D warnings
```

## Validate with an isolated emulator

After the debug build above, run either profile from `android/`. The Linux
[test runner](../scripts/android-emulator.py) needs KVM and a locally
installed x86-64 system image. It never selects an existing device.

```sh
python3 -B ../scripts/android-emulator.py --api 35
python3 -B ../scripts/android-emulator.py --api 29 --night-mode
```

| API | SDK image | Display | Console port |
| --- | --- | --- | --- |
| 35 | `google_apis_playstore` | 1080 × 2400 at 420 dpi | 5584 |
| 29 | `google_apis` | 320 × 640 at 160 dpi | 5586 |

Run one at a time. Each invocation creates a fresh device under the project's
`target/`, checks the emulator name, hardware and API before making changes,
installs the two debug APKs and selects the test IME. The API 29 option places
Dark theme in the disposable Quick Settings panel and checks that the test
restores the original mode. Without that option the system theme test skips.
To cancel a run, send the runner a single `SIGTERM`. The command exits
with status 143 and runs the same guest and temporary directory cleanup
as a normal exit. The runner collects its child first and then allows
up to two seconds for ADB to remove that serial. It never disconnects
a device. A port already listed at startup, even offline, stops the run.
A forced kill (`SIGKILL`) can leave files behind. Check that the matching
guest has stopped before removing its directory. An interrupted run
never passes.

For an additional full pass with large text, append `--font-scale 2.0` to
either command. The other scales are `1.3` and `1.5`. The runner verifies
the scale on the disposable guest before installing the two APKs. The
default runs leave that setting alone. Keep the same tests and deadlines.
The runner checks the class, method and reported position for each pass.
A duplicate result cannot stand in for a missing one.

Allow space for the guest disk. A read-only clone can put a multi-gigabyte
overlay in `/tmp` even when `TMPDIR` points elsewhere. If Keystore reports a
disk I/O error, check the host's temporary filesystem and its user quota
before investigating individual credential tests.

To check just the launch and result handling, run
`python3 -B ../scripts/test-android-emulator.py` in `android/`. It uses
a fake SDK and mocked commands. See the [maintenance record](../docs/history/2026-12/project-maintenance.md#android)
for the results and limits of the full device runs.

### Work on one keyboard feature

From `android/`, ask for a first pass across your edits or for a single
feature by filename. The [planner](../scripts/android-checks.py) prints
commands without starting Gradle, adb or a device.

```sh
python3 -B ../scripts/android-checks.py --changed
python3 -B ../scripts/android-checks.py WritingReturn.kt
python3 -B ../scripts/android-checks.py ImeRestartCases.kt
python3 -B ../scripts/android-checks.py ime_voice_drawer.xml
python3 -B ../scripts/android-checks.py InlineDraft.kt app/src/main/res/layout/writing_workspace.xml
```

`--changed` reads local Git status under `android/app/src`. It includes
staged and unstaged edits and new files that Git does not ignore. If a
deletion, rename or conflict prevents a complete plan, review the affected
owners and run both full profiles. For a single feature use a unique name
or an exact path instead. Explicit filenames work without Git.

Review the owners, direct contracts and downstream checks. The plan takes
the union of specialized [declarations](../docs/functional-network.md#querying-and-maintenance)
for each file. A file with only the Android inventory, or a keyboard suite
with no narrower scenarios, calls for both full profiles. Missing or
ambiguous paths fail. When source hashes drift, the planner still shows the
last declared scope and exits with an error. Review the map before updating
it. The plan covers Android feedback only. Run the wider checks separately.

For example, `WritingTarget.kt` selects the Write and writeback checks
on both guests. The 320 dp guest runs at double font size to check the
space for **Check** and **Reinsert**. A focused run uses `--night-mode`
only with the system theme check on Android 10. Counts describe distinct
cases. A case can run on both guests.

Run [editor restarts](../docs/history/2026-12/android-composition.md#when-the-caret-stays-put-through-a-turn)
on both images. Android 10 leaves the letters alone on a new connection.
On Android 15, check that the same spelling can be edited again and a
changed range stays retired. The planner keeps `--group restart` on both
even when theme or writing checks share a run. Other groups include
their own restart scenarios. Keep both complete runs.

For a width change such as `SmartChoiceLayout.kt`, look for
`candidate` and `overlap` together on the 320 dp guest at double
text size. If a shared view also changes, the plan keeps the two
standard runs and [adds a focused narrow run](../docs/history/2026-12/android-composition.md#catching-a-broken-test-plan-before-a-guest-starts)
for the affected candidate and writing groups.

A tall phone at 200% can still miss a cut-off space bar in a short
window. For a [focused height check](../docs/history/2026-12/in-flight-edits.md#short-input-windows),
keep the same image, width and density. Only the temporary display's
height changes. Check the bottom row with numbers on, the typing level
after another edit, and the handwriting area after a language change.
When the keys return from Help, compare the caret line in screen
coordinates with the top of the keyboard. The field itself can report
that the line is visible while the keyboard covers it.

```sh
python3 -B ../scripts/android-emulator.py --api 29 --short-window --font-scale 2.0 \
  --focus commandsWithANumberRow --focus commandStripRetires --focus assistantCommandsAndHandwriting
python3 -B ../scripts/android-emulator.py --api 35 --short-window --app-locale zh-CN --font-scale 2.0 \
  --focus commandsWithANumberRow --focus commandStripRetires --focus assistantCommandsAndHandwriting
```

These extra displays are 320 × 520 and 1080 × 1260 pixels respectively.
Use `--focus` or `--group` with `--short-window`. Run both standard
profiles separately.

For changes to the strip or expanded list, check [accidental taps and
wrapped words](../docs/history/2026-12/keyboard-readback.md#pulling-on-a-word-without-opening-a-list)
in a single pass per guest. Check the list first. It currently selects
seven cases covering short and deliberate pulls, dictation and sentences
in three languages. After rebuilding both Debug APKs, run the guests
one at a time in the same shell. Inspect the second line in Japanese
and check that cancelling a mixed sentence keeps `ni`. The two full
standard runs are still required.

```sh
suzaku_review_suggestions() {
  python3 -B ../scripts/android-emulator.py --short-window --font-scale 2.0 \
    --focus aShortPullCannotChoose --focus browsingWordsDuringDictation \
    --focus pullingASingleModelWord --focus candidateGridKeepsShortPulls \
    --focus candidateGridKeepsJapaneseRank --focus candidateGridReviews "$@"
}
suzaku_review_suggestions --list
suzaku_review_suggestions --api 29 --save-frames
suzaku_review_suggestions --api 35 --app-locale zh-CN --save-frames
```

After moving a file or renaming a suite, run
`python3 -B ../scripts/test-functional-tensor.py`. The repository check
resolves the plans against JVM class names and Android test entries from
source, without an SDK. Gradle and the device still verify actual execution.

For a manual selection, `--list` reads Kotlin sources only and `--help`
shows the group names. Rebuild both APKs before starting a guest.

```sh
python3 -B ../scripts/android-emulator.py --list --group voice
./gradlew :app:testDebugUnitTest --tests '*SuzakuNativeCandidatesTest' --tests '*CandidateSizingTest'
SUZAKU_ANDROID_ABIS=x86_64 ./gradlew :app:assembleDebug :app:assembleDebugAndroidTest
python3 -B ../scripts/android-emulator.py --api 35 --group voice --font-scale 2.0
python3 -B ../scripts/android-emulator.py --api 29 --group appearance --night-mode
python3 -B ../scripts/android-emulator.py --api 35 --focus retiredToolButtons --repeat 3
python3 -B ../scripts/android-emulator.py --api 35 --app-locale zh-CN --font-scale 2.0 \
  --focus choosingLanguagesNeverMoves --focus slidingBackCancelsTheHide --save-frames
```

`--focus` matches part of a `Class#method` name without regard to case.
Combine it with other filters or groups to take their union. An empty match
fails. A focused run requires every selected case to pass. The system theme
case in `appearance` needs API 29 and `--night-mode`. For a timing issue,
`--repeat` starts a new instrumentation process on the same disposable guest
for each pass and stops on the first failure. Run the full profiles separately
before accepting a shared change. If adb disconnects or times out, the
runner can report the first failed case and the case still in progress.
It uses only known names from complete events. An interrupted run fails
even if Android already printed an apparent success.

For a layout review, use `--save-frames` with tests that call
[`captureKeyboard`](app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt).
The last command captures the initial row, a second candidate page, the
language menu and an unfinished hide gesture. The debug app draws its own
keyboard. It never takes a device screenshot. The runner checks the reported
dimensions and requested text scale, then keeps each pass under
`target/keyboard-frames-Suzaku*/pass-*/` with a `frames.txt` index.
No drawings, duplicate names or a failed pass stop the export. Omit the
flag for the ordinary test run. `--app-locale` sets only the debug app's
interface language (`en` or `zh-CN`) on API 35.

| Change | Start here | Focused groups |
| --- | --- | --- |
| Candidate fit, paging or a held choice | [Sizing rules](app/src/main/java/dev/suzaku/android/ime/CandidateSizing.kt) · [Row](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateRow.kt) | `candidate`, `continuation`, `overlap` |
| Expanded suggestions and partial Pinyin | [Grid cases](app/src/androidTest/java/dev/suzaku/android/ime/ImeCandidateGridCases.kt) · [Selection and undo](../docs/history/2026-12/android-expanded-candidates.md) | `candidategrid`, `candidate`, `overlap`, `smartsession` |
| Language, preview or workspace | [Compose bar](app/src/main/java/dev/suzaku/android/ime/SuzakuComposeBar.kt) · [Writing](app/src/main/java/dev/suzaku/android/ime/WritingPanel.kt) | `language`, `writing`, `assistant` |
| Buttons, handwriting or clipboard | [Toolbar](app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardToolbar.kt) · [Drawers](app/src/main/java/dev/suzaku/android/ime/SuzakuDrawerViews.kt) | `tool`, `clipboard` |
| Listening and transcript review | [Dictation](app/src/main/java/dev/suzaku/android/ime/SuzakuDictationPanel.kt) | `voice`, `assistant` |
| Hide, return or replace an editor | [Hidden draft](app/src/main/java/dev/suzaku/android/ime/SuzakuHiddenDraft.kt) · [Service](app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt) | `hide`, `bubble`, `restart`, `editor` |

When adding a keyboard scenario, put `internal fun ImeTestSession.example()`
in the relevant `Ime*Cases.kt` file, such as [ImeVoiceCases](app/src/androidTest/java/dev/suzaku/android/ime/ImeVoiceCases.kt).
Add `@Test fun example() = ime.example()` to [SuzakuImeTest](app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt).
This keeps existing AndroidJUnitRunner names usable. The runner checks both
lists and compares the selected names with the device result. Keep helpers
private to each file unless another feature uses them. Each test has its own
[editor session](app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt).
Use [finishTestWindows](app/src/androidTest/java/dev/suzaku/android/ime/TestActivityWindows.kt)
for extra windows at teardown, passing the child before its parent.
An activity can return from `finish()` while its window still has focus.
The helper waits for detachment and a new focused application window.
It checks window identity and focus without reading the next screen.
Keep deliberate actions such as pressing Back in the scenario itself.

For a field change, use `ImeTestSession.focus` to check the live IME
connection, package and field ID. A second app can use fields with
distinct actions (Done, Next, Search) and wait for the matching key.
Wait for window motion to finish before tapping fixed screen coordinates.
After a hide and return to the same layout, require matching key bounds
within the display. [The first reported coordinates](../docs/history/2026-12/android-iteration.md#screen-taps-after-returning-to-the-keyboard)
can still be off-screen after the animation ends.
Verify the receiving text, selection and composing range in the host.
An accepted click alone cannot establish delivery. Never replay a key
on another field.

Give every captured state a unique name **within one test process**.
Use a different prefix per branch of a shared helper, as in
[the two voice settings cases](app/src/androidTest/java/dev/suzaku/android/ime/ImeSettingsCases.kt).
Run both branches together with `--save-frames`. Testing each alone
cannot detect one case overwriting the other's image.

### Manual or focused runs

Use a disposable emulator. Set `ANDROID_SERIAL` to its serial before running
these commands in `android/`. They install the test packages and change
the emulator's selected keyboard.

```sh
adb -s "${ANDROID_SERIAL:?choose the test emulator}" install -r -t app/build/outputs/apk/debug/app-debug.apk
adb -s "$ANDROID_SERIAL" install -r -t app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
adb -s "$ANDROID_SERIAL" shell ime list -a -s
```

Wait for `dev.suzaku.android.ime/.SuzakuInputMethodService` to appear.
Registration can lag installation after a cold boot. Select Suzaku in
settings or run `cargo android-enable-ime` from the repository root with the
same serial exported. Use a phone-sized emulator in portrait (for example
360 × 640 dp) with rotation enabled and the software keyboard visible
when a field is focused. Return to the launcher before starting instrumentation
so a previous editor is no longer using the test IME. The tests temporarily
set English and full width, then restore the original language and width.

```sh
adb -s "$ANDROID_SERIAL" shell am instrument -w \
  -e class dev.suzaku.android.ime.SuzakuImeTest \
  dev.suzaku.android.ime.test/androidx.test.runner.AndroidJUnitRunner
```

The test opens private debug-only editors. It activates visible IME controls
and checks text and composing spans in the editors. It covers deletion to
empty, continuous English, switching from an unfinished spelling to Pinyin,
Japanese conversion, password and numeric fields. Other flows open the
app's Typing tab, switch hands and orientation, cancel a
backspace press, check screen reader actions and swipe at the edge of the
row. A separate window test pulls down on a word, reveals **你们** in the
expanded list and taps it. The keyboard height must stay the same throughout.
The [two-thumb fixture](app/src/androidTest/java/dev/suzaku/android/ime/TwoThumbStroke.kt)
routes overlapping contacts through the keyboard view in release order.
It checks both one-handed layouts and full width without waiting for a
render between keys. For a word and a letter, check both release orders.
After choosing **你好**, require an editable `h` at offset two, then type
`ao` and select **好**. A matching string alone can hide a lost composing
span. The app-completion fixture also counts calls and checks the selected
record ID. Separate [window checks](../docs/history/2026-12/android-ergonomics.md#screen-coordinates-and-moving-keys)
exercise the transition back from a hidden keyboard.

For [immediate corrections](../docs/history/2026-12/android-ergonomics.md#punctuation-and-immediate-corrections),
roll from punctuation to Space to H using two contacts. Also release
Backspace just before H over a letter, an emoji and a selection in each
direction. Repeat with two quick Backspaces over `x🌍`. Check the composing
span again after typing I. Run `individualLateBackspaceReportsCannotDetachTheFirstLetter`
to deliver both cursor updates separately after releasing H. A small
in-process editor can combine them and mask a split word. Also deliver
the first deletion while the second key is still down. In
[`backspaceBetweenTaps`](../docs/history/2026-12/android-ergonomics.md#two-fast-backspaces)
the first update must preserve the tap. A second cursor move before
release must cancel it, even if both moves have the same width.

In the editor restart test, a change to `inputType` may already have opened an interim
connection. Match the marker in `privateImeOptions` from the explicit
restart before pressing the keys. To repeat the Space and Enter gesture,
pass `-e lineBreakTrials 60` to `aPlainLineBreakAfterTheOtherThumbsSpaceStillFollowsReleaseOrder`
on the disposable guest. Each iteration must append one space and one
line break to the same editor.

Rotation checks also cover a nonempty prefix, moving the caret and a switch
to another editor containing the same letters at the same position.
Other flows check explicit corrections, English continuation across a space,
the position of a scrolled sentence and a held chip during a refresh.
The touch tests also overlap two letter presses, immediately delete a typo,
release a key after an editor switch or rotation and cancel handwriting.
Another test invokes a removed handwriting chip after clearing the strip
and again in another editor. Both actions must leave the new draft intact.
[Handwriting selection](../docs/history/2026-12/in-flight-edits.md#which-handwriting-choice-will-go-into-the-draft)
covers a press held across a changed choice in the assistant and a quick
tap at the edge of the scroller in the normal editor. A visible selection
and the word that reaches each draft are separate observations.
Wheel checks cover a Chinese choice, a Japanese draft invalidated by edits
and an English group on page two, including one-hand layout and rotation.
The smart wheel tests select a branch, extend it twice, go back, cancel
while waiting and deliver a late response. The single-ending test checks
the highlighted suffix on a draft longer than the request window.
The assistant tests cover a separate composition, a private editor switch,
voice transcript fixtures, handwriting, stale presses and typed commands.

Check [first use of AI typing](smart-mode.md#start-on-the-keyboard) with a
saved service and both tasks off. Starting with a test grant skips the
discovery problem. Check that the star is visible before typing, Back
preserves the keyboard, a replaced key invalidates the offer and the
approval applies only to typing. An existing spelling needs a tap after
activation. A fresh spelling can run after a pause. **Try AI** must leave
the local exercise intact and the new editor empty on first use.

For a compact layout check, use a 320 × 640 dp emulator with the font size
set to 130%. Check English and Simplified Chinese. Look for all three emoji
rows and both sticker choices without scrolling. Check **AI typing** and
**Chat**, then open chat and check the complete **Back** label. Android can wrap text outside a single-line
button without displaying an ellipsis.
Repeat the compact checks at 280 dp. Test 150% and 200% text at 320 dp
and 200% at 1080 × 2400 px with a density of 420 dpi. With the source
switch in view, enter `ni` in Local and verify the first word on each
page. The whole line must fit the visible scroll area. Check that a
short AI conversion also takes one tap. A clipped answer needs review.

At 280 dp and 130% text, replay `mingtianxiawuqu` in Hybrid. Check that
**明天** and **明天下午** both fit beside the reserved model slot. With
suggestions available, open **More** and tap **Show all suggestions**.
The expand action needs a full 48 dp target. The assistant and letter keys
must stay in place until the choices replace the keys. Check that the mode
button stays clickable. At 320 dp, check both ends of the strip. At 280 dp
the hand shortcut uses the source switch's space until the tools close.
Open **More** again
while typing `ni` in Local and press **h**. Check for `nih` and a fresh strip.

In the AI offer, inspect the last character of a long service address
and model name. Scroll down to the workspace disclosure. Both actions
must stay visible and stationary. Use the keyboard locale to check the
trigger description when the system language differs.
Before typing a letter, check all four rows down to the bottom edge
of the space bar. Open the gear and check the **Typing** tab. Run
`dev.suzaku.android.ime.KeyboardSettingsTest` for layout selection, typing
switches, guardian palettes, guided previews and stale confirmations. Check
voice followed by typing, a clarification without an Apply button, one review
for three changes and cancellation when an overlay takes focus.
In **Write**, enter a short phrase. Its first line should stay in view
through rotation and expanding or collapsing the preview.

Speech fixtures supply partial and final results without audio. The debug
image editor checks MIME negotiation, URI metadata and sticker decoding.
Compare the grid bounds with both insertion actions in screen coordinates.
Require no overlap and no movement of **Use text** after refusal. Switch
to a text-only editor and replay both retired controls before making a
fresh selection. Each of the 18 emoji needs an actual font glyph.
To check Android grants, also use a separate app which accepts PNG. Verify
that selecting a sticker alone does nothing. After **Use sticker**, the
editor should be able to request temporary read access to exactly one URI
and release it. When the editor declines, the text option should remain.
For clipboard checks, use the debug app's `sampleClipboard` reader. It
owns empty and unavailable responses too. Keep the device clipboard out
of these tests. Hold Paste, refresh from a second finger and release the
old press. Then replace the sample between preview and tap, keeping the
first 80 characters identical. Require a visible warning, unchanged
spelling and a second explicit gesture. A marked item must never appear
in the preview. Verify the action row without scrolling at large text.

On a disposable English Android 10 emulator only, put **Dark theme** on the
first page of Quick Settings. Add `-e toggleNightMode 1` to exercise the
tile and restore the starting theme.
Omit the class filter to include JNI ticket, encrypted credential and QR tests.
They require an empty test application with no real credential.
Add `-e capture 1` before `-e class` to render just the test keyboard to
`files/portrait-left.png` and `files/landscape-right.png` inside the debug app.

For a first-use check, run the same instrumentation command with
`#keyboardStartupAndBurst` appended to the test class name. Run it on its
own on an already booted emulator. Each invocation starts a new app process.
`editorReadyMs` measures test activity launch through discovery of the empty
suggestion strip. The test counts panel views and reports elapsed and main
thread CPU time for the first key and the next ten clicks. The burst includes
the last queued preview update. The test checks the preview and the editor's
composing span. These values exclude physical touch delivery and display
latency and have no fixed pass threshold.

For a warm comparison run
`#sentenceCapsUsesTheEditorsInitialModeAndKeepsTheFirstTwoLetters` with
`-e capsTrials 12`. Each trial alternates two freshly focused empty
editors, one plain and one requesting sentence capitals. Only the two
key activations are timed. The editor must contain the expected case
and composing span at the end of every pair. The output reports elapsed
and main-thread CPU microseconds. Omit the option for the regular suite.

## Input boundaries

The [shared offline session](../src/ime/offline.rs) owns spelling, ranking,
page-local selection and short continuations. It accepts a language and an
explicit correction mode. The Android bridge uses `for_touch_keyboard`
for English QWERTY corrections and [Pinyin transpositions](../src/languages/chinese/whole.rs).
Only a literal-only page in an ordinary composing field can gain a Pinyin
alternative. Check 5–32 lowercase letters against complete, aligned
multi-syllable readings. Skip required separators, homophones and multiple
matching swaps. The original spelling stays first. Conversion-only fields
bypass this step, and the AI rail never includes a local correction.
The [pack preview](../src/bin/suzaku_tool/pack.rs) uses the same session
without corrections and reads all pages.

The [strip](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidates.kt)
can show the ending of the second choice if it extends a multiword draft
at a word boundary. Keep the full native label and slot. The
[view](app/src/main/java/dev/suzaku/android/ime/SuzakuLabelSizing.kt)
measures both labels before abbreviating. A clipped tap opens review.
Test with `aSharedEnglishOpeningRevealsTheEndingBeforeReview` at both
regular and large text sizes.

The [offline editor](../src/ime/editor.rs) accepts the same events as the
desktop host. Activate it before sending edits. Repeating activation keeps
the current page. Deactivate before handing it to another field. A commit
prepares one chunk. Collect it once before another edit, clear, language
change or deactivation. The service owns delivery and checks the original
[field and connection](app/src/main/java/dev/suzaku/android/ime/SuzakuEditorCallbacks.kt)
before a fallback write. Leaving the voice drawer invalidates late results.

The two Home shortcuts share an opt-in editor. A request names that
editor instance and one tool. The service consumes it once, on the first
input view or in the already open field. The request carries no text.
The dedicated [dictation exercise](assistant.md#dictate-a-sentence) waits
for a tap before listening. The keyboard microphone in an eligible
editor can start one turn on the original tap. A final transcript is
a preview. Inserting it replaces only the composing span with its
literal spelling plus the spoken words. The assistant uses its own
message buffer instead. A cursor move, cancellation, or new editor
invalidates the old turn. See the [handset and emulator checks](../docs/history/2026-12/android-voice-entry.md).

The [Android adapter](../src/platform/android_jni_bridge/session.rs) maps the
exact `en`, `zh` and `ja` codes and encodes off-page selection as `-1`
in the paged format and `0` in the legacy format. The JNI dependency is
limited to Android builds and tests.

The [candidate state](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidates.kt)
separates a tap from a page turn. Browsing keeps the current selection.
The editor checks the language, spelling, page, slot and full text together
before preparing a tapped candidate. Numbers and shortened labels stay in the
view. An edit cancels a held press even if the next frame looks identical.
The horizontal scroll position can follow a surviving suggestion independently.
The [native page adapter](app/src/main/java/dev/suzaku/android/ime/SuzakuNativeCandidates.kt)
prepares a commit and takes its output once. A rejection ends the attempt.
Only a missing `nativeCommitCandidate` entry point enables the legacy
select and commit calls, with a fresh comparison of the full page.
The [JVM tests](app/src/test/java/dev/suzaku/android/ime/SuzakuNativeCandidatesTest.kt)
exercise both interfaces without loading the shared library. Use the
emulator for actual JNI calls and delivery to the editor.

### What survives a keyboard rebuild

An editor connection, a draft and a set of Android views have different
lifetimes. Rotation can replace all the views while the same spelling
remains underlined. A field change can reuse those views with a different
destination. Check both boundaries before acting.

| Owner | What it keeps | What a callback may do |
| --- | --- | --- |
| [Input service](app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt) | Field generation, current connection, editor policy and the active typing surface | Confirm the destination, apply edits and decide whether a tool may start |
| [Draft field](app/src/main/java/dev/suzaku/android/ime/SuzakuDraftField.kt) | Live binding identity, app, field ID, input type and IME options | Reject an unrelated restart before asking for the old spelling. Each surface still checks its own caret and draft |
| [Inline draft](app/src/main/java/dev/suzaku/android/ime/InlineDraft.kt) | Common key handling for Write and the assistant | Redraw or request a keyboard switch. Enter finishes a segment. Only multiline Write adds a line break |
| [Return from Write](app/src/main/java/dev/suzaku/android/ime/WritingReturn.kt) | A language pair or an edited draft and its matching answer | Reuse only the language for a new spelling when the user just changed languages |
| [Candidate row](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateRow.kt) | Visible page, scrolling, pressed chips and app suggestion labels | Return an intent for that page. The service resolves the app's original completion |
| [Candidate grid](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateGrid.kt) | A scrollable view of the current [choices](app/src/main/java/dev/suzaku/android/ime/ExpandedChoice.kt) in the keyboard rectangle | Opening reads both pages without changing the selected page. On a tap the service checks the editor and source again before resolving the original slot |
| [Pinyin steps](app/src/main/java/dev/suzaku/android/ime/PinyinParts.kt) | The [verified reading](../src/languages/chinese/segments.rs), accepted prefix and previous spelling | Replace the same composing span once. A step has no native slot. Selection and immediate undo can reuse the same model reply |
| [Native candidates](app/src/main/java/dev/suzaku/android/ime/SuzakuNativeCandidates.kt) | Availability of the paged and checked-commit interfaces | Compare pages, prepare a local candidate and take its text once. A rejected tap ends here |
| [Toolbar](app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardToolbar.kt) and [compose bar](app/src/main/java/dev/suzaku/android/ime/SuzakuComposeBar.kt) | Buttons and the row replaced by the current language picker | Forward an action from the current dock or restore its original row |
| [Drawers](app/src/main/java/dev/suzaku/android/ime/SuzakuDrawerViews.kt) | Controls inflated on demand, with separate [speech](app/src/main/java/dev/suzaku/android/ime/SuzakuDictationPanel.kt), [ink](app/src/main/java/dev/suzaku/android/ime/SuzakuHandwritingPanel.kt) and [clipboard](app/src/main/java/dev/suzaku/android/ime/SuzakuClipboardPanel.kt) state | Update their own preview and ask the service to apply a current choice |

The service binds the assistant panel to one connection, editor generation,
original page and return preview. A settings lookup or answer can update
only its original conversation. Closing that conversation retires the whole
binding before cancelling its work.

Change one tool in its own layout under [res/layout](app/src/main/res/layout).
The [shared shell](app/src/main/res/layout/ime_auxiliary_drawers.xml) only
positions and scrolls the active tool. The first visit constructs its views.
Cleanup must check for an already loaded panel. A new field can reuse views
but must clear the old speech, ink, paste preview and sticker actions.
Run `--focus aToolLoadsOnly` and the affected group after changing a binding.

Keep measurements and text budgets in [plain Kotlin](app/src/main/java/dev/suzaku/android/ime/CandidateSizing.kt).
Verify the actual label, hit area and accessibility node in a [focused emulator
group](#work-on-one-keyboard-feature). When a
callback outlives its view, add a test that delivers it after replacement
and checks both the editor and the new keyboard.

The candidate row owns one passive status label. Keep it separate from
the selectable chips. A direct choice requires a readable line at activation
even when no pointer event preceded the click. For a compact layout, check
`--group candidate --group overlap --font-scale 2.0` together. The
[measurement record](../docs/history/2026-12/android-iteration.md#candidate-width-and-activation)
includes a long sentence that stays anchored as the user types.

### View and editor ownership

- [The service](app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt)
  coordinates the active field, page and connection. A view cannot commit on its own.
  For a field with `TYPE_TEXT_FLAG_AUTO_COMPLETE`, hold an app suggestion and
  type with the other thumb or move the caret. Publish two new records with
  the same label and different IDs. Only a tap on the current record may
  reach `commitCompletion`. Changing key layouts alone keeps that record.
- [Keyboard handoff](app/src/main/java/dev/suzaku/android/ime/SuzakuImeHandoff.kt)
  uses Android's picker if the system declines the previous keyboard.
  Cancel the picker with page two or a fixture reply visible. Compare
  the original editor with a second one containing the same letters.
  Also check the [separate-keyboard trial](../docs/history/2026-12/android-ergonomics.md#returning-to-another-keyboard)
  before claiming a direct return on a device.
- [Key rows](app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardRows.kt)
  own reusable buttons and repeat callbacks. A press belongs to the active dock.
  A detached key cannot take over a held Backspace or capture a new Enter choice.
  A touch cannot trigger Send until the new key face has drawn. Check a double
  tap in one frame, then a fresh tap in the next. Try holding Send while the
  other thumb types or deletes, both before and after the editor replies.
  Keep ordinary line breaks in release order. When testing repeat, move the
  caret before and after deleting a supplementary character.
  Press Shift before a letter, then swap the two release orders. Check that
  only that letter changes case and that rolling off Shift cancels the
  modifier. Hold across two letters and repeat with Caps Lock on.
- [Dismissal](app/src/main/java/dev/suzaku/android/ime/SuzakuDismissSwipe.kt)
  starts on a letter and ends on release. Reverse direction, use a second
  finger or start on the candidate row to check cancellation. Test the
  [hidden spelling](app/src/main/java/dev/suzaku/android/ime/SuzakuHiddenDraft.kt)
  with a real composing span, a refused anchor request and two editors with
  identical letters. Only a confirmed span may reopen the original page.
  On the disposable emulator, also route a stroke through both windows.
  Type `ni`, turn the page, swipe from S to J, tap the same field, then
  complete `nihao` and check for a single conversion. Use `-e routeTrials 12`
  to repeat `windowTouchesCanHideTapTheFieldAndContinueTheSecondPage` in one
  session. Between rounds the test taps Backspace twice and restarts the
  input connection. Add `-e routeEditor continuous` for the same sequence
  without a restart. Fixed screen coordinates wait for the window animation to end.
  `rapidContinuationOnTheRestoredKeyboardNeedsNoAnimationDelay` dispatches
  three letters in a single UI turn using coordinates local to the dock.
  Compare both paths in the [touch checks](../docs/history/2026-12/android-ergonomics.md).
- [Candidate chips](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateChips.kt)
  bind labels, separators, hints and accessibility descriptions. A tap resolves
  through the current strip and page, even when the keyboard reuses a view.
  [Touch visibility](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateTouch.kt)
  checks both edges of the press. Clip a label or a parent, then compare with
  a fully visible word. Include centered, horizontally scrolling labels.
  For an app offering `CompletionInfo`, hold an item while the other thumb
  types or the caret moves. Also publish a new item from `afterTextChanged`
  before the editor reports the new caret. The old press must do nothing
  and a fresh tap must choose the app's new record exactly once.

## Smart completion and settings

[Editor policy](app/src/main/java/dev/suzaku/android/ime/SuzakuEditorPolicy.kt)
distinguishes direct input, local conversion and ordinary suggestions.
[SmartCompletions](app/src/main/java/dev/suzaku/android/ime/SmartCompletions.kt)
checks the active spelling and schedules predictions. [SmartRequests](app/src/main/java/dev/suzaku/android/ime/SmartRequests.kt)
persists the source choice separately from service permissions. The
[candidate strip](app/src/main/java/dev/suzaku/android/ime/SmartCandidateRail.kt)
presents model results. [Short choices](app/src/main/java/dev/suzaku/android/ime/SmartChoiceLayout.kt)
and [continuation rounds](app/src/main/java/dev/suzaku/android/ime/SmartRounds.kt)
share the same ordering. Test a result arriving between Enter down and up,
a source change while waiting, and a field change with a wheel open.

[HybridCandidates](app/src/main/java/dev/suzaku/android/ime/HybridCandidates.kt)
places the first model answer beside the local page for the same field,
language, spelling and confirmed prefix. The grid keeps each original slot
or editable step. The keyboard defers the visual change during a touch
but invalidates stale work immediately. Enter retains the choice seen at
press time. Run the [hybrid replays](app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridCases.kt)
with `--focus hybrid` and check [settings](app/src/androidTest/java/dev/suzaku/android/ime/ByokFlowTest.kt)
without a live service.

[The hybrid lead checks](app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridLeadCases.kt)
also run on their own with `--group hybridlead`. Compare a complete and
a shortened label for the same conversion. Check the group count, then
narrow the first lane while browsing. Returning to the start must restore
a missing full word without moving the list during the gesture. The test
changes a view width in place. It does not rotate a device.

For [partial words, Stop and overlapping taps](../docs/history/2026-12/android-hybrid.md#keeping-a-partial-choice-when-the-keyboard-changes),
include the cases shared with Local and AI only. Run once without drawing
capture. Drawing a view for inspection can hide a stale button between frames.

```sh
python3 -B ../scripts/android-emulator.py --api 29 --focus hybrid \
  --focus pinyinHandoff --focus aiStop --focus releasingAnOldWord
```

[KeyboardChange](app/src/main/java/dev/suzaku/android/ime/KeyboardChange.kt)
checks a settings group before preparing its preview. A duplicate slot
or an invalid value rejects the group. Recheck the local preferences revision
before applying. The [LeseLang keyboard target](../docs/development/leselang-integration.md#operation-catalog-and-targets)
exercises proposals in isolation. To test persistence, use the Android owner.

## Mobile chat lifetime

The [keyboard chat](app/src/main/java/dev/suzaku/android/ime/SuzakuChat.kt)
has its own spelling session and message. The offline keyboard can prepare
a local command. In the online trial, **Send** starts a chat request.
An opted-in **Ask** gesture can also start one after a final transcript.
The [mobile adapter](../src/assistant/mobile.rs) restricts proposal types
and validates arguments using the shared operation registry. These are the
ownership rules for a single turn.

| Boundary | Owner and check |
| --- | --- |
| Logical validity | The active chat, request ID and consent epoch must still match. A message edit, Stop or a changed grant retires the result. |
| Physical execution | [AssistantFlight](app/src/main/java/dev/suzaku/android/ime/AssistantFlight.kt) allows one request. Its 30-second deadline covers local preparation and dispatch. Late completion cannot undo a timeout. |
| Resource release | [AssistantAccess](app/src/main/java/dev/suzaku/android/ime/AssistantAccess.kt) keeps the worker slot busy until completion. The native bridge retires the matching ticket. Closing a drawer never joins a worker. |
| Result adoption | A response can only populate a review. Applying a proposed edit checks the original draft and page again. No reply can submit a form. |
| External effect | A stopped or timed-out request may still reach the provider and incur a charge. No automatic retry follows. |
| Input owner | The current editor generation, connection and chat instance gate UI callbacks. Protected fields hide the entry. Setup opens a separate empty practice editor on request. |

[Clock tests](app/src/test/java/dev/suzaku/android/ime/AssistantFlightTest.kt)
cover late and duplicate completions. [Device tests](app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
exercise editor changes, canceled gestures, theme changes and explicit review.
These checks do not establish a provider's behavior after cancellation.
