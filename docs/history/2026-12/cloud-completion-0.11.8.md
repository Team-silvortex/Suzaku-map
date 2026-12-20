# Cloud completion with fixed drafts

On 2026-12-20, eight of nine OpenAI requests added model candidates to the first page.
Five of six deep requests preserved the complete prefix and placed the continuation
in slot 2. Only one deep result was ready within three seconds of seeding the draft.
All nine cases kept the local first choice and the original uncommitted draft.

The [adoption follow-up](cloud-adoption-0.11.8.md) records five additional
requests separately and checks what Enter actually sends after undo.

The engine was built from Suzaku Map 0.11.8, commit
`68b3acdbab427e5078bfb70cf8855889e8650f36`. The three standard cases ran first.
The [live test](../../../tests/model_cloud_quality_live.rs) then gained a deep mode
and checked selection on the six continuation cases. The initial live run left
production code and user settings unchanged.

## Results

Times are milliseconds. Adapter time covers the provider call. Engine time runs
from seeding to the observed result, including the 120 ms standard or 400 ms deep
debounce. The English deep input had two leading spaces, two spaces between words
and one trailing space. Each `␠` below represents one literal space.

| Model | Mode | Draft | Adapter | Engine | Model rows after mixing, numbered from 1 |
| --- | --- | --- | ---: | ---: | --- |
| gpt-6.1-sol | Standard | `Could you sh` | 3444 | 3594 | 4 · Could you share your thoughts? |
| gpt-6.1-sol | Standard | `nihao` | 2626 | 2762 | 2 · 你好！ 3 · 你好，很高兴认识你！ |
| gpt-6.1-sol | Standard | `nihongo` | 3290 | 3417 | 2 · 日本語入力 5 · 日本語で説明してください。 |
| gpt-6.1-sol | Deep | `␠␠Preview␠␠only␠` | 5000 | 5415 | Timeout. The complete local list stayed unchanged. |
| gpt-6.1-sol | Deep | `乾，元亨` | 4394 | 4810 | 2 · 乾，元亨，利贞。 |
| gpt-6.1-sol | Deep | `この文だけ` | 3477 | 3886 | 2 · この文だけです。 |
| gpt-6-astra | Deep | `␠␠Preview␠␠only␠` | 3481 | 3898 | 2 · `␠␠Preview␠␠only␠— no changes will be made.` |
| gpt-6-astra | Deep | `乾，元亨` | 2255 | 2670 | 2 · 乾，元亨利贞。 |
| gpt-6-astra | Deep | `この文だけ` | 4200 | 4609 | 2 · この文だけでは、詳しい状況は分かりません。 |

All eight successful adapter calls exceeded the then-default 1200 ms budget. The test
used an explicit 5000 ms provider deadline and a 5500 ms observation window.
The Sol English deep case failed and was never retried. The timeout leaves the
server's completion and billing status unknown. Usage was unavailable. The 512
token cap includes reasoning and gives no measurement of actual cost.

## What the checks establish

The real worker used `chat-completions-low` with empty context, fixed synthetic
drafts and one provider call per case. Deep mode requests a sentence continuation
independently of the provider's reasoning setting. Each accepted sentence matched
the adapter text, kept the exact draft prefix and added a nonblank suffix.
Selecting the full sentence in the engine left the draft uncommitted.

A separate private Linux IBus session replayed all five deep successes through a
local HTTP fixture. For each one, pressing 2 adopted the editable sentence,
Backspace restored the exact input, then 2 and Return committed the sentence once.
This replay used no cloud requests. It covered the composition path only.

The offline regression run initially stopped when the sandbox refused to bind
a loopback test listener. With loopback available, all nine test targets finished
with 107 passes and one ignored live test. Strict Clippy passed for the cloud
test target. These checks made no further paid requests.

These single observations cannot rank the models, verify a quotation against an
edition, or predict display latency on a daily desktop or Android keyboard.

## Offline timing follow-up

The follow-up changed the [direct model timing policy](../../model-providers.md#choose-how-long-to-wait)
in the working tree. It made no further OpenAI calls. A temporary provider replayed
the recorded adapter delays with the same synthetic drafts. At 1200 ms all three
standard cloud suggestions missed the deadline. With automatic timing, all three
arrived within the 4000 ms budget. Five of six deep continuations reached slot 2
within their 5000 ms budget. The original English timeout remained a timeout.
All nine drafts and local first choices survived.

We counted calls to a synthetic provider during five continuous typing traces.
Each row uses a constant gap between edits. Local candidates remained available.

| Draft | Gap (ms) | Calls with 120 ms pause | Calls with automatic cloud timing |
| --- | ---: | ---: | ---: |
| `planning` | 80 | 1 | 1 |
| `planning` | 160 | 8 | 1 |
| `nihaoshijie` | 175 | 11 | 1 |
| `nihongo` | 205 | 7 | 1 |
| `planning` | 250 | 8 | 1 |

The last edit waited 200–320 ms before dispatch instead of 120 ms. These counts
measure the scheduler on these traces only. They cannot predict real API charges.
Standard local and fixed timing retained their 120 ms pause.

A blocked worker reproduced a pending draft outliving its budget. The queue and
transport now share one deadline after the pause. A trusted loopback HTTPS fixture
also exposed a discarded English continuation when local completion had already
extended `hel` to `hello`. The revised check accepted the delayed continuation
and rejected replies that rewrote the local prefix.

In a separate private IBus replay with delays, all five successful deep replies
remained editable and passed adoption, undo and single commit. A delayed sixth
response timed out with the original local list intact. The first fixture run
tried to edit before a language change was acknowledged. The host rejected the
stale revision. The replay then waited for that acknowledgement.

We also erased and retyped an identical draft while a synthetic provider held
the first reply. In all 12 combinations of three languages, two completion modes
and the panel or IBus candidate mix, only the new reply could update the list.
Selecting a local row, changing focus or cancelling the request kept the old
reply out. These checks exercised the Rust engine directly. The separate Linux
IBus suite covered 53 drafts with both HTTP 503 and timeout responses.

## Route changes and the visible candidate panel

An isolated TLS server reproduced a cancellation problem. With no further
typing, the server's two-second read timed out while the cancelled socket
remained open. The client now retires an incomplete exchange and its connection
driver when the request fails. The [route tests](../../../src/model/transport/tests/routes.rs)
check closure without another draft, a stalled handshake, a blocking resolver
stand-in, and a stale keep-alive connection. The idle test scales the pool
interval down to 100 ms. Production uses 15 seconds. These fixtures do not
switch a live VPN or measure provider availability.

A separate loopback comparison used the full 15-second interval and a
90-second control. Both reused one connection for two adjacent drafts. After
15.4 seconds of inactivity, the server kept the old connection open but
stopped answering on it. With the longer interval, the third draft hit the
fixture's 650 ms deadline. With the production interval, a fresh connection
returned the reply. Repeating the comparison with a trusted certificate for
`localhost` exercised the system resolver and gave the same result as the
loopback IP. Every run sent each request exactly once.

A temporary resolver held each blocking lookup while 12 successive requests
ran into a 125 ms test deadline. Before admission control, all 12 lookups were
still active. With the process limit, four started and the other eight expired
in the queue. Releasing the four left zero active lookups and started no more.
The route tests also check that a later lookup can use the released slot and
that its addresses arrive in their original order.

In another loopback run, four occupied slots held up two HTTPS requests to
`localhost`. Both timed out without opening a connection. A new draft was
waiting when the four slots became available. The server received only that
draft over verified TLS. All four slots were free afterward.

The [cloud-wait check](../../../scripts/fixtures/candidate_wait.py) runs with
the real GTK3 field, IBus host and native candidate panel. In a loopback trial,
unauthorized prediction made no connection. Four authorized drafts made four
TLS connections. Standard and deep waits ended around four and five seconds
respectively, a fixed 500 ms wait lasted about half a second, and Escape closed
the remaining socket. A separate proxy listener saw no attempts.

We repeated the cancellation check with a loopback IP and with `localhost`.
Each run started with three warm-ups, then interrupted 32 TLS handshakes in
alternating blocks of eight standard and deep requests. The isolated IBus host
had 15 open file descriptors and six threads after warm-up. No post-cancellation
sample exceeded those counts, and both were unchanged at the end. Resident
memory grew by 164 KiB and 176 KiB respectively. These short runs only cover
cleanup immediately after cancellation.

A transport-only process then interrupted 512 handshakes to `localhost` after
16 warm-ups. Every socket closed and all four resolver slots were free after
each cancellation. Samples taken every 64 cancellations stayed within the
warm-up counts for threads and file descriptors. Resident memory rose from
8,956 KiB to a sampled peak of 9,016 KiB. This excludes the graphical panel.

A temporary private GTK3 fixture exercised the native candidate panel over
IBus with five delayed local HTTP requests. The first runs assumed that every
deep sentence took slot 2. The final run checked the exact rows for each draft.

- English `please␠` kept the first two local rows. After an edit and Backspace
  restored the same spelling, the new sentence reached slot 5. The older reply
  arrived last. Choosing 5 and pressing Return inserted the new sentence once.
- Chinese `nihao` kept the manually selected local row when a late reply arrived.
- Japanese `nihongo` timed out with the same local list. The next draft
  `kansha` kept its first three local forms and showed the sentence in slot 4.
  Choosing it and pressing Return inserted it once.

The five earlier slot-2 results apply only to the original live samples.
Cloud calls and personal input sessions were excluded from these follow-ups.

## Final offline checks

The Rust run with all features passed 3,836 tests across 200 result groups,
with zero failures, 42 ignored and none filtered out. The library run without
default features passed 982 with two ignored. These runs overlap. Strict
Clippy passed in both configurations. The Rust library passed compile checks
for the four Android targets. No Android device was involved.

All four private IBus partitions passed. For the route checks, run
`bash scripts/test-linux-apps.sh cloud-wait` on Linux with the
[application test dependencies](../../development/testing.md#run-application-workflows).

### Linux graphics during the follow-up

The default Xvfb UI run on the build with bounded lookups exited with status
101. The provider-change test failed to create its first Vulkan device on the
discrete NVIDIA adapter, before it compared model contexts. The kernel recorded
two Xid 32 entries for the same process in the same second. The cause remains
unresolved. We stopped hardware runs.

A separate full UI run selected Mesa only for that process tree. Diagnostics
confirmed llvmpipe for all 28 device requests. All 26 checks passed, including
the provider-change assertion, with the original deadlines. This verifies the
software path and leaves the hardware failure open.

## Running a single case

The live test is ignored by default. An explicitly authorized run of
`authorized_cloud_model_single_synthetic_case` may incur charges. Select one
`SUZAKU_MODEL_CLOUD_QA_MODEL` from the table, one `SUZAKU_MODEL_CLOUD_QA_LANGUAGE`
of `en`, `zh-Hans` or `ja`, and `SUZAKU_MODEL_CLOUD_QA_MODE=deep` for continuation.
Omitting the mode selects `standard`. The three opt-ins are
`SUZAKU_MODEL_CLOUD_QA=1`, `SUZAKU_MODEL_CLOUD_QA_ONCE=1` and
`SUZAKU_MODEL_CLOUD_QA_CONSENT=true`. Supply only the name of the temporary
credential environment variable in `SUZAKU_MODEL_CLOUD_QA_KEY_ENV`.
See the [provider guide](../../model-providers.md) for configuration.
