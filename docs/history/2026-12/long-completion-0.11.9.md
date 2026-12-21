# Long sentence completion in Chinese, English and Japanese

On 2026-12-21 we compared the 0.11.9 input engine at
`e010a78a0c5e6b840fe8142beaf10e5de6fdf1af` with a development build.
We made six OpenAI requests using synthetic drafts. The desktop and timing
replays below used local fixtures. No personal text or installed IME was involved.

## Six requests through the candidate engine

Each draft ran once before the change and once after it. Both runs used
`gpt-6-astra`, the `chat-completions-low` profile, a 512-token output limit,
deep completion, a 400 ms pause and a 5,000 ms provider deadline. The
[opt-in fixture](../../../tests/model_cloud_quality_live.rs) exercised mixed
IBus ranking inside the engine with no previous context or learned preferences.
Each `␠` below stands for one actual space.

| Language | Fixed draft |
| --- | --- |
| Chinese | 为了防止大家用错版本，我们还在核对报告里最后两列的数据。在确认数字完全一致之前，请先不要把这份报告fagei |
| English | The figures in the last two columns still disagree.␠␠Please don't send the report to the client until we've had a chance to␠ |
| Japanese | 資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、このファイルを社外にkyouyuu |

Times are in milliseconds. Engine time includes the typing pause and polling.
Provider time is the interval inside the adapter. Neither includes desktop
rendering. The slots refer to full model sentences in the mixed list.

| Language | Provider before → after | Engine before → after | Slots before → after |
| --- | ---: | ---: | --- |
| Chinese | 4,395 → 3,269 | 4,812 → 3,684 | 2 → 2, 3 |
| English | 2,932 → 2,633 | 3,348 → 3,049 | 5, 6 → 3, 4 |
| Japanese | 2,603 → 1,887 | 3,065 → 2,348 | 2, 3 → 2, 3 |

The original draft and first local choice survived all six calls. The first
model sentence could be adopted and undone without a second dispatch. A
structurally valid answer could still be a bad suggestion.

- **Chinese.** The first run continued `请先不要把这份报告发给你了`. The local
  word had supplied a recipient and a completed action. The revised worker
  verified two written syllables in the dictionary and stopped at `发给`.
  The model continued with `其他人，以免未核对完的数据被误用。`. The offline
  choice `发给你了` stayed available.
- **English.** The earlier first-word shortcuts pushed both sentences to
  the end of the page. Deep mode now favors the complete choices. The new
  replies began with `reconcile the discrepancies` and `review the numbers`.
  The separate words remained available in slots 5 and 6.
- **Japanese.** Both runs offered `共有しないでください。` and
  `共有することはお控えください。`. Long previews had hidden the distinction
  behind the same opening. They now show the new wording near `社外に共有`.

All three revised replies used the explicit `continuations` field with two
endings each. The [adapter](../../../src/model.rs) reconstructed the complete
text locally. A temporary counter in the test build recorded 742 input and
115 output tokens across those three calls, including 17 reasoning tokens.
The baseline lacks comparable token counts. These samples cannot establish
a general speedup, cost reduction or accuracy rate. The later Japanese
lookup and card-layout changes were checked offline.

## From a numbered choice to a single insertion

The [GTK3 fixture](../../../scripts/fixtures/candidate_wait.py) replayed the
endings in private Xvfb, D-Bus and IBus sessions with default and synchronous
input. English used the exact spelling above. Chinese and Japanese started
from an adopted draft, then added the reading. The Japanese setup used
`確認用の` before the example so that a keyboard conversion could start it.
The numbered sentences appeared at 2/3 in Chinese, 3/4 in English and 4/5 in
that Japanese session. Each case selected the first sentence, undid it, chose
the other and inserted the full text exactly once on Enter. Undo did not
resend the restored spelling.

An additional private [standalone panel replay](../../../scripts/test-linux-panel-wait.py) exposed two identical
`…to…` cards. Giving the four folded cards equal room on long drafts and
showing the next word made `…reconcile` and `…review` distinguishable.
Both number keys selected their exact sentences. Ctrl+Z restored the choices.
The two selections and undos shared one loopback response.

To repeat the offline checks, use the [Linux test setup](../../development/testing.md#run-application-workflows).

```bash
bash scripts/test-linux-apps.sh cloud-wait
SUZAKU_GTK3_QA_SYNC_MODE=1 bash scripts/test-linux-apps.sh cloud-wait
bash scripts/test-linux-apps.sh panel-wait
cargo test --locked --all-features --test prediction_protocol long_deep
cargo test --locked --all-features --lib written_alias
```

The first standalone check tried to select a card before a reply arrived.
Four visible cards can all be local. The maintained script waits for a ready
frame. It clears the previous draft with End and Backspace because this
editor has no Select All command. Returning from Settings also restored
editor focus, so pressing 3 typed a literal digit. The script now checks
that Down transfers focus without changing the draft before pressing 3 or 4.
The Rust tests cover the folded captions and the card mapping. Only the
detailed timing replays used temporary fixtures.

For a separately authorized paid check, follow the
[single-request instructions](cloud-completion-0.11.8.md) with
`SUZAKU_MODEL_CLOUD_QA_MODE=deep` and `SUZAKU_MODEL_CLOUD_QA_SCENARIO=long`.
Choose a single language per invocation.

## Editing while the reply is pending

The first delayed replay exposed a local stall in Japanese. We replayed
the three measured provider delays (3,269, 2,633 and 1,887 ms), deleted the
last character 60% into the wait and typed it again. This restored the
same spelling at a new revision. The obsolete reply never appeared in the
observed candidate pages. The current reply was selectable, with one final
insertion. No additional provider requests were needed for these checks.

The maintained `cloud-wait` check holds the first reply until the edit
finishes. It compares both request bodies, verifies the local page while
the new reply is pending and inspects every recorded frame for a retired
ending. This exercises space in English, the last letter of `fagei` in
Chinese and the second final `u` of `kyouyuu` in Japanese. It does not
require a particular network delay.

The table measures the time from Backspace through retyping and observing
a local page in the private GTK3 fixture. The builds differ only in the
Japanese lookup change. Each cell is one observation in a development build
with software rendering. This test does not measure physical key latency.

| Japanese input mode | Before lookup change | After lookup change |
| --- | ---: | ---: |
| Default | 294.9 ms | 36.7 ms |
| Synchronous | 283.9 ms | 41.2 ms |

The [Japanese matcher](../../../src/languages/japanese.rs) repeatedly searched
the dictionary for the same katakana spelling while checking different
sentences. It now skips sentences missing the literal tail and keeps possible
readings at each position for one comparison, including failed lookups. It
discards the table at the end. The sentence still selects the matching
homophone, so `カンジ` can match either `漢字` or `感じ`.

A separate release-mode harness ran the engine offline without default
features. It adopted the indicated prefix and alternated `kyouyu` and
`kyouyuu`. The following medians cover 13 warm edits in each direction
with mixed ranking, excluding a warm-up pair. Times are in microseconds.

| Prefix | Delete before → after | Retype before → after |
| --- | ---: | ---: |
| Japanese draft above, up to `社外に` | 3,161 → 509 | 2,712 → 549 |
| Same prefix with initial `確認用の` | 10,516 → 557 | 8,983 → 572 |
| Same prefix with initial `カクニン用の` | 114,155 → 1,610 | 105,397 → 1,495 |
| Control with `確認用の` and `ふぁいる` | 259 → 260 | 203 → 205 |

The ordered fingerprints of candidate text, caption, kind, source and score
matched before and after for all four prefixes, an empty prefix and
`確認用のファイルを`, with mixed ranking both on and off. A first test
incorrectly assumed every dictionary alias could replace a whole word.
`ファイルメイ` and `ファイル名` showed why matching literal characters
first matters. The regression now compares each dictionary word against
the previous linear lookup, preserving that rule.

## Offline candidate compatibility

The first cross-check shared a Cargo target directory between two source
trees. Both measurement executables had the same bytes, so we discarded
that comparison. We rebuilt the release baseline and working tree in
separate empty directories. We verified distinct libraries, executable
digests and the presence of the new conversion routine in the revised
build. This repeat involved no model calls.

The complete JSON Lines output of the existing [input benchmark](../../../examples/input_hotpath_bench.rs)
matched byte for byte, including candidate order, text, captions, kinds,
sources and score bits. The built-in corpus covered 130 English, 107 Chinese
and 91 Japanese inputs (2,104 rows). Another 91 inputs with nine Japanese
packs in an isolated fixture covered 707 rows. These checks compare offline
results. Deep English model ordering intentionally changed.

Run the following commands from each checkout with its own fresh target
directory and compare the two output files in each pair.

```bash
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target"
cargo run --locked --release --no-default-features --example input_hotpath_bench -- --vectors >"$work/builtins.jsonl"
cargo run --locked --release --no-default-features --example input_hotpath_bench -- --vectors --ja-packs >"$work/japanese.jsonl"
```

With the nine packs loaded, the same temporary timing harness measured
the adopted `確認用の` example at 13,992 → 453 µs for deletion and
10,881 → 364 µs for retyping in mixed mode. Reversing the run order gave
12,853 → 435 µs and 10,102 → 351 µs. All six prefixes in both ranking modes
retained their fingerprints in both orders with the packs and without them.
The empty-prefix control with packs took 42 → 43 µs and 16 → 17 µs in the
first run. The benefit depends on the actual draft.

## Local verification

The full Rust run passed 3,871 tests across 200 groups, with zero failures
and 42 explicitly ignored. The headless subset passed 1,080 tests with two
ignored. Strict Clippy passed for all targets in both configurations.
The private Linux UI gate passed 26 checks. Default and inline IBus,
custom shortcuts, pack startup and slow settings I/O also passed.
Both GTK3 modes covered 24 input, 30 paging, 39 bottom-layout and 42
automatic-layout workflows each. The stock popup passed 47 checks and
the keyboard runner passed 49 groups plus four keypad groups. In those
two private sessions the GNOME document portal reported a denied FUSE
mount. The input checks completed, but portal file access remains unverified.

Android API 29 library checks covered four architectures. These runs did
not exercise an Android device, a personal Wayland session, a hardware
keyboard or live model calls through the graphical windows.
