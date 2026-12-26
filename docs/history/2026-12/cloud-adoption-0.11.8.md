# From cloud reply to committed text

On 2026-12-20 we sent five fixed drafts to OpenAI from a development build
based on Suzaku Map 0.11.8, commit `68b3acdbab427e5078bfb70cf8855889e8650f36`.
Two cases exposed gaps in what counted as success. A Chinese reply added only a
period. A Japanese sentence looked right in the draft but changed on Enter.
The [earlier nine requests](cloud-completion-0.11.8.md) are a separate sample.

## What the models returned

Each row represents one authorized call through the direct Chat Completions
adapter. The input consists entirely of synthetic text. Each `␠` marks a space.
Times are milliseconds. The engine interval includes the typing pause and
polling. The adapter interval covers only the provider call. Numbers refer to
the first page of the mixed list before adoption.

| Model and mode | Keyboard input | Adapter | Engine | First model sentence and slot |
| --- | --- | ---: | ---: | --- |
| gpt-6.1-sol, standard | `Could you␠␠resche` | 3051 | 3361 | 6 · Could you␠␠reschedule our meeting? |
| gpt-6-astra, deep | `Please don't publish this until␠` | 3867 | 4285 | 4 · Please don't publish this until I've approved it. |
| gpt-6-astra, deep | `mingtiankaihui` | 2246 | 2661 | 3 · 明天开会。 (rejected on replay) |
| gpt-6-astra, deep | `ashitanokaigi` | 4003 | 4411 | 4 · 明日の会議について、詳細を確認したいと思います。 |
| gpt-6-astra, deep, revised prompt | `mingtiankaihui` | 4588 | 5002 | 3 · 明天开会的具体安排是怎样的？ |

The initial local choice and raw spelling survived all five responses.
The standard case used a 280 ms pause and a 4000 ms provider budget. Deep
cases used 400 ms and 5000 ms. The last request was within the provider
budget even though the overall interval exceeded five seconds. All cases
used low reasoning effort and a ceiling of 512 completion tokens. The adapter
did not expose usage or cost. This sample cannot establish model rankings,
typical latency, quotation accuracy or a causal effect of the prompt change.

## What the original checks missed

- **Chinese continuation.** Local conversion already supplied `明天开会`.
  The [prompt](../../../src/prediction/prompt.rs) now asks for new wording.
  The [shared policy](../../../src/prediction/policy.rs) checks the suffix
  alone for a Unicode letter or number before admitting a deep continuation.
  Standard mode keeps its own rules. We sent one fresh Chinese draft after
  changing the prompt. The new answer also offered `明天开会主要讨论哪些内容？`.
- **Japanese delivery.** The old check verified the spelling and undo but
  missed a second conversion. The highlighted text contained `確認下い`
  where the provider had written `確認したい`. The [engine](../../../src/ime/adoption.rs)
  now keeps the chosen span intact. It passes the new reading and the written
  context separately to the [Japanese decoder](../../../src/languages/japanese.rs).
  The [live harness](../../../tests/model_cloud_quality_live.rs) now checks the
  draft and selected payload as well. We verified the delivery fix offline.

## Reproduce without provider access

Use the [Linux application test setup](../../development/testing.md#run-application-workflows).
The [local fixture](../../../scripts/fixtures/candidate_wait.py) serves the five
answer sets in a private GTK3 and IBus session. It observes the editable draft,
the selected text and the actual insertion in a GTK text buffer.

```sh
bash scripts/test-linux-apps.sh cloud-wait
SUZAKU_GTK3_QA_SYNC_MODE=1 bash scripts/test-linux-apps.sh cloud-wait
```

Both modes rejected the punctuation-only result and left the local list intact.
In each of the other four cases a number adopted the candidate without
inserting text. Immediate Backspace restored the original spelling and ordered
list. Repeating the number and pressing Enter inserted the chosen sentence
exactly once. The fixture saw one request per case. An adopted draft that
remains open past its typing pause can start a separate request.

The independent panel also displays a page-relative adoption hint and supports
[undo in candidate view](../../shortcuts.md#independent-panel-candidates).
The UI checks used private Xvfb displays and Mesa software rendering. They do
not establish physical keyboard latency, discrete GPU stability or Android
device behavior.

## How much waiting does undo avoid?

We built the host and panel twice in release mode, using the same dependencies,
IBus headers and renderer. Both builds already had the automatic cloud timing
policy. The first used the working tree before the adoption changes. We
reconstructed it from the base commit and the saved diff, then checked the
source hashes. The second used the updated tree.

In a separate comparison, a loopback server replied immediately to the first
draft. If the host sent the same draft again after Backspace, the server held
that reply for three seconds. We checked that the two requests carried the
same input. The clock ran from the start of Backspace until the harness saw
the original ranked choices on the matching, settled panel frame.

| Case | Earlier requests | Updated requests | Earlier wait | Updated wait |
| --- | ---: | ---: | ---: | ---: |
| English, standard | 2 | 1 | 3153 ms | 17 ms |
| English, deep | 2 | 1 | 3422 ms | 17 ms |
| Chinese, deep | 2 | 1 | 3422 ms | 17 ms |

Each cell represents one observation. The harness holds the key for at least
15 ms. The local adapter used a fixed 120 ms standard or 400 ms deep pause.
This comparison measures the effect of avoiding a repeated request. The
three-second delay was artificial.

The normal replay also checks a longer pause. After choosing
`明日の会議について確認したい`, the user waits for the next suggestion ending in
`です。` before pressing Backspace. Both IBus modes returned to the original
list, issued one request per distinct draft and committed the chosen text
once. This sixth case uses a synthetic answer throughout.

### What undo can change

| Question | What the checks establish |
| --- | --- |
| Which draft can receive a reply? | The [prediction worker](../../../src/ime/prediction.rs) accepts the current revision only. Undo retires the revision for the adopted text. |
| Can a provider still be running? | Yes. A controlled provider in the [protocol tests](../../../tests/draft_edits/prediction_protocol.rs) returns after cancellation. Its late result cannot change the restored choices. |
| What stays in memory? | The [engine](../../../src/ime/core_engine.rs) can move one settled list into an undo slot. The spelling and row buffers share a 64 KiB cap. Another edit or a field change discards that list. |
| What reaches the document? | The GTK fixture checks the buffer throughout the choice and undo sequence. Only the final Enter inserts the reviewed text. |
| Can undo reverse a remote call? | A request that already left the device may still run or incur a charge. The local counter only proves that undo avoided a duplicate request. |
| Who handles the shortcut? | IBus owns Backspace during composition. The [panel](../../../src/bin/panel/keyboard.rs) handles its own shortcut only in the focused independent candidate view. |

## Local typing and backspace

We checked the same two release builds with predictions switched off.
The [existing latency fixture](../../../scripts/fixtures/candidate_latency.py)
matched each input to a host revision and a settled candidate frame. The
[earlier measurement notes](candidate-latency-0.11.7.md#how-to-repeat-it)
describe the stages. Each run used a fresh Xvfb display, GTK3 text view,
private IBus session and Mesa software rendering.

For each workload we ran the builds in the order A B B A B A A B, where A
is the earlier tree and B includes the adoption changes. Each language
contributed 100 warm observations per workload per run. We calculated the
95th percentile in each run, then took the median of those values for each
build. For five-key bursts the clock starts at the final key.

All 2,400 paced edits matched with zero transitional frames. The first
burst series showed an increase of about 0.7 ms for English typing and
both Japanese workloads. We repeated the burst series in reverse build
order (B A A B A B B A). Both series matched the final candidate page on
all 9,600 bursts and the host spelling on every one of the 48,000 edits.

Each entry shows A → B in milliseconds. The combined column uses eight
run percentiles per build for bursts. We ran the paced series only once.

| Input | First series | Reverse order | Combined bursts |
| --- | ---: | ---: | ---: |
| English, paced | 7.787 → 7.847 | — | — |
| Chinese, paced | 8.849 → 8.908 | — | — |
| Japanese, paced | 8.975 → 8.927 | — | — |
| English, five letters | 11.498 → 12.219 | 11.375 → 11.232 | 11.458 → 11.718 |
| English, five deletions | 11.595 → 11.419 | 11.061 → 11.061 | 11.230 → 11.166 |
| Chinese, five letters | 11.850 → 11.695 | 9.047 → 7.882 | 10.693 → 9.419 |
| Chinese, five deletions | 10.411 → 10.162 | 8.607 → 8.082 | 9.405 → 8.909 |
| Japanese, five letters | 10.351 → 11.035 | 8.656 → 7.918 | 10.173 → 9.590 |
| Japanese, five deletions | 9.499 → 10.180 | 8.524 → 8.203 | 9.359 → 8.847 |

The first increases reversed in the second series. English typing still
took 0.260 ms longer on the combined measure. The median engine-stage P95
changed by less than 7 microseconds in every workload. The larger variation
in end-to-end timing limits what we can infer about small differences.

To run one build, set `SUZAKU_APP_QA_BIN_DIR` to the directory containing
its matching `panel` and `linux_ime_host` binaries.

```sh
export SUZAKU_APP_QA_BIN_DIR="$PWD/target/release"
bash scripts/test-linux-apps.sh latency
SUZAKU_CANDIDATE_QA_BURST=1 bash scripts/test-linux-apps.sh latency
```

## Regression checks

The first local checks exposed more than the delivery issue. Reattaching
the chosen prefix too early changed the classification of `感じ` in
`同じ感じ`. Dropping the written context could produce `完了下ら` for
`完了` followed by `shitara`. A long Chinese draft ending in `你好` also
lost the authored continuation `，很高兴认识你。`. The fixes keep word
classification, written context and the bounded local tail separate.

All six built-in vocabulary sessions (173 workflows) and both offline pack
sessions (79 workflows with all 14 packs) passed in the isolated GNOME text
editor. The native IBus and custom shortcut suites passed as well. The
candidate panel checks covered 30 paging and caret workflows in each IBus
mode. The separate UI suite passed all 26 checks, including a focused X11
number choice followed by Ctrl+Z and a fresh edit.

The all-feature Rust run passed 3,854 tests with 42 explicit skips and no
failures. After the final shortcut hint adjustment the panel suite passed
477 tests with 31 explicit skips. The CI selection without default features
passed 1,069 with two skips. These runs overlap. Clippy passed with warnings
denied in both configurations. The Rust core also compiled for four Android
API 29 targets. Device behavior remains untested here.

## Running a live case

For a separately authorized live check, follow the [single-case instructions](cloud-completion-0.11.8.md#running-a-single-case)
with `SUZAKU_MODEL_CLOUD_QA_SCENARIO=workflow`. The fixed workflow accepts
English standard or deep, Chinese deep and Japanese deep. It never reads a
personal draft. One invocation selects one case and can incur a charge.
