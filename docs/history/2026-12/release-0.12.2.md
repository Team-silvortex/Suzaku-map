# 0.12.2 source preparation — 2026-12-24

[0.12.2 / build 71](../../releases/0.12.2.md) follows
`c86e53eaf824781ae0a7b366670d55bdcd6c0dd9`. The published Linux Alpha
remains [0.12.0](../../releases/0.12.0.md).

## Before the version change

The [conversion checks](../../../android/README.md#conversion-checks-on-2026-12-24)
and [daily input checks](../../../android/README.md#daily-input-checks-on-2026-12-24)
used development builds that still reported 0.12.1 / build 70.

- On a Redmi K50 running Android 14, the keyboard offered **你好** for
  `nihao` in an empty Gemini field. The spelling was cleared without
  sending a message. The practice editor exercised both sticker tabs,
  the text alternative and the assistant entry points. The phone kept
  its existing microphone permissions and received no provider key.
- A separate Android 15 test app accepted a single 512 × 512 PNG and
  released its read access. When the app declined the image, inserting
  the text alternative required a second explicit choice. Synthetic
  speech covered revisions and cancellation. The narrow layout adjustment
  was tested on emulators after the phone session.
- The workstation made 37 requests with synthetic text. Of these, 28
  returned usable responses, eight reached a local deadline and one
  unsupported configuration returned HTTP 400. These results describe
  the workstation connection only.

## Source version

The Cargo manifest and lockfile, Android app and both macOS bundles use
0.12.2. The Android version code and both macOS build numbers are 71.
The version step changed eight values across the five files. The two
Android trials retain separate application IDs.

## Android build 71

An initial build and host lint run both ended with status 143. The logs
showed Cargo waiting for file locks. They did not establish why the
processes stopped. The counts below come from completed runs.

Debug, Online and Preview each passed the same 139 JVM tests across 24
test classes without failures or skips.
Android lint initially identified five new warnings. The suggestion rail
now positions its preview between the icon and the count without nested
layout weights. The keyboard applies its content capture setting to the
whole dock on supported versions. Context labels use plurals.
The final run found no errors and reported 17, 15 and 15 warnings
respectively. Those lists matched the pre-version reports. Strict
Clippy passed for all four Android targets in both the development and
test profiles.

The Online and Preview APKs each verified against the corresponding
build 70 trial certificate. Both included identical ARM64 libraries
and identical x86-64 libraries across variants, with 16 KiB alignment.
Each library exported exactly the 34 native bridge and 10 offline
pairing methods declared in the Android source.
Both bundles keep English and Simplified Chinese in the base module.
Only Online declares Internet access. Both disable cleartext traffic
and backups. The sticker provider is private with per-URI grants.
Neither APK was installed on the K50 or published during this check.

### Two keyboards, two Android versions, 2026-12-26

The signed Online and Preview trials each launched and registered as
keyboards on Android 10 and 15 emulators. An immediate check after one
installation ran before the keyboard appeared in Android's list.
Subsequent checks waited for the exact service name. Neither trial had
camera or microphone permission.

A separate disposable app with no requested permissions exercised both
installed keyboards on each emulator. All four combinations passed.

1. Type `ni` in the first field. Open **Write**, type `hao` and choose
   **你好**. The receiving app must still have `ni` under composition.
2. Tap **Insert**. The first field must contain **你好** exactly once,
   with no active composition.
3. Focus the second field with suggestions disabled. The assistant
   must stay hidden. Convert `nihao` and `nihongo` locally. Check for
   **你好日本語** in the second field and **你好** in the first.

The first Android 10 attempt stopped when the temporary editor called
an Android 11 content capture method. Adding the same API level check
that Suzaku already uses fixed the editor. The trial APKs stayed
unchanged. Both emulators returned to their original keyboard.
No model credentials or customer input were used.

## Keyboard checks

The Android 15 emulator ran 77 instrumentation cases. The default run
passed 76 and skipped the opt-in system theme switch. In the restart
case, the app started a new connection with `ni` under composition.
The keyboard recovered the spelling, accepted `hao` and offered **你好**.
The receiving field contained **你好** once. Switching to another editor
with the same text did not transfer the composition.

The separate Android 15 system theme test passed with the same binaries.
The emulator's status bar command placed the dark theme tile first after
a direct settings change failed to expose it. The test preserved the
left-hand layout, spelling and second candidate page across theme changes.
The original theme and tile list were restored.

The first narrow Chinese run stopped during case 19 of 35. The emulator
and its runner both exited with status 143. No failing assertion was
reported before termination. This partial run is excluded from the results.
On a fresh emulator, the full 35-case selection passed in Simplified Chinese
and again in English at 320 dp wide and 130% font scale. The checks covered
the saved-key tabs, typing and chat controls, long drafts, preview layout
and cancellation. The debug and test APKs matched the first run byte for
byte by SHA-256.

### Narrow screens and rotation, 2026-12-26

The first Android 10 run passed 75 of 77 cases. On a 320 dp phone,
the second candidate for `he` extended from 85 to 136 px in a 108 px
viewport. Its center at 110.5 px was out of reach. The rotation test
also expected a 326 px portrait workspace to keep its full height
while the smart row folded away. In landscape the four key rows still
measured 33 px each, but the 278 px keyboard left little space for the
field above it.

Both failures reproduced independently. Short choices now use less
padding and the local panel shortcut stays fixed as the pager appears.
Landscape writing puts the actions beside the draft. The new check
requires both short choices to fit completely before a touch. It also
compares the landscape layout with the ordinary two-row keyboard at
minimum key size. Opening and closing the reader must preserve the
keyboard bounds and must not trigger a request. Both focused cases
passed on Android 10. With the updated APKs, the default suite on
Android 15 passed 76 cases, including the same two layout checks.
The system theme test requires a separate opt-in.

At 320 dp and 130% font scale, inspection of the Chinese interface
identified two more layout issues. The number key label occupied all
108 px of its button. A one-line draft occupied 168 px because the
invisible instructions still wrapped, causing 18 px of unnecessary
scrolling in portrait and 52 px in landscape. Three new assertions
failed on the original APK. Multi-character labels now scale within
their caps and only an empty draft has a hint. All three focused
cases passed with the updated keyboard. Short drafts stayed at zero
scroll offset in both orientations.

Three additional rotation cases failed on the narrow Android 15 display.
One portrait keyboard measured 86, 86, 86 and 23 px for its four rows
before the first key. The missing 63 px matched the navigation inset.
The keyboard now reserves space at attachment and rechecks the layout
when the inset changes after measurement. The test checks every row
before rotating. Keyboard settings now put the three common switches
in two rows with 48 dp touch targets. The test checks both the controls
and their labels without scrolling.

The third failure involved the second editor in the debug app. A request
to scroll to its caret still left the editor out of view. Wrapping the
form so that system bars sit outside its scrollable area fixed the host
layout. All three tests then passed, including conversion of `nihao`
and `nihongo` with predictions off. A receiving app still manages its
own scrolling.

With the keyboard docked left, the first two Chinese choices on page
two of `ni` needed 361 px in a 283 px viewport. Tightening the padding
and reducing just the slot numbers brought that down to 303 px. The
viewport was still 283 px wide. The page counter retained a second
minimum width from the layout. Adjusting both minimums and shortening
the scroll fade kept both **你们** and **牛奶** visible without reducing
the word size or the paging buttons. The check now covers the right
edge of the second touch target and the text inside it.

One combined run ended after case 32 when the emulator exited with
status 143. Two focused runs after updating the debug package timed
out before the first blank editor displayed candidates. A separate
probe observed the selected service unbound at first and bound later.
That observation alone does not establish why the other runs timed
out. Neither the timeouts nor the interrupted run count as passes.

### Final emulator checks

The final build produced the same debug and instrumentation APKs as
the last layout build, verified by SHA-256. Android 10 passed all 77
cases on a 320 × 640 dp emulator, including the system theme switch.
On the standard Android 15 display, one runner stopped before installing
the application. The completed run passed all 76 default cases. The
separate opt-in test passed after correcting the test command's quoting
of the emulator's tile list. The original theme and tiles were restored.

At 320 × 640 dp and 130% font scale on Android 15, a reporting error
interrupted the collection of images after a complete Chinese run.
The original runner output recorded 76 passes and the opt-in skip.
After fixing the reporting script, fresh English and Simplified Chinese
runs each passed all 76 default cases. Each used the same APK pair as
the standard display. The four final runs produced 126 keyboard images,
checked for complete PNG data. These are repeated measurements of the
same suite across configurations. They do not establish performance
or compatibility on a physical phone.

## Model ordering and short conversions

The workstation made a further 24 OpenAI requests through the mobile
prediction adapter, using only synthetic input. The first comparison used
three readings with two models. Before the prompt change, four calls
expanded the input into longer phrases and two reached the five-second
deadline. None placed the expected short conversion first.

The same cases with the final prompt produced the following first choices.
Times include the request and response on the workstation.

| Reading | First choice on both models | Sol | Terra |
| --- | --- | ---: | ---: |
| `lilunshangbuxing` | 理论上不行 | 2,588 ms | 3,734 ms |
| `nihoa` | 你好 | 1,740 ms | 1,284 ms |
| `mingtianxiauw` | 明天下午 | 2,150 ms | 1,480 ms |

Nine intermediate requests checked the revised instructions and ambiguous
spellings. Three final ambiguity checks used `shijian`, `yijian` and
`xiangxiang`. For example, the final response for `shijian` contained
时间, 实践 and 事件, in that order. The transport tests deliberately reverse
the order of valid alternatives to catch accidental local reranking.
The client still checks limits, removes duplicate or malformed choices
and protects literal prefixes. The local word lists did not change.

In all, 22 of the 24 calls returned usable results. The two timeouts
do not establish billing status. These observations describe a small
set of inputs on one connection. They cannot predict general accuracy
or the time from a phone keystroke to a visible suggestion.

## Context from Write

Four additional calls to Sol used the current mobile adapter, one request
per row, with a five-second deadline. The excerpts were synthetic. The
two Japanese examples included a longer paragraph selected by the writer.
No candidate contained the entire earlier passage.

| Reading | Excerpt ends with | Scope | Characters sent, including the reading | First choice | Response |
| --- | --- | --- | ---: | --- | ---: |
| `shijian` | 请确认会议开始的 | Recent | 25 | 时间 | 3,070 ms |
| `shijian` | 这起突发 | Recent | 11 | 事件 | 2,353 ms |
| `hashi` | 川の両岸を結ぶ木造の | Whole draft | 282 | 橋 | 1,730 ms |
| `hashi` | 食卓に並べられた茶碗と一膳の | Whole draft | 273 | 箸 | 1,620 ms |

These cases check whether changing the context can change the first
choice for the same reading. They bring the total for the new reading
and context work to 28 requests. The earlier 37 calls were separate.

The emulator used a local provider fixture. It started with unrelated
text in the receiving app, prepared a 286-character draft inside the
keyboard and compared the highlighted excerpt with the outgoing values.
The default sent 249 characters of earlier writing and seven letters
of Pinyin. Choosing **Whole draft** included the full 279-character
prefix. **Continue** used the chosen conversion with that same prefix.
The other alternative and the original editor text were absent from all
five calls. Changing editors restored **Recent**. The editor stayed in
place when expanding the reader after the layout fix included the
hidden keyboard drawer's margins.

Switching back to **Recent** while a request was pending retired the
answer. Replacing the typing grant also restored **Recent**, kept the
draft and waited for a new tap before sending any text.

## Draft capacity

Two regression tests failed before the fix. Rejecting an oversized choice
could mark a draft as full with one character left. When all valid
suggestions exceeded the remaining space, the keyboard reported an
empty response. The workspace now measures the actual text, keeps whole
choices that fit in provider order and explains when none fit.

In a separate emulator check, a local fixture supplied the first 95
characters and 25 more rounds of 160 each. With 4,095 characters in
the draft, the keyboard declined an oversized reply and then offered
the one-character ending from a new request. Typing past the limit
left the draft intact. Backspace and undo recovered both lengths.
Only the final **Insert** transferred the 4,096 characters to the app.
No network calls were made in this check.

## Shared engine

An earlier run failed the sentence continuation prompt check. The revised
instructions retain that task and allow a short standalone conversion.
A separate run of `recommended_packs_preserve_old_and_new_candidates`
did not receive a child process's success marker. The temporary volume
also reached its quota during that run. The cause of the missing marker
was not established. The focused rerun and the subsequent full runs
passed without changes to the test or its thresholds.

The final full run passed 3,920 tests in 200 distinct groups, including
documentation tests, with 43 explicitly ignored and none filtered out.
The separate build without default features passed 1,120 tests with
three ignored across the library, CLI, macOS host and Lese worker tests.
Clippy passed with warnings denied for all host targets, with all features
and with the default features disabled.

Linux checks ran under private desktop sessions with temporary user
directories. All 26 isolated UI tests passed with Mesa software rendering.
The native IBus suite passed with both regular and inline preedit, including
the HTTP fallback cases. The custom shortcut, offline pack and pending
settings checks also passed. The four native binaries had the same hashes
before and after these checks.
