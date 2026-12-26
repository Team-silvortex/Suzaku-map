# Android everyday input

26 December 2026 · Working tree based on `3ba9002` · [Keyboard guide](../../../android/README.md#try-a-sentence)

## What to optimize

Choose a starter that handles ordinary writing on a moderate budget.
Measure the end of the pause, the provider response and the action needed
to accept the text separately. A good first conversion needs one tap.
A longer answer needs room to read and an explicit choice.

The provider interprets spellings, corrects errors and orders alternatives.
The keyboard owns the draft, timers, display, cancellation and acceptance.
An assistant message cannot change a setting. Only a validated proposal
can ask for confirmation. These rules apply to every provider.

## Synthetic model observations

The workstation exercised the Android Rust [typing adapter](../../../src/model/mobile.rs)
and [assistant validator](../../../src/assistant/mobile.rs) with synthetic text.
Requests used OpenAI Chat Completions. No personal editor text was sampled.
Times in milliseconds cover a synchronous adapter call, excluding the keyboard
pause, Android credential access and display. Each row is a small sample on
one connection. A usable response means at least one result passed validation.
It says nothing about how often a person would choose it.

| Model and task | Returned | Min / median / max ms | Input / output tokens |
| --- | ---: | ---: | ---: |
| GPT-6.1 Terra, Balanced typing, low effort | 20/20 | 1325 / 1874 / 3081 | 3759 / 866 |
| GPT-6.1 Terra, chat, medium effort | 5/5 | 1842 / 2266 / 2749 | 1572 / 283 |
| GPT-6.1 Sol, Balanced typing, low effort | 6/6 | 1540 / 3005 / 3727 | Unmeasured |
| GPT-6.1 Sol, Deep typing, high effort | 6/6 | 2949 / 3622 / 6981 | Unmeasured |

At the observed [standard short-context prices](https://developers.openai.com/api/docs/pricing/)
of $1 per million input tokens and $5 per million output tokens, **only
the 25 metered Terra calls** total an estimated $0.011076 before credits.
Reasoning is included in output tokens. An earlier batch of up to nine
requests exited with signal 15 before recording its count or results.
Exclude that batch from both the timings and the estimate. Its billing is
unknown. The subsequent runner recorded each start and completion separately.

### Repeatable cases

Use a fresh draft and ask for up to three choices. Use a 5-second deadline
for Balanced and 12 seconds for Deep. Sol used Balanced for the first row
and Deep for the second. Terra used Balanced for all three.

| Cases | Input in order |
| --- | --- |
| 1–6 | `shijian`, `lilunshangbuxing`, `nihoa`, `hashi` after 二つの岸をつなぐ木造の, `arigatou`, `we can` |
| 7–12 | `mingtianxiawu`, `ashitaha`, `Could you send me the`, `shijian` after 请确认会议开始的, `After the rehearsal we can`, `kinouha` |
| 13–20 | `ni`, `wo`, `hai` (Japanese), `yuanzeshangbuxing`, `mingtianxiauw`, `eki`, `shijian` after 在学习中，只有把理论用于, `Please do not approve it unless ` (one trailing space) |

Terra returned 你, 我 and はい first for the three short pause cases.
Those requests took 1536, 1436 and 1440 ms respectively, before adding
the 1000 ms pause. The longer and mistyped readings returned 原则上不行,
你好 and 明天下午. With the two Chinese context snippets, the first
choice changed from 时间 to 实践. Ten of the 20 calls returned a single
usable result, two returned two and eight returned three. Preserve the
provider's order, including when only one item survives validation.

Chat tasks asked for Japanese input, Quick typing and the next page. All
three produced the intended reviewable Lese operation. No operation ran.
Two writing turns requested a Christmas greeting for a friend and a shorter,
more casual version. Both returned text without an operation.

## Failure cases and interaction

The locally installed Llama 3.2 3B served as a fault source. The original
prompt, a temperature control and four experimental prompt variants each
ran eight completions and four chat cases over a workstation loopback
adapter. Examples included a repeated word until truncation, plausible
but incorrect Chinese, an invalid proposal, and a message claiming a
successful change without a proposal. Some prompt variants improved
proposals while breaking writing. None became a production prompt.

The [keyboard regressions](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
use synthetic responses. Check one visible source, retained spelling after
errors, explicit retries, a stale reply between press and release, manual
resumption after switching sources, and a text-only reply without **Apply**.
In a 320 dp portrait window at 1.3× text scale, the second word originally
ended at pixel 303 in a 189-pixel viewport. Stacking the page count and
the available arrow in one 48 dp control left room for both words.
The test checks both hands. These checks do not measure human error rates.

### Local input on a Redmi K50

The Android 14 handset used the online trial, 0.12.2 / build 71, at
1080 × 2400 px and 420 dpi. The in-place update from 0.12.1 / build 70
used the same signer. The installed APK matched the local build
(`3276c09b4a4764e58d0b8f16537acbf0f86dc33f2dd079a67678721ed59b96a4`).
This run preceded the short-window adjustment below.

The owner selected the keyboard. The test required the app's own focused
`practiceField`, the no-personalized-learning flag and the online IME.
It used only the local Chinese keyboard. The spelling `ni` survived
page 1 → 2 → 1. Completing `nihao` and tapping 你好 replaced the spelling
once. Two Backspace taps produced 你 and then an empty field. There was
no live model call on the phone. App switching, actual two-thumb speed,
spoken input and provider billing on the phone remain unmeasured.

### Short portrait windows

An Android 10 emulator capped an oversized display override at 640 × 1280 px.
At 420 dpi this left only about 244 dp of width. The run was interrupted
after several failures. Some cases expected space for a narrower one-handed
layout or a wheel above visible keys, which this window cannot provide.
It also revealed a real problem. Small height forced the whole toolbar
beside the spelling and left no room for local choices with paging.

The new `compactPortraitKeepsTheToolsAndTheFirstLocalChoiceUsable`
test reproduced clipping on Android 15 at 320 × 480 dp. The first
candidate required 210 px in a 151 px viewport. Width now controls
folding independently of the height reserved for the drawer. Below 300 dp,
the hand switch moves into tools. The first choice, both page directions,
the spelling and visible tool icons passed the focused check at both
840 × 1260 and 640 × 1280 px at 420 dpi. The first launch at the smaller
size timed out while binding the initial editor. The unchanged test passed
on a separate launch. These are focused checks, not full 244 dp coverage.

### Final verification

Both full instrumentation runs reported `OK (84 tests)`. The runner
counts the opt-in system night mode test even when its assumption skips
the system toggle. These runs covered 83 active tests per OS. They did
not exercise that toggle.

| Target | Result |
| --- | --- |
| Debug, Online and Preview | Each passed the same 144 JVM tests with no skips. Android Lint reported zero errors and 17, 15 and 15 warnings respectively. |
| Android 10, 320 × 640 dp, English | No instrumentation failures. At 640 × 1280 px and 420 dpi, the separate three checks for compact paging, slow replies across editors and timeout handling passed. |
| Android 15, 1080 × 2400 px at 420 dpi, Simplified Chinese | No instrumentation failures. The keyboard alone measured 865 px high for the ranked fixture, down from 981 px at the same dimensions. Write with an adopted choice measured 991 px, down from 1105 px. |
| Android 15, 320 × 640 dp, English, 130% text | 20/20 focused tests passed together, including both hand positions. |
| Android 10, process restart | A separate temporary debug probe selected Local, started a new process, observed the local row, switched to AI and confirmed AI in a third process. The three process IDs differed and the synthetic provider received zero requests. The ordinary test APK was rebuilt and matched its original bytes. |

An initial Android 15 baseline run failed the page check after rotation
and a detached pointer release. Three isolated reruns passed before the
change. The final suites passed the same check without a longer timeout.
The original intermittent failure remains unexplained.

The final personal APKs contain ARM64 and x86-64 binaries. Both were
installed on the disposable Android 10 emulator. Each registered and
launched, switched from English to Chinese and repeated the local
`ni` → page 2 → page 1 → `nihao` → 你好 → 你 → empty sequence.
Neither was published. Internet permission is present only in Online.

| Trial | SHA-256 |
| --- | --- |
| Online | `0d135ad05ce89cab872f3f18d95fe349e6c9f34ac576f9c8c21bef17b87b56a7` |
| Offline | `127c2e7a6314e775a33a6455e51b98fd1d60f552d78e65fa2e0dcfc0b736eabb` |
