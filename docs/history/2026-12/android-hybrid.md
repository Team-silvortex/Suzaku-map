# Hybrid typing on Android and alternative readings on desktop

28 December 2026 · Development build based on `da2a849` (0.12.5).
See [how to use Hybrid](../../../android/smart-mode.md#hybrid-suggestions).
The source release predates these changes.

## Why the first space stays put

For `wyzg` the model offered **我有资格**, **我用这个** and **我有这个**.
The local dictionary already had **我要这个** and **无欲则刚**. For
`mingtianxiauw` the local engine returned the spelling and the model
offered **明天下午**. Neither source covers both cases by itself.

Hybrid reserves the first space for a single model answer. Local words
appear beside it immediately. A downwards pull shows both lists in place
of the keys. A sparkle identifies model answers. Expansion preserves each
original rank, keeps editable prefixes distinct from whole answers, and
removes duplicate insertions. A new answer waits until the user lifts
their fingers. An open grid retains the choices the user started browsing.

## Ten mobile predictions on Linux

On Linux a temporary instrumented copy of the [mobile adapter](../../../src/model/mobile.rs)
made ten generation calls with GPT-6.1 Terra, low reasoning effort, up to
three suggestions and a 5,000 ms deadline. A separate model availability
check made no generation request. The elapsed time starts just before
the prediction call and ends on return. It excludes the pause before
sending and the time to draw a keyboard. No personal drafts or surrounding
text were used.

The final column records what the automated Android editor inserted
when replaying the accepted answers offline. These actions exercise
different choices deliberately. They cannot estimate a human acceptance
rate. Every English continuation required explicit review.

| Input | Model answers in order | Elapsed (ms) | Input / output tokens | Adopted in replay |
| --- | --- | ---: | ---: | --- |
| `mingtianxiawuqu` | 明天下午去 · 明天下午取 | 3,929 | 186 / 79 | Selected 明天, undid it, then picked 明天下午取 |
| `nihao` | 你好 | 4,630 | 182 / 10 | 你好 |
| `wyzg` | 我有资格 · 我用这个 · 我有这个 | 4,096 | 182 / 99 | 无欲则刚 from the local list |
| `yuanzeshangbuxing` | 原则上不行 | 2,046 | 187 / 37 | 原则上不行 |
| `mingtianxiauw` | 明天下午 | 2,172 | 185 / 38 | 明天下午 |
| `ashitaha` | 明日は · あしたは | 2,669 | 180 / 47 | あしたは |
| `ohayou` | おはよう · お早う | 1,915 | 180 / 16 | おはよう with Enter |
| `we can meet` | we can meet to discuss the details. · we can meet and talk it over. · we can meet in person if that works for you. | 1,978 | 173 / 80 | we can meet to discuss the details. |
| `could you send` | could you send me the details? · could you send that over when you have a chance? · could you send me a copy? | 1,810 | 173 / 66 | could you send me a copy? |
| `arigatougozaimasu` | ありがとうございます | 1,334 | 185 / 10 | ありがとうございます after review |

All ten calls returned usable options. Median elapsed time was 2,109 ms,
with a range of 1,334–4,630 ms. The provider reported 1,813 input tokens
(zero cached) and 482 output tokens. At the [standard rates](https://developers.openai.com/api/docs/pricing/)
used for this run ($1 and $5 per million respectively), the estimated
charge before credits was **$0.004223**. Only the account statement can
confirm the amount billed.

## Independent desktop comparison

A local control fed the same answers into the shared engine with
candidate mixing enabled, a 12-item limit and descending synthetic
scores starting at 0.55 with a 0.05 step. The top model answer came first
on six inputs. It ranked third for `wyzg`, second for `mingtianxiauw` and
fifth for both English examples. This comparison measures ranking before
the desktop HTTP adapter's own acceptance rules.

Two baseline runs used a real GTK editor, an isolated IBus
session and a loopback provider. One used the default GTK key path and
one used synchronous key handling. Both could insert nine of the ten
target choices above exactly once, six from the local list and three
from the model. Each draft received one replay. If a target was missing,
the test cancelled the draft and recorded the miss.

In both baseline runs the standard desktop provider treated **明天下午去** as a
required prefix. It excluded **明天下午取** before ranking. The phone
sends the reading for conversion, so its list can include both. This
comparison uses the same ten recorded replies even though the desktop
and mobile prompts differ. A regression test reproduced the missing
alternative as `NoCandidates`. The first isolated desktop test run
also had 19 failures from a temporary path exceeding the Unix socket
length limit. Using a shorter temporary root let 1,123 tests pass,
with 3 ignored. No timing limits changed.

After the [conversion fix](../../../src/prediction/policy.rs), both
GTK input paths could select all ten targets. Six came from local
entries and four from the model. **明天下午取** was in slot six.
The full list also gained the three model readings for `wyzg` and
**お早う** for `ohayou`. All ten original first choices stayed in place.
IBus preserves the local first slot while Android Hybrid uses a dedicated
model slot. Both keep a user's choices separate from suggestions.

## Standard prediction on desktop

Accepting an alternative did not make the provider generate one. A
second series used the desktop HTTP adapter and the same model, token
ceiling and timeout as the mobile check. All drafts were synthetic.
The desktop request included the conversion that the local editor
actually produced. Each row below represents a separate set of paid
requests. Replays made no external calls.

| Run | Requests | Input / output tokens | Median ms | What changed |
| --- | ---: | ---: | ---: | --- |
| Accept other readings | 5 | 762 / 345 | 2,609 | All five replies only extended or repeated the local choice. |
| Ask for a conversion first | 5 | 751 / 316 | 2,623 | Four responses added a different reading. All five included a continuation. |
| Independent common readings | 10 | 1,472 / 619 | 2,081 | Seven responses added readings, including **事件** and **橋**. **拟好** was possible for `nihao`, but the existing **你好** stayed first. |
| Final three-language check | 7 | 1,045 / 453 | 2,228 | Four of the original five readings had alternatives. Both English inputs returned two choices within the word budget. |

The intermediate instruction missed the language label required by an
existing regression test. The final instruction restores the label and
keeps custom instructions. It requests an alternative first, permits a
repeat when there is no natural alternative, and asks for a separate
continuation. Repeats are omitted from the model list. Two English
continuations from the mobile replay added seven words each, exceeding
desktop Standard's existing limit of six. The Standard prompt now
states that limit. Deep still accepts the longer continuations.

| Final input | Raw model choices, in order |
| --- | --- |
| `mingtianxiawuqu` | 明天下午取 · 明天下午去图书馆 |
| `wyzg` | 我有这个 · 我要这个，可以吗 |
| `yuanzeshangbuxing` | 原则上不行 · 原则上不行，但可以再商量 |
| `ashitaha` | あしたは · 明日はどうしよう |
| `ohayou` | お早う · おはようございます |
| `we can meet` | we can meet tomorrow · we can meet at the office |
| `could you send` | could you send me · could you send me the details? |

Across both adapters the Linux machine made 37 generations with 5,843
input and 2,215 output tokens. None were reported as cached. The estimated
cost before credits was **$0.016918**. Each sample is a single observation.
The cases do not measure general quality, relative speed or phone latency.

Both GTK key paths replayed all 37 sets of answers against the final
desktop build. The two runs produced identical choice lists and
insertions. Each inserted all 37 specified targets exactly once (27
model, 10 local). Of 73 returned strings, 71 were available, counting
duplicate answers that already had a local button. The two exclusions
were the seven-word English extensions from the mobile check. All 14
choices from the final seven requests were available. The
[desktop fixture](../../../scripts/fixtures/candidate_wait.py) also
exercises numbered adoption, Backspace and Enter with **明天下午取** and
**お早う**. Each requires one prediction request and one GTK insertion.

## Input while waiting

With the model disabled, the [local latency fixture](../../../scripts/fixtures/candidate_latency.py)
timed synthetic keystrokes through the first settled panel frame in private
GTK editors. Each cell gives the median and 95th percentile in milliseconds
over 100 edits. First samples are measured separately and ranged from
33.18 to 67.30 ms. These are local Linux observations, excluding phone
touch input, provider latency and physical display scanout.

| GTK key handling | English | Chinese | Japanese |
| --- | ---: | ---: | ---: |
| Default | 13.92 / 18.27 | 11.87 / 22.98 | 13.37 / 30.59 |
| Synchronous | 11.75 / 14.13 | 12.81 / 22.11 | 12.74 / 21.20 |

In a second run with `SUZAKU_CANDIDATE_QA_BURST=1`, both paths
preserved every edit in 600 five-key bursts each. The test checks the
intermediate spellings, then deletes through empty and retypes the same
prefix. No cleared choices returned. Across the twelve combinations of
language, key path and direction, median time from the **last** key to
the settled frame ranged from 13.72 to 30.32 ms. Japanese Backspace
on the default path had the highest 95th percentile (37.33 ms).

The independent Linux panel processed Backspace and a literal digit in
82.9 ms while a test provider held its response. Turning suggestions off
kept the draft and prevented the late answer from showing. This is one
observation of two actions together. It does not measure typing latency
on a phone. All 26 isolated panel checks passed. The first launch stopped
at the isolation assertion because the runner and the fixture used
different temporary roots. The rerun set `TMPDIR=/tmp` for the test
process to match the fixture, without changing that assertion.

The full Rust run passed 3,883 tests across 155 result groups with
43 explicitly ignored, no failures and no filter. The separate build
without default features passed 1,139 with 3 ignored. Strict Clippy
passed in both configurations. The four Linux IBus partitions passed,
including synthetic timeouts and HTTP 503 responses for English,
Chinese and Japanese. The repository's unchanged application harness
ran the extended fixture with both GTK input modes and the independent
panel. Neither the offline fixtures nor the private sessions used a
personal editor.

## Android verification

The [keyboard tests](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridCases.kt)
replay the table and separately hold back replies during Enter, word
selection, scrolling, switching sources and changing fields. Replay uses
controlled ordering, independent of provider timing. The [settings test](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ByokFlowTest.kt)
checks that choosing Hybrid keeps the Local pause, leaves both permissions
off and sends no request.

An initial compact layout clipped the first word beside its sparkle.
The grid now budgets the actual drawable width. With doubled fonts,
two local Pinyin segments could look identical, and a shortened English
continuation exposed too little to read. The row now fits two short
labels when both touch targets fit, shows the new English words on two
lines and marks an overlong reading with a middle ellipsis. Clipped
results require review.

The first full API 29 run passed 290 of 291 checks. Switching to AI
only hid the local strip but left its old buttons attached. A separate
reproduction found that declining permission could also leave visible
words unusable. A source change now removes the old buttons. Opening
the permission sheet only cancels gestures. [The cancellation test](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeSetupCases.kt)
selects **明天**, declines the prompt, undoes the selection and picks
**明天下午去** from the restored grid without sending a request.

All fourteen Hybrid checks and the existing source-switch check passed
on disposable API 29 (320 dp, English) and API 35 (1080 × 2400,
Simplified Chinese) emulators at double text size. The emulator runs
made no provider requests.

One earlier API 35 run ended with signal 15 before the runner received
test results. Its cause is unknown. It contributes no passes to the
counts below. Later runs saved each test event as it arrived and checked
the complete list of case names and APK hashes before and after each run.

The first complete rerun covered 292 cases per configuration. Android
10 passed all 292 at both text sizes. Android 15 passed 291 at each
size and skipped the Android 10 system theme transition test. Both
Android 10 runs exercised that test.

After the last desktop prompt edit, rebuilding changed the ARM64 and
x86-64 Rust libraries in the online and offline packages. All other
payload files matched the previous build. Each of the debug, online
and offline variants passed 232 unit tests. Lint found no errors and
the same warnings as the base version (14, 12 and 12 respectively).
Both sideload builds use the existing local development certificate
and disable debugging. Only the online variant requests internet access.

All four configurations passed again with the rebuilt native code.
That run recorded **1,166 passes**. Both Android 15 configurations
skipped the Android 10 theme test. Each configuration used the same
two APKs throughout.
The test drivers then switched to [one shared set of ten samples](../../../tests/fixtures/typing/hybrid.json).
The input, ordered replies and intended edit now live together. GTK and
Android must each find the choice through their own controls. The fixture
ships only in the instrumentation APK. Debug, online and offline application
APKs were byte-identical before and after this test-only change.

The focused run with shared data passed all 15 selected cases on Android
15 in Chinese at both font scales. The first Android 10 process ended
with status 143 and no test result. A fresh Android 10 emulator at double
text size passed all 15 cases. Across the three completed runs, each of
14 keyboard drawings per configuration kept the same dimensions through
expansion and return (1080 × 865 or 320 × 228, including the bottom inset).

The full run after moving to shared data completed on Android 10 at
both text sizes and Android 15 at normal size. Two attempts on Android
15 at double size ended with status 143. The first stopped during
`longWheelSelectionReadsOnceAndPausesForManualReview` after 119 passes.
The second stopped during
`visibleAiKeyEnablesTypingInPlaceWithoutSendingTheLocalSpelling` after
89 passes. Neither produced a final result. The cause is unknown. No
partial counts enter a completed run.

### Keeping the expand button visible

On the K50 the pull gesture worked, but the English **AI Assistant**
button left too little space for **Show all suggestions** beside the
spelling. The original layout reproduced the problem on Android 15
at 420 dpi. The panel was 1,058 px wide. After allocating 110 dp to
the assistant and 198 dp to the other controls, only 95 dp remained
for the spelling and the 48 dp expand button. The two need 96 dp.

The [header](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardGeometry.kt)
now measures the caption and uses spare padding for the expand button.
The decision is independent of the number of suggestions. When space
is tight the button stays in **More**. The same test APK that failed
on the old layout passed on the adjusted one. Both the assistant name
and `mingtianxiawuqu` fit. Tapping the button and pulling the strip
opened the same list without moving the assistant or resizing the keyboard.

### Expanding on narrow screens

On Android 10 at 320 dp with doubled text, the first full run after
the header change passed 291 of 292 checks. Taking the **More** route
to **Show all suggestions** moved the assistant. The [grid test](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeCandidateGridCases.kt)
reproduced the shift in both Local and Hybrid. The top of the panel
moved from y = 412 to y = 364. The letter keys stayed where they were.

When the expand action is under **More**, the [keyboard](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardDock.kt)
now lends the 48 dp suggestion strip to the tools. Opening the grid,
closing **More** or editing the spelling restores the strip. An empty
keyboard still has room to show the tools and the mode controls together.
The [gesture check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHideCases.kt)
covers both layouts. The first run of the new layout caught an old
expectation that **More** would always increase the height. The check
now requires the extra row on the empty keyboard and an unchanged
rectangle when choices are present. Sliding off a button still cancels it.

An additional 280 dp window at 130% text exposed a 36 px expand target
at 160 dpi and a clipped **明天下午** beside **明天**. Trying more inputs
also exposed a clipped **无欲则刚** next to **我要这个** and an English
preview whose first line showed only **to**. The expand button now
retains a 48 dp target. Two short words can use a slightly narrower
typeface if both full touch targets fit. When a continuation has too
little room, the keyboard hides the preview icon to fit more text. The first
line now shows **to discuss** and tapping still opens review.

All 17 focused checks passed at both 130% and 200% text on the 280 dp
emulator. The 15 keyboard drawings at each size measured 280 × 228 px.
These were separate offline replays in a narrow window. They did not
use the phone or contact the model provider.

### Keeping the control panel available

The first implementation hid the entire row, including the button
that shows the typing mode and opens the app. The full Android 15
run at double text size passed with its expected skip. Android 10
at double text size failed the [everyday tools check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeWritingCases.kt)
when returning from stickers and opening **More**. That run ended
with status 143 during case 125, after 123 passes and one failure.
Only the failure reproduced in an isolated run with the same APKs.
The reason for the interruption is unknown.

The tools now replace just the suggestions. At 320 dp the mode and
source buttons keep their positions. Below 300 dp the hand shortcut
uses the source switch's space while the tools are visible. The mode
button stays clickable. The source switch returns on closing the tools
if the field still permits it. The original everyday tools check and
18 other focused cases passed at 320 dp with 200% text and at 280 dp
with both 130% and 200% text. These tests use disposable Android 10
emulators with no live service.

### Window handoff on a new Android 15 emulator

The first full double-size run with the header fix failed at case 6,
`ByokFlowTest#savedKeyPagesKeepNavigationVisibleAndSeparateTheTasks`.
The settings form finished and was destroyed 62 ms before the parent
requested closure. The launcher resumed and requested focus. Android's
window manager listed it as current, but the input dispatcher reported
no focused window and marked the launcher and subsequent test editor
invisible at alpha zero. The display was awake and unlocked. The
[window check](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TestActivityWindows.kt)
correctly rejected detachment without a new focused application.

Before the process ended with status 143, 32 cases had reported handoff
timeouts. This failed run remains separate. Those observations do not
establish why the layers became invisible or why the host task stopped.
A new emulator with the same two APKs at the same scale and locale
passed 291 checks with the expected Android 10-only skip. No changes
were made to window checks, animation settings or deadlines.

### Interrupted Android 10 run

The first default-size Android 10 run with the panel fix reported a
window handoff timeout in `ByokFlowTest#homeTabsStayReachableWithoutMovingOrSubmittingPracticeText`.
The activity had detached. This was a failure in test teardown. The
runner continued, then reported `INSTRUMENTATION_ABORTED: System has crashed.`
during case 29. It recorded 27 passes and one failure before the abort.
The active case had no outcome. The message alone cannot identify what
crashed or establish a link between the two events. This disposable
guest contained synthetic data only. The partial run is excluded.

### Complete checks with the panel fix

The Android 10 run started over on a fresh guest. The APKs, test list,
night mode and 1,200-second instrumentation limit stayed the same.
The guest's system service PID matched at the beginning and end of
the successful run. Its kernel memory counters were unavailable to the
test shell. The host OOM counter stayed at zero. These observations
cannot explain the earlier guest abort.

| Emulator | Language | Text size | Passed | Skipped |
| --- | --- | ---: | ---: | ---: |
| Android 10, 320 dp, dark | English | 100% | 292 | 0 |
| Android 10, 320 dp, dark | English | 200% | 292 | 0 |
| Android 15, 1080 × 2400, 420 dpi | English | 100% | 291 | 1 |
| Android 15, 1080 × 2400, 420 dpi | Simplified Chinese | 200% | 291 | 1 |

Each run started every case exactly once and used the same two APKs.
Both skips were the Android 10 theme transition check, which passed
twice on Android 10. The three build variants passed 233 unit tests
each. Lint produced the same warning IDs, locations and messages as
the baseline. The app and test APKs contained the same files, byte
for byte, as the focused build. The replay fixture was present only
in the test APK. The online and offline packages kept their respective
IDs, permissions and local signer. Only DEX code changed inside the
online package relative to the first K50 trial.

### Keeping a partial choice when the keyboard changes

A follow-up on December 28 used disposable emulators and synthetic text.
The test provider counted requests and checked the language and
spelling in the scenarios below.
This pass sent no network requests to a model and made no changes to the
Redmi K50.

* Select **明天** from `mingtianxiawuqu`, then hide and reopen the keyboard.
  The first build recovered the text but lost the split. Backspace deleted
  a letter. A verified return now restores the rest of the spelling,
  candidate order and step undo. The test compares every label and source
  before and after reopening. An early test expected **下午取** in third
  place. The expanded layout puts two local choices after the model lead,
  making it fourth. The corrected test checks all four positions.
* Rotate and add `na`. A fresh tap used to pass `明天xiawuquna` to the
  provider. Now the first call has the original spelling and the second
  has only `xiawuquna`. Switching to English after choosing **明天下午**
  likewise sends only `qu` on request. The keyboard joins the words
  locally. A return alone never resends a draft.
* While waiting on a 320 dp screen, the five-character conversion pushed
  part of **明天** out of view. Both choices now fit at double text size.
  An answer arriving under the held word or behind the expanded grid
  used to reappear after a step or undo. Only a reply already displayed
  for that draft may follow the choice.
* Hold **Stop** as a reply arrives. Releasing on the button discards that
  reply. Sliding off or cancelling the gesture keeps it available.
  In a second test the provider timed out just before the touch. Before
  the fix, a tap or accessibility click while **Stop** was still visible
  produced two provider calls. The same gesture now leaves the count at
  one. A new tap on the displayed retry button brings it to two. A press
  spanning the first frame of an answer no longer opens its preview.

A recovered spelling does not carry a live request or a right to send
automatically. Changing fields or revoking access retires the old answer.
Switching layout while hidden also invalidates its saved preview.
A worker can still finish after the keyboard stops waiting.
These checks only establish what the keyboard requests, offers
and writes. They cannot establish whether a provider cancelled or billed
work in progress.

The first attempt at a paint check passed 53 focused cases at double
text size with keyboard drawings enabled. The complete Android 10 run
at normal size without drawings failed 15 of 309 cases. Two Stop
gestures still reached Retry. Thirteen cases stalled after a deliberate
click, including the first request in Write. The change had relied on
the parent drawing whenever a child label changed. A cached parent can
skip that draw. The replacement now disarms the old action immediately,
invalidates the parent when needed and publishes the new click when
the label is drawn. The test also checks that an early accessibility
click reports no activation.

All 15 failures and ten related cases passed twice without capturing
drawings. The next full run passed 308 of 309. Pressing **你好**, adding
`h` with the other thumb and releasing the old word left the last finger
event unhandled. The test stopped at the release, before checking for
a request. The keyboard now consumes that gesture when the control
becomes inactive. A second case keeps the first thumb down until the new
button is ready. Both cases require `nihaoh` to stay editable and a
fresh tap before a second provider call.

Two focused passes on Android 10 covered the same 34 cases, including
all 16 previously failing cases. They ran without drawing capture.
Two attempts at the full run exited with status 143. The first stopped
after 24 passes, during `directControlsAndResetInvalidateAnOlderReview`.
The second passed that test and stopped after 263 passes, during
`anotherFieldCannotAcquireTheHiddenSpellingEvenIfItsTextMatches`.
Neither attempt reported a JUnit failure or produced a final summary.
The host kernel recorded no out-of-memory kill. The source of the
termination is unknown. Both partial runs are excluded from the totals.

### Complete checks after the handoff and touch fixes

Four fresh emulators ran the full suite without drawing capture.
Each run used the same debug APK (SHA-256 prefix `c3d3264220ad`)
and test APK (`c5aca53a363f`). The runner recorded each of the 292
existing cases and 18 new cases exactly once per emulator. All 18 new
cases passed in all four runs.

| Emulator | Language | Text size | Passed | Skipped |
| --- | --- | ---: | ---: | ---: |
| Android 10, 320 dp, dark | English | 100% | 310 | 0 |
| Android 10, 320 dp, dark | English | 200% | 310 | 0 |
| Android 15, 1080 × 2400, 420 dpi | English | 100% | 309 | 1 |
| Android 15, 1080 × 2400, 420 dpi | Simplified Chinese | 200% | 309 | 1 |

Only the Android 10 profiles enabled the system theme transition test.
Both passed it. The [developer guide](../../../android/development.md#work-on-one-keyboard-feature)
explains how to rebuild and rerun keyboard tests on disposable devices.

Debug, online and offline preview each passed 237 JVM tests. Lint
reported the same warnings at the same locations as before this pass.
The first Rust check could not bind a local test server and failed
11 tests. With loopback available, all 45 selected library tests and
all 114 Pinyin integration tests passed. The server used synthetic replies.

### Distinguishing Stop from the first local word

The keyboard drawings revealed one more issue. At 200% text in Simplified
Chinese the end of **AI 思考中** was only 1.14 dp from the first local
target, **明天下午去**. The labels read like one phrase, but one stops
waiting and the other selects text. A new measurement failed for the
waiting label and passed for Retry.

The keyboard now reserves 8 dp inside the status label and releases that
space for the answer. The same test APK checks the rendered line edge,
a gap of at least 6 dp to the next target, complete text and both 48 dp
touch targets. The [focused checks](../../../android/development.md#work-on-one-keyboard-feature)
passed all 33 cases on Android 10 at both text sizes and on Android 15
at 200% in Simplified Chinese. At double size all 13 English drawings
on the narrow emulator were byte-identical to the previous set. In the
Chinese waiting frame for `mingtianxiawuqu`, only pixels in the status
text area changed. The drawings come from the debug keyboard itself.

The final debug APK (`f893f58bab10`) and test APK (`caa8b0ff4b27`)
repeated all four profiles in the table above, without drawing capture.
Each profile matched its row, including both Android 10 theme checks.
All 18 new cases passed in every profile. These final runs account for
1,238 passes and two expected skips, with no failures. The totals exclude
earlier builds and all focused runs.

The three variants again passed 237 JVM tests each with unchanged lint
warnings. The online (`baf0e58fd8dd`) and offline (`736634233530`) APKs
passed signature checks and contained identical native libraries for
arm64-v8a and x86_64. Only the online variant of that pair declared
Internet access. Only the test APK contained `assets/hybrid.json`.
Neither trial build was installed on a phone during this pass.

## Redmi K50 with a live provider

The first in-place update replaced online build 72 with development build
74 on Android 14. The installed bytes matched the verified online APK.
The system picker showed the same label for a keyboard and its subtype.
The first picker check refused to choose between two matches. The device
check then verified both labels belonged to one row and confirmed the
selected radio button before pressing **OK**. Android and the app both
reported Suzaku as the current keyboard.

The test used the existing typing grant in Suzaku's own empty practice
field. Holding **Local** changed AI only to Hybrid. Each exercise began
with a blank field and ended with **Finish & clear**.

| Synthetic input | Observed on the phone | Result of the explicit action |
| --- | --- | --- |
| `wyzg` | AI timed out. **我要这个** and **无欲则刚** kept the same bounds throughout the wait and error. | One tap inserted **无欲则刚** without a retry or mode switch. |
| `nihao` | The model returned **你好**. The duplicate local button disappeared. | One tap on the AI lead inserted **你好** once. |
| `mingtianxiawuqu` | The AI lead **明天下午去** appeared beside **明天** and **明天下午**. Pulling down revealed **明天下午取** in the first grid row. | Folding the grid and choosing **明天** left **明天xiawuqu**. One Backspace restored the reading. Reopening the grid and picking **明天下午取** inserted it once and brought back the keys. |

The AI slot stayed at the same position and size (304 × 126 px) as
the three responses settled. A network check separated the first and
second trials. It did not establish the cause of the timeout. These are
three observed input batches. UI polling cannot measure precise request
latency, count provider calls or confirm a charge. The Linux cost estimate
above excludes phone traffic. At the end of the trial, Suzaku was selected,
Hybrid was active and the original language pair was intact. The practice
field was cleared and closed.

During the earlier phone trial, both online builds carried Android
version 0.12.5 (74). The K50 used the APK with SHA-256 prefix
`7b5c6a004017`. The later online APK (`ca56234cffb0`) includes
the header and narrow-window fixes. Its
interaction tests ran in emulators. It was never installed on the K50.
