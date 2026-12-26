# Local candidate latency and panel regressions

Measured on 2026-12-13 against [0.11.6](release-0.11.6.md), commit
`dd98000a9b699f6b1f48cafc34dd3034b3ea75bf`, and the working tree based on it.
Measurements cover local input and rendering on one Linux host. The first
pass measured warm queries. A second pass measured vocabulary startup and
editing in a long-lived host. Neither times IBus delivery, GPU presentation
or model calls. The third pass counts panel work and idle thread activity.
The fourth measures first frames in fresh processes and memory after repeated
window creation and teardown. The fifth covers focus transfer, language
switching and candidate selection after a long input session. The sixth
checks prediction changes, rapid language switches and IBus reconnection.
The seventh covers delayed providers, repeated local edits with and without
learned choices, and the cost of enforcing native candidate size limits.

## Candidate replay

Each cell shows the median across 12 runs of the per-run percentile, in
microseconds. Both binaries ran on the same logical CPU, alternating which ran
first. Each process warmed the engine twice and timed 30 passes over its seeds.

| Input | Seeds | p50 before | p50 after | p95 before | p95 after |
| --- | ---: | ---: | ---: | ---: | ---: |
| English | 130 | 17.845 | 16.772 | 30.639 | 30.213 |
| Chinese | 107 | 18.235 | 16.982 | 50.797 | 47.275 |
| Japanese | 91 | 74.993 | 31.260 | 236.226 | 104.099 |
| Japanese with nine packs | 91 | 99.721 | 37.412 | 309.837 | 120.921 |

The p50 decreased in all 12 pairs for each configuration. English p95 decreased
in only seven pairs. Treat that small tail difference as inconclusive.
All 419 serialized candidate lists matched byte for byte, including labels,
order, types, sources and score bits.

Run the [replay](../../../examples/input_hotpath_bench.rs) on each revision
with Rust 1.95.0. Save the two vector streams separately and compare each with
its counterpart. Use a fresh process for each timed run and pack selection.

```sh
cargo build --locked --release --no-default-features --example input_hotpath_bench
bench=target/release/examples/input_hotpath_bench
"$bench" --vectors
"$bench" --ja-packs --vectors
"$bench"
"$bench" --ja-packs
```

English uses the first three ASCII letters to narrow sentence lookups. The
original matcher still checks punctuation, whitespace and case. The first
test probe used `ple`, which matched every sentence starting with `p` in this
catalog. The regression now checks `I'll` and `I’ll` against the larger `I`
group and compares ordered matches with a linear scan across the catalog.
Chinese trims trailing spacing once per lookup while retaining the original
offsets. Japanese groups readings by first character in dictionary order and
keeps the full scan for suffixes and probes with different initials.

## Panel and tray

- A fast tap after Shift could enter a lowercase letter from the previous
  layout. The panel invalidates the layout on layer changes. Repeated taps
  on unchanged keys remain usable between frames.
- A long candidate could keep a pending confirmation after a wider frame
  showed its entire label. Presenting the wider frame now ends that preview.
  Narrowing the panel again requires a fresh preview before confirmation.
- At 900 px a rounded sum could hide the only handwriting result. The layout
  uses the already bounded width. Hit areas also stop inside the gap between
  adjacent actions. Tests cover one or two results at 420, 900 and 1440 px.
- A scrolling label now schedules its next character at a 220 ms boundary.
  A simulated 2.2 seconds with a single preview produces ten redraw requests
  including the first frame. Earlier deadlines for unrelated work still win.
- Tray icons cache at most 20 rasters across four themes and five sizes
  (130,624 bytes of pixels). A separate optimized CPU harness compared all
  20 icons byte for byte. Across 31 alternating process pairs the median
  repeated batch took 8.926 ms before and 0.0023 ms after. The first batch
  took 10.754 and 10.807 ms respectively. This measures icon generation only.

## Second pass on startup and session memory

The baseline for this pass **includes** the first pass above. Both versions
used the same [session benchmark](../../../examples/input_session_bench.rs).
Each startup sample ran in a fresh process on the same logical CPU. The timer
starts before reading the synthetic registry and stops after the first mixed
candidate list. It excludes process creation and fixture preparation. The OS
file cache stayed enabled. Memory is the Linux process's anonymous resident
memory from `smaps_rollup` after that first list, in KiB.

| Vocabulary | First list before (ms) | After (ms) | Memory before (KiB) | After (KiB) |
| --- | ---: | ---: | ---: | ---: |
| English, built in | 6.54 | 3.75 | 2,492 | 1,538 |
| Chinese, built in | 2.02 | 1.82 | 1,184 | 1,204 |
| Japanese, built in | 0.99 | 0.92 | 684 | 688 |
| English, eight packs | 16.11 | 8.94 | 3,710 | 2,380 |
| Chinese, eight packs | 13.45 | 7.26 | 2,864 | 2,092 |
| Japanese, nine packs | 5.49 | 3.31 | 1,392 | 1,024 |

These are medians of 12 alternating pairs. All three enabled-pack cases
improved in every pair. The catalog now clones each built-in vocabulary once
per language and rolls back appended records if a later merge fails. Tests
cover conflicts, order, budget recovery and the shared built-in fallback.
Reading a recommendation or validating a disabled pack leaves the decoder
caches cold. The English index retains only the first rank of each spelling.
Built-in Chinese and Japanese used 20 and 4 KiB more respectively.

An intermediate version slowed Japanese startup by 3.8% in a separate
60-pair check. Reusing validation storage and skipping unnecessary Japanese
query reordering brought the final result to 0.928 → 0.882 ms in a fresh
60-pair comparison (52 improvements). English selects the five highest-ranked
matches before sorting and checks exact phrase prefixes before folding text.
The final 24-pair warm replay kept all 419 vectors intact. Median p95 moved
from 29.73 to 29.11 µs for English, 47.02 to 46.99 µs for Chinese, 102.47 to
100.87 µs for Japanese and 120.90 to 119.05 µs with the nine Japanese packs.
Treat these small differences as a regression check. An additional 3,524
English inputs with short prefixes, case changes, apostrophes and different
spacing produced byte-identical draft, selection and candidate records.

### Long sessions

The host now returns the required history once per public update. Bridge
queries for a count, selection or label avoid copying unrelated history.
An English token that crosses the 160-character context boundary can be
discarded early when there is no possible word boundary. A punctuation
match still checks whether a URL or identifier protects the text.

The history benchmark calls `HostImeSession::replace_marked_text` directly.
Each process tests empty history, repeated `please confirm. ` and uninterrupted
`日🙂` in that order. Both long cases use 224 KiB. Each cell gives the
before → after median latency in µs over 12 pairs, with 50 warm-up calls and
1,000 timed calls per condition. Allocator reuse can affect these numbers.

| Language and input | Empty | Spaced text | Unbroken text |
| --- | ---: | ---: | ---: |
| English `plea` | 6.83 → 5.00 | 75.81 → 64.25 | 1,126.12 → 11.09 |
| Chinese `nihao` | 5.64 → 5.43 | 137.68 → 10.88 | 23.11 → 10.80 |
| Japanese `nihongo` | 1.74 → 1.56 | 132.41 → 6.05 | 18.08 → 6.03 |

In the synthetic soak, each language ran 32 sessions of 1,024 edits and
256 commits. Each edit checked the marked text and history. Each commit
checked the complete output. Between edits 8,192 and 32,768 anonymous memory
grew by 8 KiB for English, 4 KiB for Chinese and 4 KiB for Japanese. This
short replay cannot rule out leaks in a desktop session. Separate engine
tests check that clearing context releases history buffers, keeps a live
draft when appropriate and prevents undo into the previous field.

Run each mode as a separate process. The pack cases use files in filename
order from the checkout. The benchmark creates its own temporary registry.

```sh
cargo build --locked --release --no-default-features --example input_session_bench
for language in en zh-Hans ja
do
    for mode in builtin packs disabled history soak
    do
        target/release/examples/input_session_bench "$mode" "$language"
    done
done
```

## Third pass on fonts, drawing and idle work

Registered source and test digests for the working tree

- Before `b46817077bf68c47e04cfbacbebb9fb03fe5cf69724717cefd226e9c09753330`
- After `b860de5bea281fb1aa68c5f05584b15f351fa552438905ac7ac51c6d96ebcf2b`

The panel tests used private X11 and D-Bus sessions with Mesa llvmpipe.

| Observation | Before | After |
| --- | ---: | ---: |
| Fontconfig queries during the settings window workflow | 10 SC | 1 SC and 1 JP |
| Atlas writes on the second pass over 5,000 distinct glyphs | 8,192 | 0 |
| Subscription reader voluntary context switches in three idle seconds | 120 | 0 |
| Action writer voluntary context switches in the same interval | 30 | 0 |

The settings test counted calls through a temporary `fc-match` wrapper that
forwarded the original arguments. The auxiliary windows now use the interface
locale for CJK fallback. The input window keeps the active draft language.
Successful matches retain the file and collection index for the process
lifetime. A failed lookup can be retried on the next resolver creation.

The [atlas test](../../../src/bin/panel/font_atlas_visual_tests.rs) counts
texture writes. The previous implementation filled a 4,096-slot page twice
on every repeated overflow. It now remembers one bounded set of raster keys
when the scene cannot fit. Missing characters stay visible in the diagnostic
count. A locale change invalidates the set. Returning to the ordinary scene
restores all glyphs. A smoothing change keeps the texture, metrics and
placements. A face change keeps the texture and resets its contents.

For the worker sample, a private listener accepted the subscription and
remained silent. After a 150 ms settling period, temporary instrumentation
read `voluntary_ctxt_switches` for the test process's reader and writer
from `/proc/self/task` once per second. The reader now waits for host data
or closure of a local shutdown socket. The writer wakes on enqueue or exit.
The separate presentation thread waits without a timer when it holds no
claim. Its 200 ms renewal and 600 ms UI freshness limits still apply.
The tests cover buffered frames, disconnect, wake after a stale presentation,
shutdown with a live sender, and recovery from an unacknowledged claim.
The bottom dock also avoids computing the same placement twice in a single
event-loop pass. Floating windows still follow the input cursor.

These are operation counts from synthetic workloads. They do not measure
power draw, physical GPU performance, cold startup or end-to-end input latency.

## Third pass regression checks

The third pass covered the Rust library, panel and eleven integration test
targets. It passed 1,531 tests with 32 opt-in tests skipped by that invocation.
The 20 Linux subscription and action tests also passed with default features
disabled. Both feature configurations passed Clippy with warnings denied.
The counts overlap with the private checks below and should be read separately.

The Linux UI suite passed all 26 cases on a private display using software
rendering. Private IBus sessions passed the full lifecycle, composition,
recovery and HTTP fallback checks, plus independent custom shortcut and
offline pack runs. The latter covered 14 workflows. These tests used local
fixtures and left the daily input method unchanged.

The auxiliary-window CPU fixture failed to compile against the new guide
request and quick-start report. It now represents both and checks that a
failed window creation or initialization consumes the request, retains the
draft and allows an explicit retry. All 17 nested cases passed.

The [Linux check](https://github.com/Team-silvortex/Suzaku-map/actions/runs/49039745055/job/150843039092#step:14:1)
rejected the new IBus registration metadata during the legacy source check.
The projection now requires the exact icon argument, null check, project URL
and icon use before restoring the previous bytes. The reconstructed bridge
matches the parent commit. Mutation tests reject unexpected edits. The
historical hashes and timing limits are unchanged.

## Fourth pass on first frames and retained memory

The comparison starts at the third pass digest `b860de5bea281fb1aa68c5f05584b15f351fa552438905ac7ac51c6d96ebcf2b`.
The final registered source and test digest is
`d7ae431b7ca2d3f74ade408a5c2e4f5d2a387c4fe1cc827dc5ba84bf464acd15`.
Both builds used the same [window probe](../../../src/bin/panel/window_profile.rs).
The final tree adds two font tests, a test-only borrow cleanup and packaging
checks after timing. The measured application code is unchanged.

| UI locale | Main first frame (ms) | Settings first frame (ms) | Assistant first frame (ms) | Main RSS (MiB) | RSS after eight rounds (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| English | 749.21 → 219.59 | 58.73 → 44.57 | 44.98 → 8.77 | 450.43 → 175.23 | 523.59 → 200.56 |
| Chinese | 741.36 → 244.11 | 58.28 → 18.71 | 44.80 → 9.38 | 450.48 → 194.06 | 522.57 → 200.15 |
| Japanese | 745.06 → 240.56 | 531.38 → 28.94 | 43.73 → 10.20 | 450.67 → 194.18 | 780.21 → 199.92 |

Each cell compares medians from six paired launches per locale. The earlier
and later builds took turns running first. Each launch used a new process,
private Xvfb and D-Bus, empty user and shader cache directories, Rust 1.95.0
release code and Mesa llvmpipe. The input language stayed English. All six
pairs improved for each first-frame measurement. We did not flush the OS file
cache between runs.

Main timing starts before event loop construction and vocabulary initialization.
Each window's interval ends when the first render returns with a scene. Each
round opens, renders and closes Settings, then does the same for Assistant
before redrawing the main panel. Assistant therefore benefits from work already
done by Settings. The probe checks that the last strong window reference drops
on close. RSS comes from `/proc/self/status` in the panel process. The probe
excludes process creation, single-instance negotiation, tray and IBus startup,
compositor display time and external services. Physical GPUs and Wayland may
give different results.

A separate pair of Japanese runs opened and closed 160 auxiliary windows
per process. Post-close RSS at rounds 1, 8, 40 and 80 went from 753.1, 777.5,
778.1 and 778.4 MiB to 197.4, 199.8, 199.8 and 199.8 MiB. The final 20
post-close samples in the updated build spanned 8 KiB with 16 threads.
Longer desktop sessions and driver memory still need separate observation.

One unpaired check of the command below took 355.02 ms for the Japanese main
window. To test the sensitivity to run conditions, we kept the original
measurements and ran four more alternating pairs against the final test
binary. The main window median went from 802.79 to 267.62 ms, Settings from
582.60 to 30.35 ms and Assistant from 49.28 to 11.23 ms. All four pairs
improved for every window. A repeat of the updated 80-round run ended at
185.93 MiB. These numbers describe this setup and do not set timing limits.

A separate 120-second idle check ran the release panel executable in a
private Japanese X11 session. A tray watcher and an active IBus service
were absent. The panel remained visible in all 58 samples. Its RSS went
from 183.64 MiB at two seconds to 178.05 MiB at 120 seconds. The process
held 30 file descriptors throughout and settled at 18 threads by the
12-second sample. This short check cannot rule out slower growth over hours.

### Where the savings come from

- The [font patch](../../../vendor/fontdue/NOTICE-SUZAKU.md) builds only the
  outlines requested by each bounded atlas. Active windows share the bytes of
  a font collection and release them with the last resolver. A standalone
  Linux primary font defers locale lookup until fallback is needed. The
  Translate icon draws its own strokes so it no longer loads CJK fonts by itself.
- Compatible windows share the main [GPU device and pipelines](../../../src/bin/panel/gpu_resources.rs).
  Surfaces, editable state, vertex buffers and atlases remain independent.
  Incompatible surfaces or a lost device take the independent setup path.
- The panel snapshot omits previously committed text. The full snapshot and
  undo retain it. Plugins that handle whole drafts skip per-token expansion.

A separate comparison against unmodified fontdue 0.9.4 checked character
coverage, face names, metrics, line metrics and raster bytes on DejaVu Sans,
DejaVu Sans Mono and the SC and JP faces of Noto Sans CJK. All 16,926 supported
glyph and size pairs matched at 11, 14, 18, 23, 36, 48.125 and 67.5 pixels.
The corpus sampled Latin, punctuation, kana and CJK with additional symbols.
The toolbar icon change is outside this comparison. Both candidate replays
still matched all 419 vectors byte for byte.

### Reproduce a first-frame run

Use a Linux x86-64 host with the project build dependencies, Xvfb, D-Bus,
jq and the Mesa software Vulkan driver. Repeat with `C.UTF-8`, `zh_CN.UTF-8`
and `ja_JP.UTF-8` in fresh directories. Set `SUZAKU_PROFILE_CYCLES=80` for
the longer run. Output columns after the window name are round, initialization
and total microseconds, resident and peak resident KiB, then thread count.

```sh
set -eu
tmp=$(mktemp -d /tmp/suzaku-first-frame.XXXXXXXX)
mkdir -m 700 "$tmp/run" "$tmp/config" "$tmp/data" "$tmp/cache" "$tmp/home"
cargo test --release --locked --all-features --bin panel --no-run \
  --message-format=json >"$tmp/build.jsonl"
binary=$(jq -r 'select(.reason=="compiler-artifact" and .target.name=="panel"
  and .profile.test and .executable!=null) | .executable' "$tmp/build.jsonl")
env -i PATH=/usr/bin:/bin HOME="$tmp/home" XDG_RUNTIME_DIR="$tmp/run" \
  XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache" \
  SUZAKU_IME_CONFIG="$tmp/config/ime.json" SUZAKU_LINUX_IME_SOCKET="$tmp/run/mock.sock" \
  SUZAKU_LINUX_PORTAL_AVAILABLE=0 SUZAKU_LINUX_PIPEWIRE_AVAILABLE=0 \
  GSETTINGS_BACKEND=memory GIO_USE_VFS=local SUZAKU_PANEL_NATIVE_QA=1 \
  SUZAKU_LINUX_PANEL_BACKEND=x11-nofocus LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2 \
  VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json \
  dbus-run-session -- xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp' \
  env LANG=ja_JP.UTF-8 SUZAKU_PROFILE_CYCLES=8 "$binary" \
  window_profile::profile_first_frame_and_window_lifetimes \
  --exact --ignored --nocapture --test-threads=1
```

The all-feature library, panel and 21 selected integration targets passed
1,691 tests, with 33 opt-in tests skipped in that invocation. The overlapping
library and seven integration targets without default features passed 1,017
with two skipped. Both Clippy configurations passed with warnings denied.
The isolated Linux UI suite passed all 26 cases and all four private IBus
partitions passed. The package notice check accepted the copied font licenses
and rejected an altered notice in a temporary tree.

## Fifth pass on focus transfer and repeated input

This comparison starts from the fourth pass on the same checkout. The
[source and test digest](../../functional-tensor.json) changed from
`d7ae431b7ca2d3f74ade408a5c2e4f5d2a387c4fe1cc827dc5ba84bf464acd15` to
`499c9baba5f02cc03dbd4bd331ffb4244c3f4072d141b0ac492cd3f55fa806df`.

### Focus can arrive before the old window loses it

The [native settings test](../../../src/bin/panel/settings_native_test.rs)
gave the main window focus, then delivered an IME commit to Settings before
its focus loss arrived. The search field changed from `Font` to `Fontlate`.
The [focus handler](../../../src/bin/panel/assistant_focus.rs) now ends the
old editor's composition when another Suzaku window gains focus, including
when Assistant is closed. The same test now keeps `Font`, accepts a fresh
`字` on return and checks both transfer directions. Opening a report without
giving it focus leaves the current composition intact.

### Preparing an atlas across language changes

Six pairs of fresh release processes ran the same temporary timing probe
on Linux with Rust 1.95.0 and Mesa llvmpipe Vulkan. Each pair alternated
which build ran first. The table gives median total time for each batch of
[`ensure_glyphs`](../../../src/bin/panel/font_atlas.rs) calls at 18 px.
All six pairs improved on both workloads.

| Warm workload | Before | After |
| --- | ---: | ---: |
| 24 switches between Japanese and Simplified Chinese on `骨直令中日文候選語入力漢字確認保存設定` | 70.47 ms | 6.86 ms |
| 1,000 checks of the same 1,008 placements, repeating `Suzaku active draft keyboard settings 漢字言語` 24 times | 13.47 ms | 3.95 ms |

Before the change, the probe finished timing and then failed the shared-file
assertion. The atlas reloaded two font files on the CJK switch and uploaded
six tiles again on a Latin-only switch. Both counts fell to zero. The outgoing
resolver now keeps shared bytes alive through the switch. Face selection and
rasterization remain locale-specific. The [atlas test](../../../src/bin/panel/font_atlas_visual_tests.rs)
compares fresh Simplified Chinese rasters with the ones obtained after
switching back from Japanese.

An earlier version checked the atlas map for every placement and made the
second workload slower in all six pairs, from 13.44 to 17.99 ms. The final
version remembers 128 full raster keys on the stack during a check and
rechecks collisions. No text survives in this scratch space across frames.
These timings cover CPU preparation and submission of texture updates.
GPU completion, presentation and key-to-screen latency remain unmeasured.

### Candidate selection after long sessions

A standalone panel used to copy the committed buffer into three snapshots
on a successful arrow move. With 88 KiB of history this copied 264 KiB per
move before counting labels. The [panel](../../../src/bin/panel/composition.rs)
now borrows indices and labels, rebuilding cards only when the displayed
rows change. The fourth card still follows a selection outside the first
four. The [engine regression](../../../src/ime/core_engine.rs) checks the
full snapshot, commit outcome and undo against the original API.

A temporary release probe ran both API sequences on the same library with
`hel`, `shi` and `nihon`. It alternated between the first two candidates
2,000 times per batch, discarded one warm pair, alternated run order for
12 more pairs and compared full snapshots after every pair. With 90,112
bytes of prior text, median time per engine move and read ranged from
4.17 to 4.45 µs before and 11.94 to 12.53 ns after. With empty history the
ranges were 285–361 ns and 12.06–12.59 ns. This isolates the cost of copying
state. It excludes card updates, rendering and keyboard event dispatch.

The all-feature library, panel and 26 selected integration targets passed
1,723 tests with 33 opt-in tests ignored in that invocation. The five core
engine tests also passed without default features. Both strict Clippy runs,
all 26 isolated UI cases and all four private IBus partitions passed.
Candidate replay matched all 419 reference vectors byte for byte.

## Sixth pass on prediction and reconnection

The fifth pass was the baseline. This pass ended at source and test digest
`f898362c1221e38fef38d5a1d569b5604208a18b37497ee58762e952cf1af986`.

### Input regressions

- **Reconnection.** The [private panel test](../../../src/bin/panel/native_sync_test.rs)
  started with `hel`, sent `l` and queued more input. When the acknowledgement
  arrived first, a disconnect and a new `hell` frame in one UI wake released
  the queued suffix. The panel now processes the disconnect before the latest
  frame and makes one visibility decision. Both acknowledgement orders leave
  recovery manual. A late Backspace reply cannot release queued text either.
  Even an identical frame needs a new presentation and a new press.
- **Number shortcuts.** After switching `にほん` from Japanese to English,
  the [numbered-choice test](../../../src/bin/panel/candidate_keyboard_native_test.rs)
  saw the second slot fall through to a tool shortcut while its old card was
  still visible. The panel consumes those keys until a frame without the
  corresponding slots reaches the screen. Only the number of old slots
  survives for this check. It cannot authorize a selection.
- **Selection.** Disabling a provider left index 2 highlighted after a local
  word replaced the selected model sentence. An initial fix always reset the
  index. That broke the existing shortcut test for an unchanged `hello` row.
  The [engine](../../../src/ime/core_engine.rs) now preserves the highlight
  on a settings refresh only when the same slot still holds the same text.
  A later model merge must pass the same check. An actual edit starts at
  the first row.
- **Cancellation.** A [controlled provider](../../../tests/draft_edits/ime_signal_updates.rs)
  remained eligible during the next language's local decoding. The engine
  now cancels before normalization. The test holds a request for `hel`,
  switches through Japanese and Chinese and returns to English `hel`.
  The original worker drains the late result and accepts only the new
  request ID. Cancellation cannot establish whether an external service
  executed a request.

### Repeated work

The [settings fixture](../../../src/bin/panel/settings_native_test.rs)
counted three Japanese conversions of `nihon` on one language change.
Applying language, provider and draft together reduces that to one. A
second identical settings observation adds none. Only a pending mixed
prediction needs a copy of the original local scores and candidates.
The [native view](../../../src/bin/panel/native_sync.rs) now reads the
current six-row page directly. A 32-row fixture checks absolute indices,
long labels, the two-row final page and unconfirmed typing.

A temporary Rust 1.95.0 release probe ran eight pairs of fresh processes on
the same logical CPU, alternating which build went first. Each process
discarded one warm batch and took the median of five timed batches per
workload. Values below are medians across processes, in milliseconds per
batch. Other tests were running, so small differences are tentative.

| Offline engine workload | Before | After | Faster pairs |
| --- | ---: | ---: | ---: |
| 300 panel language changes with `nihon` cycling through English, Chinese and Japanese | 2.058 | 0.655 | 8/8 |
| 600 long English draft edits with a changing `please sen` tail | 47.497 | 46.722 | 7/8 |
| 600 long Chinese draft edits with a changing `ni hao` tail | 54.983 | 53.008 | 7/8 |
| 600 over-budget Japanese literal edits with a changing `nihongo` tail | 1.406 | 1.328 | 7/8 |

The first row replays the engine calls made by the panel. The other rows
enable the IBus candidate mix on drafts longer than the model budget. The
Japanese case exercises literal fallback only. Each process produced the
same three language snapshots and candidate lists. Separately, all 328
standard and 91 Japanese pack vectors matched the previous pass byte for
byte. These checks exclude desktop input delivery, rendering and live models.

The final all-feature library, panel and 33 selected integration targets
passed 1,776 tests in one invocation, with 34 opt-in tests ignored. The
overlapping library filter `ime` passed 231 without default features. Both
strict Clippy configurations passed. Separate private runs passed all 26 UI
cases, four settings checks and four native IBus partitions, including the
HTTP error and timeout fallback cases. These runs used temporary profiles,
synthetic input and software rendering. They did not exercise a personal
desktop session, physical keyboard or hardware GPU.

## Seventh pass on prediction workers and sustained input

The baseline was the sixth pass above. The updated [source and test
digest](../../functional-tensor.json) is
`da867122c3b25e80f9c6d14f6a9d1dffff484f189302062fb0f8dbc205f2633f`.

### Changing providers with a draft in progress

Two [protocol regressions](../../../tests/draft_edits/prediction_protocol.rs) failed on
the baseline. A replacement provider could return an earlier provider's reply
for the same draft because both requests carried ID 2. A second provider also
started while an earlier call ignored cancellation.

A synthetic provider held calls open while one engine retained `hel` through
six bindings. The probe disabled prediction before bindings 2, 4 and 6,
waited for the first call to enter, then waited 200 ms after each change.

| Observation | Before | After |
| --- | ---: | ---: |
| Peak concurrent calls | 6 | 1 |
| Calls started | 6 | 2 |
| Distinct request IDs observed | 1 | 2 |
| Process threads sampled after each binding | 2, 3, 4, 5, 6, 7 | 2, 2, 2, 2, 2, 2 |
| Process threads after release and disable | 1 | 1 |

Only the first and last bindings ran in the updated engine. Local rows and
the draft remained available. The last response reached Ready and disabling
prediction restored the local list. Request IDs belong to the engine and
survive provider changes. The worker starts on demand and hands off only
after the active call returns. This bounds simultaneous provider calls per
engine. Thread teardown can overlap startup. A provider that never returns
can still delay later predictions indefinitely. Cancelling locally does not
establish whether a remote request ran or incurred charges.

### Repeated native candidate work

The [session benchmark](../../../examples/input_session_bench.rs) now has
`mixed` and `learned` modes. Both cycle through prefixes of `plea`, `nihao`
or `nihongo` with the IBus candidate mix enabled. The second confirms one
word choice and clears the draft and history before warming up. Both builds
used the same harness, release libraries without default features and the
same logical CPU. Each fresh process warmed up with 140 edits and reported
the median of five 980-edit batches. The table gives medians across 12
alternating process pairs after other tests ended.

| Language | Preference entries | Before (ms) | After (ms) | Reduction |
| --- | ---: | ---: | ---: | ---: |
| English | 0 | 14.691 | 10.106 | 31.2% |
| Chinese | 0 | 11.041 | 8.427 | 23.7% |
| Japanese | 0 | 27.325 | 23.278 | 14.8% |
| English | 1 | 15.208 | 12.943 | 14.9% |
| Chinese | 1 | 11.506 | 10.240 | 11.0% |
| Japanese | 1 | 27.223 | 25.025 | 8.1% |

An exploratory single-batch measurement during other tests was noisy,
especially for Japanese with a learned choice (4/12 pairs faster).
The five-batch comparison during IBus tests and the independent repeat
above each saw lower medians in all 12 pairs for every workload. These
are engine timings on one machine. They exclude IBus delivery, display,
cold start and network latency. Run each workload separately.

```sh
cargo build --locked --release --no-default-features --example input_session_bench
for language in en zh-Hans ja
do
    for mode in mixed learned
    do
        target/release/examples/input_session_bench "$mode" "$language"
    done
done
```

An empty preference cache skips per-row fingerprints and the extra copy of
local scores for a later prediction merge. The first choice can still be
learned. Short lists reuse their storage when the worst possible JSON size
fits. Larger lists keep the exact escaped-byte calculation and reserved
literal row. A regression covers an exact fit and the same label one byte
over budget. In a separate differential probe, all 6,000 generated lists
matched the previous implementation, including labels, weights and order.
All 328 built-in and 91 Japanese pack vectors were byte-identical.

The separate host soak replayed 32,768 edits and 8,192 commits per language
across 32 sessions. Anonymous memory between edits 8,192 and 32,768 rose
by 4 KiB in each process. This short replay cannot establish long-term
desktop memory usage.

### Panel and regression checks

After one missing character went offscreen, the atlas still rebuilt the
visible glyph set on cached Latin frames. The software-rendered test caught
one extra rebuild. Cached Latin frames now skip that work, while the same
unavailable character at two sizes still counts once when visible.

The all-feature library, panel and 36 selected integration targets passed
1,814 tests in one run with 34 opt-in tests ignored. The overlapping
no-default-features library filter `ime` passed 233 tests. Strict Clippy
passed under both feature sets. Private Linux runs passed 26 UI cases,
all four native IBus partitions (including 53 HTTP 503 and 53 timeout
cases) and the custom shortcut gate. They used synthetic inputs, isolated
profiles and software rendering. No personal session or live model was used.
