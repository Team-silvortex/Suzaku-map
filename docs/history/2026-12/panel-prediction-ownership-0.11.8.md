# Model suggestions in IBus and the independent panel

On 2026-12-20 we compared two local builds based on Suzaku Map 0.11.8,
commit `68b3acdbab427e5078bfb70cf8855889e8650f36`. The starting tree already
included [the earlier adoption work](cloud-adoption-0.11.8.md). This follow-up
used four more OpenAI requests, one per input and build. The remaining tests
used local fixtures.

## What a typist would notice

- In the independent editor, press **↓**, release it, then press the number
  on a visible card. **Ctrl+Z** goes back to the original spelling and, when
  available, the settled list. The [keyboard guide](../../shortcuts.md#independent-panel-candidates)
  explains when a digit still types a character.
- The panel now owns model generation for its draft. With marked-text
  support active, a second copy of that draft used to send its own request.
  A quick adoption and undo caused a third request. Replaying the same
  English answer on loopback brought **three requests down to one**.
- In IBus the first local conversion remained usable throughout the wait,
  including the timeout. A number adopted a suggestion, Backspace restored
  the previous page and Enter inserted the chosen sentence in GTK exactly once.

## Four live samples

We typed fixed text into a GTK3 TextView connected to the Linux IBus host
and into the independent panel editor on private Xvfb displays. Both ran
the deep completion path with `gpt-6-astra`, low reasoning effort, a ceiling
of 256 completion tokens, a 400 ms pause and a 5000 ms provider budget.
The requests had empty committed context. A temporary test build checked
the endpoint, model, input and conversion before sending. It allowed one
outbound request per run and blocked two additional attempts in the original
English run. The loopback counts below used ordinary release binaries.

Times are milliseconds. The last column measures from the start of the
final key event to the observed candidate page or timeout, including the
pause, event delivery and observation. The middle column measures the
provider transport call alone.

| Input and build | Provider | Page or timeout |
| --- | ---: | ---: |
| IBus Chinese, before | 5001 | 5445, timeout |
| IBus Chinese, after | 4672 | 5130, two new sentences |
| Panel English, before | 3348 | 3791, one new sentence |
| Panel English, after | 3036 | 3465, one new sentence |

For `mingtiankaihui`, the local first choice **明天开会** appeared within
49 and 53 ms respectively, including about 40 ms of key pacing. The second
run added **明天开会的时间和地点确定了吗？** in slot 3 and
**明天开会主要讨论哪些议题？** in slot 4. Both ask useful questions without
inventing a meeting time. We adopted, undid, reselected and committed slot 3.

The English input ended in a space after **Please don't publish this until**.
Both replies put **Please don't publish this until I've reviewed and approved
the final version.** in slot 2. The negation and separator survived. Review
and approval are assumptions the writer should check before sending.
The panel retained the suggestion as an editable draft and restored the
original page on undo. We did not send it into another application.

Three requests produced usable text. Their responses reported a total of
585 input tokens and 220 completion tokens, including 127 reasoning tokens.
The timeout left local input available. We cannot infer whether the
provider finished or charged for the timed-out request.
These single samples cannot establish a change in cloud speed or model quality.

## What the local replays caught

The [marked-text bridge](../../../src/platform/ime_host_adapter.rs) now
identifies passive copies explicitly. The [engine](../../../src/ime/core_engine.rs)
keeps local conversion and navigation available without scheduling prediction
for a copy, even across signal and mode changes. A genuine editor event
can use the same source and spelling. [Host lifecycle tests](../../../src/ime_host/lifecycle_tests.rs)
cover that handoff.

Before the fix, Esc followed by a mouse click to fold the keyboard restored
text focus. Pressing 2 then inserted a literal digit. Also, holding ↓ for
610 ms with the keyboard folded selected the model row through auto-repeat.
The next Space adopted the full sentence. With the fix the held gesture
stays on the original draft and Space adds just a space. A fresh ↓ after
release can still select the second row.

We also held HTTP replies while alternating a letter and Backspace in
the independent editor. A temporary XTest observer timed each press to
the first logged frame with the exact new spelling. It added no key dwell.
Each press started after the previous revision's request reached the server.
The order of the four 24-edit runs was before, after, after, before.

| Build | Edits | Loopback requests | Median | 95th percentile | Maximum |
| --- | ---: | ---: | ---: | ---: | ---: |
| Before | 48 | 96 | 9.75 ms | 12.98 ms | 16.35 ms |
| After | 48 | 48 | 9.93 ms | 12.33 ms | 17.21 ms |

The measurements show fewer requests and similar editing latency on this
machine. They include software rendering and observer overhead. They do
not measure physical display latency or sustained typing on other systems.

A separate stress check appended `i review it` and erased it with eleven
Backspaces, twice at each of two key intervals (25 ms and 12 ms). Each
burst began while the server held the previous reply. Both builds reached
the exact target spelling in all eight bursts, 88 keys per build. The
slowest final press to the matching frame took 20.76 ms before and 22.99 ms
after. This small sample establishes draft integrity at those rates.

## Repeat the checks offline

Follow the [Linux application test setup](../../development/testing.md#run-application-workflows).
Both commands use private test sessions, synthetic text and loopback servers.
Repeat with `SUZAKU_GTK3_QA_SYNC_MODE=1` for synchronous IBus.

```sh
bash scripts/test-linux-apps.sh panel-wait
bash scripts/test-linux-apps.sh cloud-wait
```

The [panel test](../../../scripts/test-linux-panel-wait.py) checks request counts,
mouse folding, held and fresh key presses, undo and editing before a delayed
reply. It switches suggestions off in Settings both after a result and
while waiting. Frames with identical diagnostics are coalesced, so the test
unfolds and folds the keyboard and checks every recorded change for a late card.
The test uses the user-facing toggle and waits for acknowledgment.
We also operated the actual panel menu on a private session bus. Turning
suggestions off there removed a ready card and kept a delayed answer out
of the draft. In a separate check, sending `P0` directly to the host left
the old suggestion visible for the entire six-second observation. Choosing
**Reload model settings** in the tray removed that card, preserved the draft
and prevented another request on the next edit.

The [GTK3 replay](../../../scripts/fixtures/candidate_wait.py) also returns an old
answer after Backspace and retyping the final letter of `mingtiankaihui`.
The spelling is identical. Only the new revision's answer may appear in the
host updates. Both IBus modes retained the local page until the fresh reply.
The separate stalled TLS check also verifies cancellation and local fallback.
Neither test needs a cloud account or changes the user's input method.

## Verification scope

The full offline Rust run passed 3,856 tests with 42 explicitly ignored.
Separate runs passed 26 isolated UI tests and seven Settings and tool checks.
The native IBus gate and the custom shortcut gate passed. The GTK3 and
candidate workflows ran in both IBus modes, including 30 candidate scenarios
per mode. The keyboard fixture passed 49 workflow groups and four keypad
groups. These results cover the Linux development tree on private displays.
Physical devices, Wayland, live Japanese suggestions and other operating
systems remain outside this comparison.
