# From a model reply to a keyboard choice

27–28 December 2026 · Local changes over `e920866` (0.12.4). Nine
synthetic drafts went through the Linux model adapter. Android received
recorded results in isolated debug editors. There was no phone, cloud
service, microphone or personal editor in this run.

## What a person can do

If the AI choices miss, tap **Local** without retyping. In this exercise
`nihoa` then offered **你好** next to the spelling. Tapping it inserted
the word once. With `xieixe`, Enter kept the letters even when **谢谢**
was available. No local repair changes an AI result or submits a draft.

Two of the [earlier K50 examples](android-live-input.md#fixed-cases),
`nihoa` and `mingtianxiauw`, previously had no useful local choice.
This check covers the two spellings on emulators only.

## Live generation on Linux

The existing local Ollama service ran `llama3.2:3b` (Q4_K_M, tag digest
prefix `a80c4f17acd5`). A loopback recorder checked each synthetic request
against a dry run before forwarding it once. It allowed only the installed
local model, with no credentials, proxy, redirects or retry. The client
used [Suzaku's HTTP adapter](../../../src/model/transport.rs), sentence
continuation, empty conversion and context, two choices, temperature 0.4,
a 2,048-token window, at most 256 generated tokens and a 5,000 ms deadline.

All nine generations finished at the provider, including the late first
one. The provider reported 1,744 prompt and 175 generated tokens. The API
cost was **USD 0** for every row. Local hardware costs were not estimated.
Cloud balance, access, pricing and rate-limit headroom could not all be
confirmed. The exercise made zero billable calls.

The first time is the client wait. The second is when the recorder finished
reading the provider's reply, both in milliseconds. The marker ␠ denotes
one final space in the input. Token counts are prompt / generated.

| # | Input | Client / provider ms | Tokens | Provider choices in order | Adapter outcome |
| --- | --- | ---: | ---: | --- | --- |
| 1 | EN `could you send me the` | 5,003 / 8,597 | 189 / 19 | could you send me the document · could you send me the file | Timed out |
| 2 | ZH `mingtianxiawu` | 2,897 / 2,892 | 200 / 18 | mingtianduiwu · mingtianxiawu | No usable choice |
| 3 | JA `arigatou` | 2,600 / 2,597 | 195 / 13 | おめでとう · お礼 | Both available |
| 4 | EN `we can meet␠` | 928 / 924 | 187 / 14 | we can meet up · we can meet again | Both available |
| 5 | ZH `nihoa` | 867 / 864 | 196 / 13 | ni hua · ni hua | No usable choice |
| 6 | JA `ashitanokaigi` | 1,533 / 1,528 | 195 / 25 | あしがたの丘に会い · あしがたの丘に会う | Both available |
| 7 | EN `please do not send it until␠` | 1,504 / 1,501 | 190 / 24 | please do not send it until we have reviewed it · please do not send it until further notice | Both available |
| 8 | ZH `wyzg` | 1,977 / 1,974 | 197 / 32 | wú zǔ gāo · wú zǔ gāo (wú zǔ gāo) | No usable choice |
| 9 | JA `otsukaresama` | 1,194 / 1,188 | 195 / 17 | おつかれさま · おつかれ様 | Both available |

Loading took 5,526 ms on the first request. The recorder kept observing
after the adapter timed out. The eight warm calls had a median client wait
of 1,519 ms. Responses 3 and 6 satisfied structural checks but missed the
intended Japanese readings. A syntactically usable reply can still be
wrong. These examples exercise a small local model and say little about
a different model or the quality of typical user sessions.

## Keyboard replay

The replay typed one letter at a time, spaced 55 ms apart after each
key handler. It injected the adapter outcome after the recorded provider
delay, rounded up to the next millisecond. For case 1 the worker returned
the original late text so that the keyboard had to discard it itself.
Each test used a new synthetic editor, checked that the composition was
intact before selection, and read back the committed text and caret.
There was exactly one simulated generation per draft, no editor action
and no write to the second editor.

A script chose targets after reviewing the recorded replies. The counts
describe choices confirmed in the editor. They are not a user acceptance
rate. A review includes opening the wheel, choosing an alternative when
necessary and applying it. Local includes the source switch.

The Android 15 baseline exercised seven choices (three AI, four Local).
Case 5 had only `nihoa` in the strip. The same exercise after the local
change inserted eight choices (three AI, five Local) on Android 15 and 10.
The remaining draft in row 1 stayed editable even after the reply arrived.

The final replay used the same debug APK on both guests. The last
column runs from the end of the final 55 ms pause to observing the first
AI suggestion, empty result or timeout. It includes the trigger delay
and test overhead. The individual timings cannot establish which device
would feel faster.

| # | Adopted source and slot | Read back from the editor | Actions after typing | Android 10 / 15 ms |
| --- | --- | --- | ---: | ---: |
| 1 | None, switched to Local | `could you send me the` composing | 1 | 5,498 / 5,656 |
| 2 | Local 1 | 明天下午 | 2 | 3,462 / 3,534 |
| 3 | Local 1 | ありがとう | 2 | 3,170 / 3,193 |
| 4 | AI 1, review | we can meet up | 2 | 1,323 / 1,366 |
| 5 | Local 2 | 你好 | 2 | 1,586 / 1,682 |
| 6 | Local 1 | 明日の会議 | 2 | 2,039 / 2,263 |
| 7 | AI 2, review | please do not send it until further notice | 3 | 1,842 / 1,849 |
| 8 | Local 2 | 无欲则刚 | 2 | 2,669 / 2,655 |
| 9 | AI 1 | おつかれさま | 1 | 1,704 / 1,728 |

On each guest, one of the eight insertions took one action, six took
two and one took three. The last involved opening the wheel, switching
to the second ending and confirming it. These counts start after typing
and include the final choice. They exclude the separate keep-editing
case and do not estimate how long it takes to decide.

## Can the thumb reach the correction?

The first debug build with the new Chinese lookup still left the
alternative outside the clear portion of the strip on narrow screens.
The [strip](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateChips.kt)
now gives a plain two-choice spelling pair its own
[width budget](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuLabelSizing.kt).
Keep both words complete when possible. On a compact keyboard, leave
the ranks in the accessibility labels. Shorten the middle of the first
chip only when that makes the second one fully visible. Otherwise leave
scrolling available. The review screen always has the full text.

Type `nihoa`, `mingtianxiauw`, `yuanzeshangbuixng`, `wuyuzegnag` and
`enviornment` in Local mode, in full, left and right layouts. For each,
require an unscrolled strip, an uncut second label and a complete target
inside the edge fade. When visible, press and release that chip and read
back the exact replacement. Otherwise finish the literal. No editor
action or model request was allowed. Each row covers 15 placements.

| Debug guest and text scale | Second choice clear before sizing change | Clear and selected after | Full spelling shown after |
| --- | ---: | ---: | ---: |
| Android 10, 320 × 640 at 160 dpi, English, 100% | 4 | 15 | 12 |
| Android 10, same screen, 200% | Unmeasured | 15 | 13 |
| Android 15, 1080 × 2400 at 420 dpi, Chinese, 130% | 15 | 15 | 15 |
| Android 15, same screen, 200% | Unmeasured | 15 | 15 |

Only `yuanzeshangbuixng` needed abbreviation. The
[gesture regression](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeCandidateCases.kt)
also verifies accessible numbering, opens a shortened spelling in full,
cancels review, deletes and retypes the last letter, then picks **原则上不行**.
The two layouts at 200% each passed 35 focused candidate, overlap and
smart session checks. No physical device was involved.

## Seeing the added words

Replay 1 exposed a second issue. Switching to Local brought up
`could you send me the details`, but almost all the visible text repeated
the draft. In the 320 dp guest the second button ended at pixel 385,
well beyond the 194 clear pixels. The
[candidate state](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidates.kt)
now identifies a plain second choice that extends an exact multiword
spelling at a word boundary. If it won't fit in full alongside a minimum
touch target, show the new words when they fit. Otherwise keep scrolling
available. The candidate still carries the complete text and slot.

On Android 10 the strip showed **…details**. Tapping it opened the full
sentence for review. In the wider Android 15 guest the whole second choice
fit. Both preserved the space in `the details` on insertion. The new
regression first treated any ellipsis as a failure, then required a visible
space that Android trimmed immediately after the ellipsis. It now checks
the entire target rectangle, line bounds, every added letter, accessible
label, preview when abbreviated and exact editor text. That same test APK
still failed at 385 pixels on the prior build. Each guest passed the two
new layout checks at 100% and 200% font scale. The first 200% API 35 run
ended with status 143 and no verdict. A fresh guest passed both checks
with the same APKs. No timeout or product expectation changed.

In a separate replay of the same timeout, we intentionally chose Local
slot 2 before the late AI reply. The narrow Android 10 guest took three
actions (switch, preview, use). The Android 15 guest displayed the full
choice in two actions (switch, tap). Both kept `could you send me the details`
and its final caret after the late reply. Neither sent an editor action,
touched the other field or invoked the model again. The original row 1
remains the keep-editing case.

## Comparing two AI endings

In replay 7, selecting the second ending initially left only
`please do not send it until` in the center of the wheel. The selected
sector had changed and the complete payload was correct. On Android 10
the line containing **further notice** covered pixels 36–54. The opening
viewport covered 0–36. A new
[regression](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeContinuationCases.kt)
failed on those exact bounds before the fix. The test APK was identical
before and after. The [wheel](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuContinuationFan.kt)
now clamps the desired line top to the maximum scroll offset in pixels.
Rounding that limit down to the previous line had hidden the first new
word when the final line fit exactly.

We replayed seven pairs of choices. Three used the alternatives from
requests 1, 4 and 7, this time injecting a prompt answer even for case 1.
The others exercised Chinese, unequal endings, long sentences and extra
spaces. Before each action, attach a draw observer. On the first frame of the
selected text, measure the line of the first non-blank
character after the shared prefix. Repeat immediately after a
slide to the other sector, before automatic scrolling starts. Both edges
of that line must be inside the viewport. Open **Full text** at the start,
then adopt and read back the complete second choice in the same editor.
No additional generation ran.

| Guest | Visible before | Visible after |
| --- | ---: | ---: |
| Android 10, 100% | 8/14 | 14/14 |
| Android 10, 200% | 10/14 | 14/14 |
| Android 15, 100% | 14/14 | 14/14 |
| Android 15, 200% | 9/14 | 14/14 |

A preliminary check sampled after the click returned. It saw 55/56
on the revised APK. One Android 15 double-size reading was four pixels
into the first new line of the longest English example. Its timing
relative to first draw is unknown. Repeating both builds with a
first-frame observer gave a scroll offset of 166 at the line top. On
the revised build it moved to 173 after 1,056 ms. The permanent test
checks the first drawn frame even if a click returns after scrolling
has started.

All 56 before/after pairs had identical line breaks, viewport size and
line positions within the text. The comparison measures where reading
begins. It says nothing about reading speed, grip comfort or how often
a user would adopt the suggestion.

## Checking the dictionary change

The [keyboard session](../../../src/ime/offline.rs) tries a single
neighbor swap only if the entire normal list consists of the typed
letters. The [lookup](../../../src/languages/chinese/whole.rs) indexes
dictionary readings once. It never stores drafts. It excludes mandatory
separators, single syllables, non-Han or misaligned readings, and inputs
outside 5–32 lowercase ASCII letters. Two possible readings mean no
suggestion, including `sihjian` (multiple readings for `shijian`) and
`fayni` (both `fayin` and `fanyi`). `teal` illustrates the short-input
risk, since a swap can spell `tela`. The second chip never takes over
Enter. Local choice and AI ranking remain independent.

For an independent comparison, strip the apostrophes from the 3,466
embedded Chinese readings and whole phrases. Generate every single
adjacent swap of different letters for aligned multi-syllable readings
that allow joined spelling. Deduplicate by input, retaining the target
set. Include compact spellings, all nonempty proper prefixes, supported
initials and the lowercase ASCII English words as controls. Sort the
union and write one LF-terminated spelling per line. The input SHA-256 was
`47b124af57682eb902874a22cdff7c55c2010fe6e2ee85b521b16fee7ba390c7`.

| Input group | Distinct spellings | Result |
| --- | ---: | --- |
| Swaps with a unique match and only the literal on the original page | 29,599 | Appended one choice, 29,187 words and 412 sentences |
| Swaps outside the length range | 250 | Unchanged |
| Eligible lengths with ordinary candidates | 550 | Unchanged |
| Eligible lengths with ambiguous answers and only the literal | 184 | Unchanged |
| Controls, including 28 also in the swap set | 26,963 | Unchanged |

For each of the 57,518 distinct inputs, clear the session, replace the
spelling once, compare the full ordered list of texts and kinds, then
commit without selecting. The literal was delivered exactly once. The
existing English-only policy had identical results for every input.
These are generated cases with known source readings. They cannot
estimate how often real typos occur, how often a guess is wanted, or
the effect of a different set of optional packs.

To check actual edit sequences in the Rust editor, replay the 29,599 new
choices letter by letter, 369,343 forward edits in total. For each draft,
delete the last letter and try the previous choice. All stale attempts
failed without producing text. Retype the letter and make a fresh choice.
Each returned exactly one correct replacement and no second commit. After
detaching, the editor rejected the same choice. This exercises the shared
editor boundary. The Android checks separately verify delivery to a field.

### Separate pack check

Three fresh Linux processes used a temporary registry with all eight
shipped Chinese packs enabled, all disabled, or no packs. Initialize the
catalog before warming the engine. For each of the 272 compact readings
and 3,347 distinct in-range swaps, compare the touch session with an
English-correction-only session. Commit the literal and, where there is
a new choice, retype and select it. Check for exactly one commit each time.

The first comparison incorrectly counted duplicate definitions such as
**参考文献** twice. The [catalog](../../../src/lexicon/packs/catalog.rs)
merges identical readings. Of the 272 definitions, 255 added new entries
and 17 repeated existing ones. After accounting for those duplicates,
the independent lookup matched every result. Disabled and empty registries
produced identical ordered text and kind lists for all 3,619 inputs.

With the packs enabled, 3,179 swaps gained a pack suggestion, including
`xingkongguanec` → **星空观测**. Four lost the previously unique
**月初** guess because **月出** became possible too. Both remain
available for the correct spelling `yuechu`. The
[pack regression](../../../tests/offline_pack_quality.rs) exercises the
new, repeated and ambiguous cases in the historical sixteen-pack cohort.
This checks the shared engine. It does not exercise a phone pack installer.

## Moving setup off the first miss

The [Android worker](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuLanguageWarmup.kt)
now prepares the compact reading keys after the ordinary Chinese lookups.
The index contains dictionary references and letter keys only. Other
languages do not initialize it. A first lookup can still wait if it races
the worker.

On the same Linux machine, alternate two unoptimized Rust builds after
adding the correction, one with lazy initialization and one with the
worker preparation. Use 24 fresh processes per build. In each process,
create a Chinese touch session and time `warm_language` to completion.
Type `nihoa` incrementally and measure the final edit. Clear and repeat
three times. Check that the second choice is **你好** every time.

| Median elapsed time in ms | Lazy | Prepared |
| --- | ---: | ---: |
| Language preparation | 15.134 | 18.546 |
| Final key, first miss | 3.394 | 0.058 |
| Same key, later trials | 0.056 | 0.057 |

Preparation absorbed the indexing work. These measurements exclude
Android rendering, the editor connection and model waits. They cannot
predict end-to-end latency on a phone.

## A Linux regression found during verification

The first full-feature library run had 1,115 passes, one failure and
three ignored tests. The failing
[LeseLang test](../../../src/leselang/transport.rs)
was `failed_worker_cannot_leave_a_helper_which_closed_protocol_pipes`.
It read `/proc/<pid>/stat` while its helper disappeared and got
`ESRCH`. In eight controlled trials, opening the test child's status file,
waiting for exit and reading the open file produced `ESRCH` every time.
Reopening the path returned `ENOENT`.

The new test failed with the original error before the fix. The test
observer now rechecks the path after `ESRCH` within the same one-second
deadline. It still requires a missing path or an exited state. A scripted
read sequence includes a running state between the two errors to catch
premature success. The 27 transport tests passed. Forty additional passes
of the two real process cleanup tests and the scripted case also passed.
Production worker behavior did not change.

## Linux input checks

Both default and inline preedit passed all four partitions of the
[private IBus suite](../../../scripts/test-linux-ci.sh). A fresh session
bus, IBus socket and temporary profile kept the desktop session out of
the test. A local fixture served model responses. No further generation
took place.

For each preedit setting, the [fallback cases](../../../scripts/test-native-sync.py)
used 20 English, 20 Chinese and 13 Japanese drafts. Each ran once with
HTTP 503 and once with a timeout. In all 106 cases per setting, local
words and sentences stayed selectable, undo restored the spelling, and
Space and Enter preserved the expected text. The same suite checked
nine ways of interrupting a pending request, including editing, switching
languages and pressing Escape. In all nine the obsolete connection closed
before the fixture replied. This checks client cancellation only. It
cannot establish whether a remote provider would stop work or charge
for a request.

Separate private sessions passed 14 offline pack workflows and the
custom shortcut suite, including ten long English and Chinese editing
flows. These checks cover Linux behavior independently of the Android
touch keyboard's optional second choice.

## Final checks

The full Rust run used one build job, one test thread, a temporary home
and offline dependencies. The basic profile is a separate check that
overlaps with the full run. Keep their counts separate. The Linux UI
checks ran on a private virtual display and session bus.

| Check | Outcome |
| --- | --- |
| Rust, no default features | 1,132 passed, 3 ignored |
| Rust, all features including doctests | 3,876 passed, 43 ignored, 155 groups, zero filtered |
| Linux panel, isolated UI | 26 passed |
| Rust formatting and strict Clippy | Passed both Linux profiles and Android arm64 and x86-64 library checks, including the test profiles |
| Android Debug, Online, Preview | Each built with both ABIs and passed the same 218 JVM tests |
| Android lint | Zero errors. The three variants still reported 14, 12 and 12 warnings respectively. No finding was in the changed Kotlin files. |
| Android 10, English, 100% and 200% | 264 passed at each scale, including switching the system theme in the same editor |
| Android 15, English at 100% and Chinese at 200% | 263 passed and one skipped at each scale. The runner only enables the system theme switch on Android 10. |

The four full emulator runs used identical application and test APKs.
Each run accounted for the same 264 test names, including all four new
checks for the local switch, spelling, English ending and wheel. The
Preview manifest has no Internet permission. Only Debug was installed on
disposable x86-64 guests. No handset, physical touch, paid service or
end-to-end mobile model latency was tested here.

Earlier local attempts at the Gradle matrix, a keyboard replay and the
basic Rust run ended with status 143. The Gradle daemon reported a client
disconnect. The termination cause is unresolved. Those attempts do not
count as passes. The successful builds used a single worker, two active
JVM processors and a smaller heap. The final Android debug APK matched
the one used for the replay, including after the Linux test-only edit.
