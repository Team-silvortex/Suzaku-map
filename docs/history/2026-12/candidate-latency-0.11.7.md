# Candidate latency at a resizing caret window

On 2026-12-13 we compared the [0.11.7 source](release-0.11.7.md) at
`bcb45141dc116af20589a9fc6adfda5ee29feafc` with a working tree based on it.
Both release builds included the same measurement hooks. The baseline used
the original window sizing and placement code.

## What changed

Typing `x` → `xi` in Chinese or `k` → `ka` in Japanese changes the number
of candidate rows. Backspace reverses the change. The panel could paint
once at the old height, request the new size and paint the same edit again.
That first draw accounted for most of the extra wait on these edits.

The collapsed follow-caret panel now requests its fitted height before
painting. A new asynchronous request skips one obsolete draw and clears
its pointer targets. The [follow-up](#rapid-typing-and-backspace) preserves
the last painted identity within the same field. A repeated request for the same
height cannot defer the next draw, even if the window manager ignores it.
The placement code also reuses the outer size when the window already
fits the monitor.

The first implementation also deferred frames without a caret. Narrowing
the change to active caret tracking exposed a second detail in the paging
test. Its pointer fixture added a caret mid-test and rendered directly,
without dispatching the resize event. It now fits that window before
testing clicks. A separate X11 check explicitly tests the interval before
resize acknowledgement, the new presentation after it, and immediate
rendering without caret geometry. The resize state test covers a missing
acknowledgement.

The GTK3 workflows passed in both default and synchronous IBus modes.
Each mode covered 30 paging and caret scenarios and 39 bottom-layout
scenarios. A separate synchronous run matched all 300 edits with zero
transitional frames. The table below uses only default transport.

## Paired results

Times are milliseconds. Each value is the median of four per-run
nearest-rank percentiles. Each run has 100 measured edits per language.
The frame counts cover all 400 measured edits per language and build.

| Language | P50 before → after | P95 before → after | P99 before → after | Transitional frames before → after |
| --- | ---: | ---: | ---: | ---: |
| English | 7.008 → 6.872 | 7.491 → 7.180 | 8.047 → 7.369 | 0 → 0 |
| Chinese | 6.988 → 6.888 | 13.279 → 7.792 | 13.878 → 8.135 | 80 → 0 |
| Japanese | 7.123 → 7.022 | 13.539 → 8.003 | 14.247 → 8.332 | 80 → 0 |

All 2,400 measured edits matched a settled page. Chinese and Japanese P95
fell in every pair. The English P95 ranges overlapped. Median engine time
stayed below 0.1 ms in the three workloads. The median draw took about
6.1–6.2 ms on this software renderer.

## How to repeat it

Follow the [Linux test setup](../../development/testing.md#run-application-workflows).
Build the host and panel together and use the same renderer for both runs.

```sh
cargo build --release --locked --all-features --bin panel --bin linux_ime_host
SUZAKU_APP_QA_BIN_DIR="$PWD/target/release" bash scripts/test-linux-apps.sh latency
```

Each `LATENCY` line reports one language in nanoseconds. Compare total
percentiles directly. Stage percentiles cannot be added. No wall-clock
threshold determines whether the fixture passes. For each pair run
both versions separately, reversing the order on even pairs. This run used
Rust 1.95.0, GTK3 with default IBus transport, a private 1024 × 768 Xvfb
display and Mesa lavapipe with two rendering threads. Models were disabled.

Each fresh session types `please`, `xiexie` and `kansha` into an isolated GTK
editor. The first letter is timed separately. One warm-up cycle is discarded.
Each of the next ten cycles adds five letters and removes five, leaving the
first letter in the draft. The test waits for each edit to settle and checks
the active context, revision, caret, spelling, preview, candidate labels,
indices and hit regions. The GTK document must stay unchanged.

Linux monotonic timestamps start just before XTest key injection and end
when the panel returns from presenting the first matching settled frame.
The host marks engine work and publication. The panel marks receipt, draw
start and presentation. The wait before the settled draw includes any
earlier transitional draws. Observer polling is outside the interval.
Timing records omit text. Keeping the private QA directory also retains
ordinary fixture diagnostics containing synthetic input.

These results cover paced, warm edits in one local workload. They do not
measure physical key travel, display scanout, compositor latency, typing
bursts, cold start, Wayland or model inference.

## Rapid typing and backspace

For this second comparison the baseline is the working tree **after** the
height adjustment measured above. Both versions use that adjustment and
the same timing markers. Run with the same private display setup.

```sh
SUZAKU_CANDIDATE_QA_BURST=1 SUZAKU_APP_QA_BIN_DIR="$PWD/target/release" \
  bash scripts/test-linux-apps.sh latency
```

After the initial letter, inject five letters in succession and then five
backspaces in succession. Each burst uses a nominal 2 ms key hold with
the GTK event loop running. Scheduling and X11 round trips add overhead.
Only the fifth key waits for the resulting host draft and settled page.
The measured interval runs from injection of that last key through the
matching presentation. The host observer checks all five intermediate
spellings in order. The panel may skip intermediate revisions, but may
never show a previous revision after a newer one.

After one warm-up cycle the fixture records 100 bursts in each direction
for each language. An extra untimed check deletes through empty, retypes
the same prefix immediately and deletes to empty again. The manually
opened panel keeps its page descriptor at zero rows. An initial test
incorrectly expected the descriptor to disappear. The corrected check
requires the final revision, empty draft, zero choices and no candidate
or paging hit targets.

### Changes and regression checks

- The native host validates the JSON value it already built and retains
  the serialized byte limit, including the newline. The receiving panel
  still validates the wire data. The screen keyboard queue stores field
  identity and an outstanding revision instead of two candidate lists.
  Backspace and Space still require ordered host acknowledgements.
- The panel omits transparent centers of large round outlines and shadow
  pixels covered by an opaque card in the same layer. Clipped or translucent
  faces cannot suppress a shadow. Tests sample fractional outlines, wide
  strokes, clipping, small controls and the antialiasing margin.
- A private X11 regression reproduced a queued redraw rebuilding pointer
  targets after the last deletion hid the panel. Hiding invalidates those
  targets and queued main-window redraws now wait for a fresh show.
- A second regression reproduced loss of presentation ownership during a
  height change. The panel retains the last painted revision only while
  the same public field remains eligible. The host rejects stale renewal
  attempts. A new revision becomes eligible only after presentation.

### Why faster rendering alone did not fix deletion

In the first four pairs, the median per-run Chinese backspace P95 rose
from 11.334 to 12.264 ms even though the median draw dropped from 4.537
to 3.523 ms. A separate trace showed why. Across 101 deletion bursts
including warm-up, the baseline painted keys 1, 3 and 5 in 100 bursts.
The faster renderer painted keys 1, 2, 4 and 5 in 63 bursts. It could
start drawing the fourth revision immediately before the last edit arrived.

The first deletion still requests a frame immediately. When a public
follow-caret draft keeps shrinking in the same field, the panel can combine
repeat paint requests within half a 16 ms UI frame. Further deletions cannot
push that deadline back. A resize can paint the new state earlier. The
host processes all keys in order. The panel updates its draft and retires
click targets immediately. Empty drafts, retyping, focus changes and the
expanded keyboard bypass the delay. A separate scheduling trace showed
keys 1, 3 and 5 painted in 99 of 101 Chinese deletion bursts.

The X11 tests check that the latest draft wins, a timer wakes the panel
without further input, and retyping retires a pending deletion redraw.
The 8 ms interval limits how long the panel deliberately holds a refresh.
It does not bound OS scheduling, rendering time or physical display latency.

### Final burst comparison

We repeated four complete pairs with default IBus transport, alternating
which build ran first. All 4,800 measured bursts matched the final page
and all 24,000 host edits matched the expected spelling. The numbers below
are medians of the four per-run percentiles in milliseconds. The first
comparison above remains separate.

| Language | Five keys | P50 before → after | P95 before → after | P99 before → after | Pairs with lower P95 |
| --- | --- | ---: | ---: | ---: | ---: |
| English | Letters | 10.758 → 9.998 | 12.473 → 11.665 | 13.439 → 12.947 | 2/4 |
| English | Backspaces | 10.771 → 10.156 | 12.035 → 11.090 | 12.720 → 11.434 | 3/4 |
| Chinese | Letters | 11.785 → 7.614 | 13.742 → 8.940 | 14.812 → 10.071 | 4/4 |
| Chinese | Backspaces | 9.801 → 7.330 | 11.185 → 8.498 | 12.240 → 8.864 | 4/4 |
| Japanese | Letters | 12.127 → 7.797 | 14.567 → 9.322 | 15.220 → 10.286 | 4/4 |
| Japanese | Backspaces | 10.008 → 7.620 | 11.738 → 8.742 | 13.570 → 9.034 | 4/4 |

English results varied across pairs. The largest and most consistent
changes were in Chinese and Japanese. A separate single pair of paced
runs matched 300 edits per build with zero transitional frames. P95 went
from 7.181 to 6.140 ms in English, 7.648 to 6.486 ms in Chinese and 7.711
to 6.520 ms in Japanese. These observations use the same private X11
software renderer and have the same hardware and model limitations.

For the rendering change we also compared eight pairs of 1024 × 768
fixture screenshots before adding the deletion timer. Four pairs caught
the GTK editor's blinking caret at different phases. Outside those caret
pixels, each pair differed in at most one pixel by one 8-bit channel step.
The checks covered six choices, placement near an edge, bottom layouts,
the orb and restoration of the floating panel.
