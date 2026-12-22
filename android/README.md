# suzaku-map for Android

An experimental system keyboard for Android 10 and newer. The app includes
an Android input method service, a setup screen and the same Rust offline
word and sentence engine used by the desktop project. Linux remains the
release platform.

## Personal preview and model credentials

Install **suzaku-map** for the normal trial. The optional offline build
can coexist with it. Each has its own keyboard, local settings and Android
Keystore record. Credentials and consent stay separate.

| App | Gradle task | Application ID suffix | Internet permission |
| --- | --- | --- | --- |
| suzaku-map | `:app:assembleOnline` | `.online` | Present for opt-in assistant messages |
| suzaku-map · Offline | `:app:assemblePreview` | `.preview` | Absent |

From this directory run
`SUZAKU_ANDROID_ABIS=arm64-v8a,x86_64 ./gradlew :app:assembleOnline`.
Find the APK in `app/build/outputs/apk/online/`. For a second, offline APK,
run the preview task and look in `app/build/outputs/apk/preview/`.
Both use the source version and a local development certificate and exclude
debugging and test editors. Keep that certificate for updates. These are
personal trials. Do not present them as store releases.

Keep another keyboard enabled while testing. Open suzaku-map, enable it
in Android's keyboard settings, select it, then try the unsaved practice
field. Tap the language key to swap the last two languages. Hold it to
choose **EN**, **中** or **日**. Changing languages preserves the spelling
and cancels held keys, including a repeating Backspace. The assistant
keeps a separate language pair while it is open.

Open **Model API credential** to save, replace or delete a single local
entry. Enter a complete HTTPS generation URL and use a trusted keyboard.
The token is never redisplayed. A key held by
[Android Keystore](https://developer.android.com/privacy-and-security/keystore)
protects the encrypted URL, origin and token. The record and sharing history
are in the private no-backup directory. Access requires an unlocked phone.
Saving or importing a token never turns on chat. Replacing or deleting
the credential turns chat off. Check the [privacy guide](../docs/privacy.md#model-credentials-and-offline-transfer)
before using voice recognition or a provider.

[Offline pairing](../docs/model-providers.md#offline-pairing) needs no account
or public relay. Camera permission is requested only to scan. Compare both
screens and accept the warnings in person. Leaving the pairing screen or
rotating cancels the exchange. Share only credentials authorized for
distribution. A trusted recipient receives a usable copy that cannot be
recalled by deleting the sender's local record.

## Switching keyboards and moving the bubble

Tap the globe to return to the previous keyboard. Hold it for Android's
keyboard picker. **Previous keyboard** on the home screen does the same
as a tap. Use **Keyboard details** to check the build and local engine.

The two settings under **Keyboard shortcuts** work independently.

- **One-tap activation** is optional on Android 11 and later. Turn on the
  **suzaku-map · Quick switch** service in Accessibility settings. Leave
  its separate **shortcut** off. That shortcut adds a second, system-owned
  button. If you see two buttons, turn off just the system shortcut.
  **Activate suzaku-map** selects this keyboard only after you tap it.
  Without the service, use **Choose keyboard**.
- **Floating switcher** needs permission to display over other apps.
  Drag the bubble to move it. Tap it to switch keyboards, open setup or
  turn the bubble off. It runs until stopped by you or Android. After an
  update or restart, turn it on again if needed.

Folding the keyboard works without either permission. The folded keyboard
takes over from the floating switcher until you expand or hide it. Tap to
expand. Dragging never applies a suggestion. The switcher also hides on
the lock screen and during credential management and pairing.

While you type in suzaku-map, the floating button stays above the keys
and the continuation wheel. On a short landscape screen it steps aside
if less than 48 dp is available. Closing the wheel or hiding the keyboard
lets it return to your saved position. This adjustment uses only the
height of suzaku-map's own keyboard.

Try moving the caret between the letters in `ni` before changing keyboards.
The switcher leaves the editor in charge of its text and selection. Android
may finish a composing span when the input connection changes. The keyboard
never replays the old draft into a new connection. If the previous keyboard
is no longer available, choose one from Android's picker.

## Keyboard themes

Choose a guardian under **Keyboard theme** in the setup screen or in
the keyboard's settings drawer. The four marks on the selector, the
assistant button and the collapsed keyboard follow the chosen skin.
The launcher keeps the Suzaku bird so you can still find the app.
The [asset generator](../examples/guardian_assets.rs) exports both sizes
from the same [guardian vectors](../src/ime/gpu/guardians.rs) as the desktop.

Turn on **Follow system light and dark modes** for two independent choices.
The default pair is Suzaku for light mode and Xuanwu for dark mode.
Turning this option off restores the last manual choice. The setting
follows Android's light/dark signal, including a scheduled change.
It does not use the clock, location or a background alarm.

## Keyboard assistant

For a first run, select this keyboard in Android, return to setup and tap
**Try AI Assistant**. An empty editor opens. Use a sample phrase there and
tap the keyboard's **AI** button. **Finish and clear assistant practice** clears
only this editor. The original typing exercise requests no personalized
learning, so the assistant stays hidden there. Password, private and
suggestion-disabled editors also keep it hidden.

1. Tap **AI Assistant** on the home row. While typing, look for the guardian
   and **AI**. The keyboard keeps the app's draft and candidate page separate.
   Only ordinary suggestion-enabled fields can open the assistant.
2. Write a message with the letter keys, switch EN / 中 / 日, or pick a
   word or sentence. Enter finishes a segment. Tap the result or the message
   for a larger view. **Back** returns to the original draft.
3. To use handwriting or voice, open the tools, choose an input method and
   review the result. **Add to chat** places the chosen text in the message.
   The system recognizer can use its own network service on either build.
   Test a synthetic phrase first. Clipboard input is disabled inside chat.
4. Try **Commands** without a model. `/input ja`, `/page next`, `/page previous`,
   `/append text`, `/replace text` and `/clear` prepare one change. Slash
   commands stay local. Confirm a proposal to change the original draft,
   language or page. **Clear chat** discards chat content only.
5. Without an enabled model, **Preview** lets you review a message as a
   replacement draft. With a model, **Send** is a separate action. A reply
   needs review before insertion. The IME never submits the app's form for you.

The [mobile adapter](../src/assistant/mobile.rs) shares six operation definitions
and argument validation with the desktop Lese integration. The phone runs no
external Lese worker. It cannot read app text or the clipboard through a proposal.
It does not provide every [desktop assistant](../docs/assistant.md) operation.

### Enable chat in suzaku-map

Open **Model API credential** in **suzaku-map**. Save the complete HTTPS
chat endpoint and token, enter the model ID and choose the provider's chat
format. Use `openai-compatible` first for a compatible service. Check the
full destination and model in the warning before choosing **Enable chat**.
Select **suzaku-map** in the keyboard picker and open **AI Assistant**.
The model must return the [structured response](../src/assistant/mobile.rs)
requested by the client. Plain text or an unsupported proposal cannot run.

Only **Send** transmits your assistant message and up to the last two
complete exchanges in this chat. The phone never attaches the app's draft
to that request. Normal predictions stay local. The message limit is 1,024
Unicode scalars. A reply can contain up to 2,000. A longer reply can be
read without being inserted. Model-proposed draft edits are limited to 256.
Closing chat clears the in-memory conversation. Editing or stopping retires
the pending result. A 30-second timeout includes time spent opening the local
credential. A cancelled call must finish before another can start. There is
no automatic retry. Providers may still process or bill a stopped request.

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

Select **suzaku-map** and return to an ordinary text field. The keyboard
opens expanded. The arrow folds it into a [draggable bubble](#switching-keyboards-and-moving-the-bubble).
On small phones the four-square icon opens the tools. Tap the keyboard icon
to return. For the first examples, start in English.

| Action | Expected result |
| --- | --- |
| Type `hel` and tap **hello** | The suggestion replaces the spelling once. |
| After choosing **hello**, type a space and `w` | **world** follows the spelling. Tap it to complete **hello world**. |
| Type `Hlelo` | Tap **Hello** to correct it, or press Enter to keep **Hlelo**. |
| Type `nihao`, hold **EN** and choose **中** | The spelling stays in place. Tap **你好** to convert it. |
| Hold **中**, choose **日** and type `sumimasen` | Choose **すみません** or a longer suggestion. |
| Tap **日** once, then tap **中** | The keyboard switches to Pinyin and back to Romaji. Hold to select English again. |
| Type a phrase with spaces | Spaces stay in the draft. Scroll the candidate row to see more choices. |
| Type `mingtianxiawu` in Pinyin | Tap **明天下午** for the short conversion, or open the fan with two continuations. Try **明天下午我会提前到。** |
| Type `please send` in English | On page two, open the fan for **please send me…** and compare three endings. |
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

### Compare long continuations

Long suggestions on the same page can share one fan icon and a count.
Tap the icon or its label. Slide a thumb across the upper arc, or tap
an individual sector. The center previews the full replacement and
highlights the ending. A long selection scrolls once after a pause. Switching
sectors restarts the preview. Touching the center stops automatic scrolling.
The other sectors stay still. With animations disabled or touch exploration
active, use manual scrolling. Select **Full text** for a wider, scrollable view,
then **Wheel** to compare again. An unusually long suggestion without
alternatives opens directly in the full view.

**Use** applies one original suggestion. Releasing a finger never commits
it. **Cancel** returns to the unchanged spelling. Editing, paging, changing
language, rotating or leaving the field closes the wheel. On short displays
it temporarily takes the letter keys' space. The feature uses the keyboard
window and requires no overlay permission.

The [grouping rules](app/src/main/java/dev/suzaku/android/ime/SuzakuContinuations.kt)
derive a display order from one native page. The [wheel](app/src/main/java/dev/suzaku/android/ime/SuzakuContinuationFan.kt)
keeps every source slot intact. It never constructs a replacement from a
prefix or a shortened sector label. Private fields and app-supplied
completions do not enter this path.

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
On Android 11 and later a rotating editor can restart its connection and
drop just the composing underline. During the next second, the keyboard
can mark those existing letters again if Android reports a restart of the
same field and the binding, options, language, caret and spelling match.
This uses the initial snapshot from the editor. It never retypes the
draft. A different field or an unverified restart starts a new session.

In narrow windows the one-handed layout uses the available width. Pressed keys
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

## Mobile chat lifetime

The [keyboard chat](app/src/main/java/dev/suzaku/android/ime/SuzakuChat.kt)
has its own spelling session and message. The offline keyboard can prepare
a local command. In the online trial, only **Send** can start a model request.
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
Japanese conversion, password and numeric fields. A second flow opens and
closes the settings drawer, switches hands and orientation, cancels a
backspace press, pages by button and swipe, edits the draft and chooses a Pinyin candidate from page two.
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
The assistant tests cover a separate composition, a private editor switch,
voice transcript fixtures, handwriting, stale presses and typed commands.
On a disposable English Android 10 emulator only, add `-e toggleNightMode 1`
to exercise the system dark-theme tile and restore its starting state.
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
