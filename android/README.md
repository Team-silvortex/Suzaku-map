# Suzaku for Android

An experimental system keyboard for Android 10 and newer. The app includes
an Android input method service, a setup screen and the same Rust offline
word and sentence engine used by the desktop project. Linux remains the
release platform.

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

## Try the keyboard

Open **Suzaku IME**, follow the link to Android's input method settings,
enable Suzaku, then select it from the system keyboard picker. Return to an
ordinary text field. The keyboard opens expanded. The arrow folds it into
the Suzaku button. The globe switches system keyboards. On small phones
the four-square icon opens the tools. Tap the keyboard icon to return.

| Action | Expected result |
| --- | --- |
| Type `hel` and tap **hello** | The suggestion replaces the spelling once. |
| After choosing **hello**, type a space and `w` | **world** follows the spelling. Tap it to complete **hello world**. |
| Type `Hlelo` | Tap **Hello** to correct it, or press Enter to keep **Hlelo**. |
| Type `nihao` and tap **EN** | The spelling stays in place. **中** selects Pinyin. Tap **你好** to convert. |
| Tap **中**, then type `sumimasen` | **日** selects Romaji. Choose **すみません** or a longer suggestion. |
| Tap **日** | Return to English. Android remembers the selected language. |
| Type a phrase with spaces | Spaces stay in the draft. Scroll horizontally to read long suggestions. |
| In Pinyin, type `ni` and tap the right arrow next to **1/2** | The second page starts with **你们**. Tap it to replace `ni` once. |
| Tap the width icon beside the fold arrow | Cycle through full width, left hand and right hand. The setting survives switching fields. |
| In a one-handed layout with room beside the keys | Use the two side buttons to switch hands or restore full width in one tap. |
| Press Enter with a draft | Accept the spelling. Press again for the editor's action, such as Send. |
| Delete the final draft character | The composition disappears from the app and keyboard. |

Each page shows up to six local suggestions. Scroll to an edge, then
swipe outward again to change pages. Arrows give the same control without
a gesture. Browsing leaves the spelling untouched. If speech or handwriting
returns the same draft again, the current page stays open. Editing the text
or switching languages returns to page one. The arrows disappear for a single page.

As you add or delete a letter, the first two positions follow the engine's
best matches. Other suggestions that still fit on the first page keep their
slots where possible. When you scroll to read a sentence, the strip anchors
the most visible surviving suggestion. A pending tap is cancelled if the
strip changes underneath it.

### Local suggestions while typing

An explicit tap can guide the next spelling in the same field. English
requires a space after the choice. Pinyin and Romaji use the next conversion
directly. Try **请问** followed by `xianzai` for **现在方便吗？**, or **日本語**
followed by `wo` for **を勉強しています。** Only the new part is inserted.
The keyboard uses one short choice in memory. It discards the link on a
field change, cursor move, language switch or deletion of the whole draft.
It never reads the app's surrounding text for these suggestions.

English can offer a single spelling correction when the ordinary list
has only the typed text. It checks adjacent letter swaps, nearby keys
and repeated letters. Valid words, unfinished dictionary prefixes and
ambiguous nearby-key matches keep their ordinary behavior. Corrections
require a tap. They never change the spelling on Space or Enter.

### Layout and editor boundaries

On short screens, the tools move up next to the draft. The app stays in
view. Rotating with the same editor connection keeps the draft and page.
If the app replaces the editor, the keyboard starts a new session. In very
narrow windows the one-handed layout uses the available width. Pressed keys
light up even when **Haptic feedback** is off. Vibration also depends on the
device and system preferences.

Release a key slightly outside its edge and it still registers. Sliding farther
away cancels that press, even if your thumb moves back. With two thumbs, the
keys take effect in release order. Holding Backspace starts repeat deletion.
Switching editors or rotating cancels held keys, including a pending repeat.
Cancelling a handwriting stroke discards only the unfinished line.

Each letter and deletion updates the editor and offline engine immediately.
If the previous suggestions still await layout, the next UI turn displays
the newest result. The keyboard ignores taps on outdated suggestions and
page controls during that interval. Leaving the field cancels the update.

The initial keyboard leaves the tools drawer unbuilt until you open a tool.
Opening Settings does not initialize speech recognition. In a field with
suggestions, one background worker prepares the selected language's offline
indexes using fixed samples. It never receives editor text. The first key
can still wait if it arrives while an index is being built. Password and
direct input fields skip this preparation.

Passwords, numbers, email addresses, URLs and fields that disable suggestions
use direct input. Apps may provide their own completions. Switching editors
discards the keyboard's previous composition and pending results. The keyboard
does not move drafts between apps.

The Android typing path runs locally. It does not load a desktop model
configuration, store candidate preferences or require an account. The optional
clipboard drawer reads the current clip when opened. Voice input is a separate
experiment using the device's speech service, which may use the network.
Speech, handwriting and physical keyboards have separate acceptance requirements.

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
when a field is focused. The tests temporarily set English and full width,
then restore the original language and width.

```sh
adb -s "$ANDROID_SERIAL" shell am instrument -w \
  -e class dev.suzaku.android.ime.SuzakuImeTest \
  dev.suzaku.android.ime.test/androidx.test.runner.AndroidJUnitRunner
```

The test opens private debug-only editors. It activates visible IME controls
and checks text and composing spans in the editors. It covers deletion to
empty, continuous English, switching from an unfinished spelling to Pinyin,
Japanese conversion, password and numeric fields. A second flow opens and
closes the settings drawer, switches hands and orientation, cancels a
backspace press, pages by button and swipe, edits the draft and chooses a Pinyin candidate from page two.
Other flows check explicit corrections, English continuation across a space,
the position of a scrolled sentence and a held chip during a refresh.
The touch tests also overlap two letter presses, immediately delete a typo,
release a key after an editor switch or rotation and cancel handwriting.
Another test invokes a removed handwriting chip after clearing the strip
and again in another editor. Both actions must leave the new draft intact.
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

The [shared event tests](../tests/editor_lifecycle.rs) also exercise desktop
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
