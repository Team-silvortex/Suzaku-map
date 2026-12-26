# Build and test the Android keyboard

[简体中文参考](../docs/zh-CN/android/development.md) · [Android start](README.md) · [Developer handbook](../docs/development/README.md) · [Dated checks](../docs/history/2026-12/android-trials.md)

Run Gradle from this directory. For code ownership, see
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
Closing the test process normally removes its temporary device and data.

Allow space for the guest disk. A read-only clone can put a multi-gigabyte
overlay in `/tmp` even when `TMPDIR` points elsewhere. If Keystore reports a
disk I/O error, check the host's temporary filesystem and its user quota
before investigating individual credential tests.

To check just the launch and result handling, run
`python3 -B ../scripts/test-android-emulator.py` in `android/`. It uses
a fake SDK and mocked commands. See the [maintenance record](../docs/history/2026-12/project-maintenance.md#android)
for the results and limits of the full device runs.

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
backspace press, page by button and swipe, edit the draft and choose a Pinyin candidate from page two.
Rotation checks also cover a nonempty prefix, moving the caret and a switch
to another editor containing the same letters at the same position.
Other flows check explicit corrections, English continuation across a space,
the position of a scrolled sentence and a held chip during a refresh.
The touch tests also overlap two letter presses, immediately delete a typo,
release a key after an editor switch or rotation and cancel handwriting.
Another test invokes a removed handwriting chip after clearing the strip
and again in another editor. Both actions must leave the new draft intact.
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
To check Android grants, also use a separate app which accepts PNG. Verify
that selecting a sticker alone does nothing. After **Use sticker**, the
editor should be able to request temporary read access to exactly one URI
and release it. When the editor declines, the text option should remain.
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

## Input boundaries

The [shared offline session](../src/ime/offline.rs) owns spelling, ranking,
page-local selection and short continuations. It accepts a language and an
explicit correction mode. The keyboard opts into English QWERTY corrections.
The [pack preview](../src/bin/suzaku_tool/pack.rs) uses the same session
without corrections and reads all pages.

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

The [candidate strip](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidates.kt)
separates a tap from a page turn. Browsing keeps the current selection.
The editor checks the language, spelling, page, slot and full text together
before preparing a tapped candidate. Numbers and shortened labels stay in the
view. An edit cancels a held press even if the next frame looks identical.
The horizontal scroll position can follow a surviving suggestion independently.
Older libraries without `nativeCommitCandidate` use the legacy select and
commit calls after the service rechecks the live page.

### View and editor ownership

- [The service](app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt)
  coordinates the active field, page and connection. A view cannot commit on its own.
- [Key rows](app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardRows.kt)
  own reusable buttons and repeat callbacks. A press belongs to the active dock.
  A detached key cannot take over a held Backspace or capture a new Enter choice.
- [Candidate chips](app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateChips.kt)
  bind labels, separators, hints and accessibility descriptions. A tap resolves
  through the current strip and page, even when the keyboard reuses a view.

## Smart completion and settings

[Editor policy](app/src/main/java/dev/suzaku/android/ime/SuzakuEditorPolicy.kt)
distinguishes direct input, local conversion and ordinary suggestions.
[SmartCompletions](app/src/main/java/dev/suzaku/android/ime/SmartCompletions.kt)
checks the active spelling and schedules predictions. [SmartRequests](app/src/main/java/dev/suzaku/android/ime/SmartRequests.kt)
persists the source choice separately from service permissions. The
[candidate strip](app/src/main/java/dev/suzaku/android/ime/SmartCandidateRail.kt)
presents a single source. [Short choices](app/src/main/java/dev/suzaku/android/ime/SmartChoiceLayout.kt)
and [continuation rounds](app/src/main/java/dev/suzaku/android/ime/SmartRounds.kt)
share the same ordering. Test a result arriving between Enter down and up,
a source change while waiting, and a field change with a wheel open.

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
