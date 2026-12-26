# Reviewing keyboard settings with Lese

26 December 2026 · Android 0.12.2 (71) · Local changes on `3ba9002`

[Try a change](../../../android/README.md#keyboard-settings-with-the-assistant) · [Worker interface](../../development/leselang-integration.md) · [Everyday input](android-everyday-input.md)

## Where each interaction belongs

The keyboard keeps the hand shortcut and a single review with **Apply**
and **Keep current**. Opening the gear takes the user to **Typing** in
the main app. The intent has no draft. Switching activities can end an
editor's composition, so a review can be completed on the keyboard.

**Typing** owns the layout selector and three switches. Its reset leaves
the language pair, theme choices and bubble position alone. **Theme**
keeps a fixed palette and two system palettes independently. **Ask AI**
in either tab offers local examples that require no account or network.
With chat enabled the same view accepts a question by voice or text.
The microphone listens once per tap. The default lets the user check the
transcript. The existing opt-in can send a finished question automatically
from an empty field. Neither mode can confirm a change.

| Keyboard operation | Example | Result after confirmation |
| --- | --- | --- |
| `hand` | `/hand left` | Move the keyboard to the left |
| `number_row` | `/numbers on` | Add the top row |
| `haptics` | `/haptics off` | Disable key vibration |
| `auto_capitalization` | `/autocap on` | Capitalize the start of a sentence |
| `theme` | `/theme system` | Resume the stored light and dark pair |
| `day_night` | `/themes baihu xuanwu` | Set both palettes and follow the system in one decision |

## Ownership and coverage

The [catalog](../../../src/leselang/keyboard.rs) defines the six
`suzaku.keyboard.*` operations. They bring the union of worker operations
to 43. The Android assistant supports 13 proposals, up from seven. Six
overlap the 33 desktop proposals. The phone's typing level is independent
of the worker catalog. Target counts overlap and cannot be added together.

The Linux worker runs the [keyboard example](../../../examples/leselang/keyboard.lese)
against an isolated revision. Android validates the same types through
the Rust bridge. A local slash command, a launcher example and a structured
assistant reply lead to the same device-local preference check. The app
and IME share that owner. This pass made no external app invocation and
installed no worker on a phone.

### From a question to one decision

The [settings view](../../../android/app/src/main/java/dev/suzaku/android/ime/KeyboardRequest.kt)
offers six operations to a model. The keyboard chat offers all 13. Both
use the [same mobile parser](../../../src/assistant/mobile.rs). Questions
can have a text-only reply. A single proposal remains an object. An array
can group two to five distinct preferences. The two theme operations
share a slot. A malformed row, duplicate, conflicting theme or unrelated
action rejects the whole group. No script runs on the phone.

Only the device builds the before-and-after rows. A correction retires
the old buttons. The model sees up to two earlier exchanges, including
a summary of the values it proposed for a group. It never receives the
device snapshot, approval decision or a local slash command. The user
can apply the card in one revision or keep the current values.

## Synthetic model checks

A host-side runner sent eight fixed chat requests through the mobile
Rust adapter to the configured OpenAI endpoint using `gpt-6.1-terra`
and medium effort. Both follow-ups used the actual first reply or the
same group summary as the app. No mobile device, user draft or microphone
was involved. The test used the app's request and response validation.

| Surface | Request | Observed result | Time (ms) |
| --- | --- | --- | ---: |
| Settings | 把键盘靠右，打开数字行，关闭按键振动。 | Right, numbers on, vibration off | 3,106 |
| Settings | 还是靠左吧，其他照旧。 | Left, numbers on, vibration off | 3,086 |
| Keyboard | Turn off haptics and use a left-handed keyboard. | Vibration off and left | 1,730 |
| Settings | 单手模式 | Asked which hand. No proposal. | 2,149 |
| Settings | 用右手。 | Right only | 1,535 |
| Settings | 日中は白虎、夜は玄武を使いたい。 | Baihu by day and Xuanwu at night | 2,457 |
| Keyboard | 请帮我写一句圣诞祝福。 | Greeting only. No action. | 1,945 |
| Keyboard | 数字行打开，关掉句首自动大写，主题设成青龙。 | Numbers on, auto caps off, Qinglong | 2,355 |

All eight matched the expected intent. The median request took 2,252 ms
from dispatch through validation. This small sample excludes speech, view
rendering and physical device latency. It is not a throughput guarantee.

An offline cross-check replayed the six validated plans with the pinned
LeseLang 0.5.0 worker. The local catalog supplied operation names and
ordered arguments. Only enumerated values went into the task parameters.
The two text-only replies produced no task. All 13 individual operations
matched in order and value, including the revised side and the day/night
pair. Every preview reported `persisted=false` and `device_attached=false`.
The worker increments a temporary revision per operation. Android saves
one confirmed card in a single local revision.

An earlier robustness check used 12 local `llama3.2:3b` calls. The first
five produced one usable plan. Seven calls with an experimental prompt
produced none. One text-only response claimed success. The app labels
plain replies explicitly and exposes no Apply button for them. Invalid
plans never fall through to a partial change. No per-model repair rules
or automatic retries were added.

## Stale work and recovery

| Boundary | Observed behavior | Lifecycle evidence |
| --- | --- | --- |
| Begin a request | Capture preferences and their revision before sending. The model sees the conversation, never a settings snapshot. | AL-04, AL-05 |
| Receive a reply | Only the active request can produce a review. A text reply that looks like a command has no effect. A setting proposal cannot be inserted as text. | AL-04, AL-05 |
| Change a setting elsewhere | Changing a value and changing it back invalidates a pending decision. A fresh request picks up the latest revision. | AL-04, AL-11 |
| Interrupt a spoken correction | A transient overlay stops the active turn and leaves the typed question intact. A recognition error retires the old Apply action. | AL-01, AL-09 |
| Cancel or change editor | Retire the pending review. A late reply cannot apply to the next editor. Closing an app example invalidates its old controls. | AL-01, AL-09 |
| Return to typing | Keep the matching draft and page. Restore a ready smart result only for the same input. Never restart a cancelled request on return. | AL-09, AL-10 |
| Verify the boundary | Separate local command, mock transport, emulator and real worker evidence. | AL-12 |

These observations cover the affected edges. They do not establish every
lifecycle guarantee, including the physical exit time of a provider request.

## Verification notes

The pinned LeseLang 0.5.0 sources were rebuilt with `--check-only` using
registration `75d5026` and source `dea5b4e`. The upstream schema checked the
bindings and generated catalogs for local, native, settings and keyboard
targets (10, 8, 2 and 1 read tasks). Ten scalar nesting cases passed.
The worker suite now requires 64 checks with zero skips. It enumerates
all 30 preference combinations and checks their arguments against the
advertised command order. The first run with the new check failed the
old exact count of 63. Both a fresh build and the existing local worker
then passed all 64 checks with the updated count and no skips.
The Android JNI test exercises those same 30
commands. In particular, a JSON serializer may put `dark` first.
`/themes` always expects `light` first. The run below
produced three effects, two ordered proposals and revision `2`. It reported
`persisted=false` and `device_attached=false`.

```sh
target/debug/suzaku_tool leselang run examples/leselang/keyboard.lese \
  --worker "$PWD/target/leselang/0.5.0/leselang-agent-worker" \
  --target keyboard --allow suzaku.read --allow suzaku.keyboard \
  --arg side=right --arg day=baihu --arg night=xuanwu
```

The offline Rust library, CLI and worker test selection passed 1,124 checks
with three explicit skips. Parallel mock-worker tests initially hit
`ETXTBSY` on a freshly written executable. A fixed launcher now reads each
private test script. Five consecutive parallel runs passed all 25 checks
without retries or deadline changes.

An all-features run selected 284 library, panel and tool checks. The
separate isolated Linux IBus host passed nine no-commit protocol groups.
Strict all-targets, all-features Clippy passed.

## Phone layouts

On a 320 dp high display the original stacked assistant left a bottom key
with zero visible height out of 86 pixels. The short, wide layout now
puts the assistant beside the keyboard. A second check after switching
hands caught a clipped English microphone label. The regression checks
both sides with the number row enabled. An editor that offers **Next**
also needs to finish the spelling without advancing to the next field.

At 320 dp and 130% font size, the Android 15 run exposed two more problems.
The selected palette name lost its final letters. The checkmark now has
its own corner and the test measures selected labels too. Enabling a fifth
row saved the setting and closed the assistant but left the editor zero
pixels high. Short displays now reserve a caret line, first recovering
edge padding, then reducing the extra row spacing. Key targets remain at
least 30 dp tall. The test checks focus, the visible editor and every
bottom-row key.

The Chinese theme page used the manual palette label for its heading,
so it still said 固定主题 after a day/night proposal had been applied.
The page heading is now 键盘主题 (Keyboard theme). The fixed palette,
light mode and dark mode each have their own label. The layout test
checks both levels of text before and after changing the theme.

### A page can disappear for a frame

The first rotation failure needed more detail. Three of five separate
instrumentation launches stopped before the first editor bound and could
not test rotation. In a later Android 15 run, one of 106 checks failed.
The native page index was zero both before and after the detached key,
previous-page button and swipe. The second page should have index one.

A temporary probe kept the same test editor, right-handed layout and
`ni` on page two. In 4 of 32 turns, the new dock was ready while the
editor had no composing span. All four recovered. The observed interval
between the span loss callback and restart was 4–113 ms across the 32
turns (median 44 ms). These are emulator measurements.

A second probe inspected the IME view at draw time. Every turn ended
on page two. Seven turns still drew a frame without the expected page
or spelling. Six occurred while the old connection was closing and one
while the replacement was waiting for the late close callback.

| Android 15, 420 dpi | Turns | Observed IME draws | Missing page or spelling |
| --- | ---: | ---: | ---: |
| Before | 32 | 135 | 7 |
| After | 32 | 128 | 0 |

During this gap the local page can stay painted. Its actions are retired
and the engine clears the active spelling. Restoring the composing range
requires the same binding, field, input policy, language, caret and exact
spelling. Neither the one-second limit nor the test deadlines changed.
No model request resumes on rotation.

Two device tests replay the callback orders. Both failed against the old
build. On the fixed build, tapping the old choice, pressing Previous and
swiping could neither select a word nor turn a page. Without a replacement
the preview expired and `ni` remained in the field. With a matching
replacement the user could explicitly select 你们. Android 10 has no
initial suffix for this check and clears a lost span immediately.

The regular suite checks the composing span in the same main thread turn
as the detached gestures. It checks the page index before and after them
without waiting for that index to recover. A second test inspects drawn
frames over three landscape/portrait cycles after enabling the number row,
uses the live pager after each turn and commits only to the original field.

## Android checks

A failed spoken correction originally replaced the proposal text with an
error but left the old proposal actionable. The regression
`failedVoiceCorrectionsCannotLeaveApplyBehindAnErrorMessage` failed
before the fix. It now covers a failed recognizer, blank transcript and
spoken command. All three retire the proposal while keeping the previous
exchange available for a typed correction.

Debug, online and offline preview each passed all 158 JVM tests. Android
Lint found the same issues as before the change, with 17 warnings in debug
and 15 each in online and preview. The comparison used issue ID, severity,
source file and message. Gradle also reported deprecated features.

The first two Android 15 layout runs passed 29 checks each, one with Chinese
labels and one with English labels at 320 dp and 130% font size. The latter checked
that even five requested preferences fit with the bottom keys visible.
The IME kept the original composition. The launcher replayed a failed
recognition followed by a typed correction. A late press on the first
review could not apply the replacement.

After the two editor callback cases joined the suite, both layouts
passed 31 checks each. A visual review of these runs caught the Chinese
heading above. Both sets of 31 passed again with separate checks on the
page heading and each palette label. The online and offline APK resource
tables contain the corrected English and Simplified Chinese strings.

The final Android 15 full run reported 108 tests with zero failures in
269 seconds. It executed 107. The system dark tile test has a separate
opt-in for a disposable English Android 10 emulator. The normal Android
15 run exercises the theme controls without changing that system tile.
The final Android 10 run executed all 108 checks on a 320 × 640 dp
emulator in 238 seconds, including the system tile. It restored the
starting light mode. Both runs used identical debug and test APKs.

Both local trial APKs include ARM64 and x86-64. Each has the same signing
certificate, package ID, version and permissions as its corresponding
0.12.2 daily trial. The online package has Internet permission. The
offline preview omits it. Both use the local test signing key with
debugging disabled.

On the disposable Android 10 emulator the installed APK bytes matched
the build files for the earlier online trial and both new trials.
An in-place online update kept the enabled number row. **Keep current**
preserved it. After **Apply**, the row stayed off across a process
restart. The offline trial retained Baihu for light mode and Xuanwu
for dark mode after restart. The online copy kept its separate theme.

Android tests used synthetic editors, recognition events and test replies.
Separate checks exercised a local HTTPS fixture and the host-side model
requests above. Real speech recognition, physical vibration, K50 touch
accuracy and external app invocation remain unverified.
