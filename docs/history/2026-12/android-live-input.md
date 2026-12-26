# Comparing Chinese initials and live typing on the Redmi K50

26 December 2026 · [Android keyboard](../../../android/typing.md) · [Feature map](../../functional-network.md) · [Voice exercise](android-voice-entry.md)

## What changed

The local engine used to leave `wyzg` and `wu'yu'ze'gang` unconverted.
Local Pinyin now offers **我要这个** and **无欲则刚** for `wyzg` alongside
the original letters. Tap a reading to adopt it. AI mode keeps the
provider’s order. Switching back to AI leaves this draft in manual mode.

The [index](../../../src/languages/chinese/whole.rs) derives initials from
aligned syllables in the active catalog and the [whole-phrase supplement](../../../data/lexicons/zh-Hans-phrases.json).
The 3,442 existing base readings stay in place. The 24 new whole readings
match complete spellings without changing how longer inputs are split. An exact phrase
wins over shorter pieces, including **马到成功** over **吗到成功**.
The [keyboard regression](../../../tests/offline_vocabulary_quality.rs)
covers selection, spelling and boundaries. The [pack regression](../../../tests/offline_packs.rs)
checks that enabling and disabling a pack controls `xkgc` → **星空观测**.

## Choosing a mode

For bare initials such as `wyzg`, Local put both readings on the first
page. With shopping or quotation context in Write, both AI settings
put the intended reading first. Both also recovered **你好** from
`nihoa` and **明天下午** from `mingtianxiauw`. Local kept the letters.
Balanced and Deep each found a target in 14 of 17 matched examples.
Deep took longer in 15 of those 17 pairs, so this exercise gives little
reason to spend the extra time on every short spelling.

Across 138 live dispatches the keyboard received 110 completion results
and 12 assistant responses. Four requests timed out in the UI, 11 were
interrupted deliberately and one stopped when the app left the foreground.
Local checks made no requests.

## Test boundary

- Redmi K50, Android 14, ARM64. Local work over `e86b7bf`, version
  0.12.3 / build 72. Test APKs carried a temporary unexported activity
  with two synthetic fields, a foreground check and a fixed input list.
  These checks exercise the phone IME, Android networking and the real
  configured OpenAI service. The test harness is absent from ordinary builds.
- The phone used its existing credential through the application.
  Session-only grants covered fixed samples in the exercise. The ordinary
  completion and chat switches stayed off. The harness did not read
  personal chats, record speech or persist a new model choice. It checked
  ranks, lengths and adoption in memory. No raw provider replies appear here.
- Key controls were activated in code with 54–115 ms gaps. Chat supplied
  the fixed questions directly to the assistant composer and used its
  send control. This does not measure finger accuracy, audio recognition,
  or the time until the first pixel is lit.
- A dispatch counts at the native call boundary, including cancellations.
  The phone cannot establish whether a server finished or billed a request.
  The bounded deadlines include credential access. Times to a usable choice
  also include any typing pause and sampling delay.

## First run · 100 dispatches

The phone used `gpt-6.1-terra` with the Chat Completions interface.
Typing used Low effort and a 5 s request deadline by default. The
assistant used Medium. The first four operations timed out in the UI.
The native client reported two timeouts and two cancellations. DNS worked
but the TCP check stalled before TLS. After the owner enabled their VPN,
the connection and certificate check succeeded. The app now points to
per-app routing when explaining a timeout. The check did not change DNS,
TLS or the device proxy.

| Dispatches | Exercise | Observed outcome |
| --- | --- | --- |
| 1–4 | Initial connectivity | Four timeouts in the UI |
| 5–84 | Regular input, interruptions and chat | 59 adopted choices, 9 interrupted requests, 9 chat turns and 3 settings previews |
| 85–99 | Experimental prompt for ambiguous initials | 15 adopted choices, including three misses on bare `wyzg` |
| 100 | Original prompt restored | One adopted choice with **我要这个** first |

### Typing with the regular prompt

The time in the next table runs from the return of the last synthetic key
handler to the first observation of suggestions for that exact draft.
The exercise polled about every 22 ms. The last column measures only the
native request. P95 uses the nearest rank.

| Language | Completed | Median (ms) | P95 (ms) | Native median (ms) |
| --- | ---: | ---: | ---: | ---: |
| Chinese | 25 | 2,955 | 4,789 | 2,156 |
| English | 17 | 3,092 | 3,930 | 2,355 |
| Japanese | 17 | 2,247 | 4,043 | 1,502 |
| All | 59 | 2,886 | 4,045 | 2,148 |

- Each adopted value matched the displayed first choice. There were 32
  direct selections and 27 wheel confirmations. In two Write examples
  the change stayed in the workspace and the target field remained empty.
  A loose marker check hit 57 first choices. Two English prompts,
  `i will be there in` and `could we move the meeting to`, kept the
  prefix but missed the expected markers. These checks say little about
  style or how often a person would choose the result.
- During 1,085 simulated key actions the longest synchronous handler took
  25 ms. Three edits replaced an in-flight request with a new draft. Only
  the replacement was adopted in each language. Three target changes
  left the next field empty at 1,430 ms. Three erasures retained the
  shortened spelling at 1,670 ms. The six edit handlers took 6–8 ms.
- Three conversations of three turns each covered a Chinese holiday
  greeting, an English coffee invitation and a Japanese lunch invitation.
  Each conversation had 0, 2 and 4 previous messages on successive sends.
  All nine replies met the sample markers, with median 2,318 ms and
  maximum 2,858 ms. Each of three settings requests produced a review
  card with three changes. None was approved or applied.
- The experimental instructions encouraged more readings of initials.
  Across three bare `wyzg` probes neither intended phrase appeared, even
  with one deeper request. The original prompt returned **我要这个** first
  in 4,995 ms before the change and 3,893 ms after restoring it. The
  experimental prompt was discarded. The samples do not establish how
  either prompt behaves in general.

## Second run · Local, Balanced and Deep

The phone made 38 further dispatches. The 35 completed choices were
adopted in the exercise. Leaving the app interrupted Deep on `yzsbx`
after 6,251 ms. That request was counted once and never replayed. The
last two operations exercised switching to Local during generation.
The 18 portrait and 19 landscape Local checks used zero dispatches.

Only 17 cases have results for all three sources. The abbreviations
deliberately target known vocabulary, including new entries. Two
deliberate transpositions probe correction. The results describe these
inputs on one phone, with one observation per AI setting and input.

| Mode | Exact first choice | Exact choice anywhere | Median (ms) | Maximum (ms) |
| --- | ---: | ---: | ---: | ---: |
| Local after the ranking fix, landscape | 14/17 | 15/17 | 28 | 60 |
| Balanced, Low effort, 5 s request limit | 13/17 | 14/17 | 3,689 | 5,460 |
| Deep, High effort, 12 s request limit | 13/17 | 14/17 | 4,490 | 8,071 |

Local timing ends once the first chip is laid out and clickable. For the
first row it starts at the switch to Local, otherwise after the last
key handler returns. AI timing includes the keyboard pause before
dispatch. The longest native request in these pairs took 4,593 ms on
Balanced and 7,139 ms on Deep. Deep took longer on 15 of the 17 pairs.
The first nine AI pairs ran in portrait. Rows 10–14 crossed orientation
and build changes. Rows 16–18 ran in landscape. The AI request format
and prompt stayed fixed across these builds.

### Fixed cases

Each cell gives the exact ranks in target order, followed by elapsed
milliseconds. A dash means that the exact target was absent. Other
interpretations may also be reasonable. The harness always tried the
first AI choice, even on a miss, to verify insertion independently.
For Local it tapped the last matching target or the spelling itself.

| Input | Target readings | Local | Balanced | Deep |
| --- | --- | --- | --- | --- |
| `wyzg` (edited) | 我要这个 / 无欲则刚 | 1 / 2 · 31 | 2 / – · 5460 | – / – · 5952 |
| `xxtx` | 谢谢提醒 / 消息提醒 | 1 / 2 · 27 | 1 / 2 · 5316 | 1 / – · 5216 |
| `tyc` | 同音词 / 同义词 / 同一侧 | 1 / 2 / 3 · 27 | – / – / – · 3040 | – / – / – · 6335 |
| `mtxw` | 明天下午 | 1 · 51 | 1 · 3689 | 1 · 4490 |
| `jdcf` | 几点出发 / 记得吃饭 | 1 / 2 · 26 | – / – · 4342 | – / 1 · 4741 |
| `wuyuzegang` | 无欲则刚 | 1 · 28 | 1 · 2989 | 1 · 3632 |
| `yuanzeshangbuxing` (edited) | 原则上不行 | 1 · 26 | 1 · 2417 | 1 · 3587 |
| `mingtianxiauw` | 明天下午 | – · 30 | 1 · 2317 | 1 · 4456 |
| `nihoa` | 你好 | – · 28 | 1 · 2570 | 1 · 2658 |
| `mtzj` | 明天再见 / 明天再交 | 1 / 2 · 39 | 1 / – · 4510 | 1 / – · 6334 |
| `wxqryx` | 我想确认一下 / 我先确认一下 | 1 / 2 · 27 | 1 / 2 · 4650 | 1 / 2 · 3892 |
| `sbgb` | 事半功倍 / 事倍功半 | 1 / 2 · 47 | – / – · 3760 | – / – · 4156 |
| `qryx` | 确认一下 / 请让一下 | 1 / 2 · 26 | 1 / 3 · 3787 | 1 / – · 8071 |
| `scsb` | 上传失败 / 输出设备 | 1 / 2 · 60 | 1 / – · 3759 | 2 / – · 5665 |
| `yzsbx` | 原则上不行 | 1 · 28 | – · 4603 | Stopped |
| `wsm` | 为什么 | 1 · 36 | 1 · 3278 | 1 · 5481 |
| `wyzg` (shopping) | 我要这个 | 1 · 26 | 1 · 3019 | 1 · 3905 |
| `wyzg` (quotation) | 无欲则刚 | 2 · 26 | 1 · 1829 | 1 · 2562 |

The edits began as `wyzu` and `yuanzeshangbuxn`. The two workspace
prefixes were **这两款里，蓝色的正好合适，** and
**海纳百川，有容乃大；壁立千仞，**. Both AI settings put the
intended meaning first in both contexts. Local kept the same two
readings in dictionary order. Both AI settings corrected the two
transpositions, where Local kept the typed letters.

### Switching and selection

- Before the ranking fix, portrait `mtzj` needed a horizontal reveal for
  **明天再交** in slot three. A sentence had taken slot two. The repeat
  in landscape showed the two readings in slots one and two with both
  chips fully visible. The extra landscape input `bkq` kept **不客气**,
  **别客气** and the literal spelling in slots one, two and six. The
  two orientations do not give a same-width visibility comparison. A
  separate portrait check with Chinese labels at 1080 × 2400 and 420 dpi
  verified both chips in full, clear of the fade, at 100% and 130% font
  scale on the Android 15 emulator. It covered `wyzg` and `mtzj`.
- Switching to Local before dispatch kept `wyzg`. Returning to AI for
  1,300 ms left the request count unchanged. In flight, the two switches
  cancelled native work at 187 and 188 ms. The local rows were ready
  after 33 and 66 ms respectively. The second readings **无欲则刚** and
  **消息提醒** were adopted. Returning to AI during the latter case
  produced no replay or stale choice over 2,200 ms. A separate
  [instrumentation test](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
  releases a delayed fake answer after switching to Local.
- With the embedded catalog, the
  [engine test](../../../src/languages/chinese/whole.rs) types all 1,873
  eligible keys incrementally. It checks 1,948 aligned readings across
  those keys, including 68 keys with multiple readings. Each first page
  retains the literal spelling. Enabled packs can change this inventory.

## Restoring the ordinary build

The second comparison used temporary Online builds `9ce90a9e` (portrait)
and `2bf7c90d` (landscape). After the 38th operation, the application
removed the exercise counter. The regular Online APK was installed
in place and read back byte for byte over Wi-Fi. Its SHA-256 was
`df7e6bc2af6e68aa742a2c833d9549e48dc049f7fc4bf17e0401d41a8168efc6`.
Suzaku remained selected. The home screen reported a saved credential
and both model permissions off.

## Follow-up with a written prefix

On the shared engine the longer sentence still occupied slot two for
`那就，mtzj` and the spelling `好的，bkq` fell off the first page. The
decoder recognized the suffix but the ranking check compared it against
the entire draft. The fix reuses the decoder’s boundary and accepts a
reading only when the written prefix is unchanged. A separate local
replay used all 1,873 keys after each of `那就，`, `🙂前文。好` and
`要不要试试`. All 5,619 retained the prefix, the original spelling and
the order of the expected readings.

The [Android workspace test](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/AssistantBridgeTest.kt)
passes both examples through the native library. It chooses the second
reading and undoes it, checking the prefix, spelling and candidate order
again. The workspace produces no model request for this local-only text.

An isolated Ubuntu IBus session exercised a real GTK editor over Xvfb.
Six inputs covered `wyzg`, `mtzj`, `bkq`, `tyc`, `wuyuzegang` and
`yuanzeshangbuxing`. Three more adopted **你好** before typing `mtzj`,
`bkq` or `wyzg`. Number selection left the saved buffer empty.
Backspace restored the exact editable draft. After selecting again and
pressing Enter, the saved file matched the intended text once.

In a separate desktop check, the first `you hui quan` attempt stopped
at the combined panel and focus assertion before the first selection.
The later snapshot showed **优惠券** first and the editor focused.
It did not record the panel exit status at the assertion. The unchanged
four variants passed on a fresh run. The harness now reports the last
observed panel exit codes and focus before taking the later snapshot.
Both direct and all four adopted variants passed with that diagnostic.
Three more fresh sessions each passed all four adopted variants.
The original interruption remains unexplained.

The full all-features Rust run completed with 3,871 passes, zero failures,
43 explicitly ignored tests and no filtered tests across 155 result groups.
Formatting and Clippy with warnings treated as errors passed.

## Final installation on the K50

The ordinary Online build stayed at 0.12.3 (72). Its signer and Android
permissions matched the previous build. Only the ARM64 and x86_64 copies
of `libsuzaku_map.so` changed in the APK. The test activity was absent.
Each of Debug, Online and Preview passed 158 unit tests. Lint reported
14, 12 and 12 warnings respectively, with no errors. The Android 10
emulator at 320 × 640 passed all 118 instrumentation tests. Android 15
passed 117 and skipped the system night-mode test exercised on Android 10.

With the phone on the Suzaku home tab and the keyboard hidden, the
in-place update preserved app data. The installed APK matched the local
file byte for byte over Wi-Fi. SHA-256 was
`cd272478cb390c1e1f89be5446daf45367abd74d28bfe59170531ce018162a5d`.
Suzaku remained the selected keyboard. The home screen still reported
a saved credential with completion and chat off.

All 138 live dispatches predate the written-prefix fix. The final
installation check sent no further requests. This personal trial does
not establish CI or release acceptance, performance across other
editors, sustained latency, thermal behavior or provider billing.

## Keyboard activation follow-up

The saved service was present, but typing and chat were both off. The
keyboard previously offered the source switch only after typing had
already been enabled. The separate **AI Assistant** button opened chat.
The [new typing key](../../../android/smart-mode.md#start-on-the-keyboard)
also offers first-time setup on the suggestion row.

The K50 received the ordinary online 0.12.3 build 72 with SHA-256
`f6c1ee690b325c4468b31ab66ed8a38c9c52149f742f92f67ce3e64805f96408`.
The signing identity, permission set and both native libraries matched
the preceding installation. The APK read back over Wi-Fi matched the
file on the build machine byte for byte.

- In the app's empty trial, **AI typing** opened the saved-service review.
  Its 498 px of content fit the 600 px viewport on this phone. Both
  actions were visible. Back restored the original empty editor and
  the 137 × 126 px key in its original position.
- In **Local practice**, the same position offered **Try AI** and moved
  focus to a separate empty trial. The phone was left on Home with the
  keyboard hidden, Suzaku selected, the credential still saved and both
  approvals off. No personal authorization or model request was made.
- On a separate Android 15 emulator with data and Wi-Fi disabled, the
  same online APK opened setup, saved a dummy value, accepted the typing
  review and switched to local suggestions and back by touch. The active
  suggestion row matched its earlier pixels after the round trip.
- [Instrumented tests](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
  used synthetic replies. They covered keeping existing spelling manual,
  rejecting an obsolete service review and releasing a held Enter after
  switching sources or fields when both answers had identical text.

The first full Android 15 run exposed an outdated two-page check. It
expected both arrows in the accessibility tree even when the compact
pager showed only the available direction. The revised check requires
the active button to be fully visible, enabled and clickable. It checks
the disabled button on the view itself and requires it to be absent
from the compact accessibility tree or visible and disabled in the wide
layout. Page numbers, spelling checks and deadlines stayed the same.
The debug and online app APKs each retained their original bytes after
this test-only change.

On fresh emulators, Android 10 (320 × 640) passed all 129 cases with
night switching enabled. Android 15 (1080 × 2400) passed 128 and skipped
that one opt-in case. The same 17 focused checks passed with a Simplified
Chinese interface at phone size and in English at 320 dp with 130% font
scale. Debug, Online and Preview each passed 159 JVM tests. Lint reported
14, 12 and 12 warnings respectively, with no errors.
