# LeseLang consumer feedback from Suzaku Map

13 December 2026 · Team Silvortex · Suzaku Map 0.11.6, build 65 · Linux

**Request for the LeseLang maintainers.** Please document how source nesting
affects a scalar task and expose a stable, optional reason when compilation
stops before the first exchange. A small change in how a generator writes
the last read made the same number of operations runnable. Typed helpers
also let us keep a five-row review in one read-only task. We found no need
to raise the runtime limits or change the authority model.

## What we measured

Suzaku's [candidate observation example](../../../examples/leselang/candidate-observation.lese)
reads one revision, a candidate list for that revision and three fields for
one row. Observing the kind, source and weight of each of N rows this way
takes `2 + 3N` reads. Reusing the revision keeps later reads tied to the
same draft. The generated tests return the list and discard the metadata
after reading it. They measure the calls needed to observe those fields.

We ran the production CLI on isolated English `hel` and Chinese `shi`
drafts. Both produced six candidates. Only `suzaku.read` was granted.

| Shape | Planned reads | Result on both drafts |
| --- | ---: | --- |
| Four distinct rows, one nested `bind` per read | 14 | Passed |
| Four rows plus the fifth row's kind | 15 | Passed |
| Also read the fifth row's source | 16 | Rejected |
| All five rows, still fully nested | 17 | Rejected |
| All five rows, typed helpers | 17 | Passed |
| Same five rows twice using the helpers | 32 | Passed |
| Same five rows three or four times | 47 or 62 | Rejected before dispatch in the instrumented reproduction |

Successful runs retained the original seed and revision zero, and the
returned list matched the host list. A separate test repeated only row zero
on English, Chinese and Japanese `nihon` drafts. All three passed at 15 and
failed at 16 nested reads. This separates expression shape from candidate
availability. Suzaku reported `leselang_worker_rejected` with no stdout
on these rejected tasks.

### Why the two rejections differ

- **Nested calls.** The [parser][parser] limits call depth to 16. The
  innermost host call in 16 nested bindings is one level deeper. With the
  same 16 reads, returning the last call directly removes a level and passes
  in the meter reproduction below. Its final value comes from a different
  read, so this rewrite is only suitable when that is the desired result.
- **Grouped calls.** With three or four groups, the worker reported
  `catalog expression control source rejected`. The [catalog compiler][catalog]
  uses that message for its control error family. We could not identify the
  particular sublimit from the response. The two failures had zero exchanges
  and zero accepted Effects. Neither result establishes a general 32-call
  ceiling.
- **Independent budgets.** Discovery advertises 256 worker requests.
  [Suzaku](../../../src/leselang.rs) admits at most 64. Twenty distinct
  rows would cost 62 reads and 21 would cost 65. Those are budget estimates.
  The repeated five-row tests above do not exercise a 20-row candidate list.
  A count below either ceiling does not guarantee that a program compiles.

Here is the passing five-row form. The synthetic drafts have at least five
entries. Production callers must check availability before requesting a row.

```lese
fn row(pos: integer, rev: integer) =
    bind(kind: suzaku.candidates.kind_at(index: pos, revision: rev), body:
        bind(origin: suzaku.candidates.source_at(index: pos, revision: rev), body:
            suzaku.candidates.weight_at(index: pos, revision: rev)))

fn five(rev: integer) =
    bind(r0: row(pos: 0, rev: rev), body:
        bind(r1: row(pos: 1, rev: rev), body:
            bind(r2: row(pos: 2, rev: rev), body:
                bind(r3: row(pos: 3, rev: rev), body:
                    row(pos: 4, rev: rev)))))

fn main() =
    bind(start: suzaku.revision(), body:
        bind(listed: suzaku.candidates.list_at(revision: start), body:
            bind(b0: five(rev: start), body: listed)))
```

## Proposed follow-up

| Priority | Owner | Acceptance check |
| --- | --- | --- |
| First | LeseLang compiler and worker | Offer an opt-in, versioned reason for syntax depth and a distinguishable family for control compilation failures. A client can show an actionable hint without parsing free text or retaining program text, arguments or candidate content. Ordinary v4 envelopes stay compatible. |
| First | LeseLang documentation and fixtures | Add the two 16-read shapes and a grouped helper case to the scalar examples. Distinguish parser depth, expanded control limits, Fuel and request counts. Document which limits are stable and which are implementation details. |
| Next | Suzaku | Read metadata for selected or visible rows only. Keep indices zero-based in scripts, check the displayed row at approval and retire reads after a revision change. Do not retry uncertain edits or silently join results from different drafts. |
| Next | Joint integration | Publish a target-by-target capacity example. Native uses 29/32 declarations, local 27/32, settings 5/32. Show how to check a proposed addition while preserving existing names, signatures, grants and order. No catch-all operation is needed. |

We checked the [7 December requests](leselang-consumer-feedback-2026-12-07.md)
against the pinned source. The [admission
corpus][corpus], [discovery compatibility policy][protocol] and [worker
upgrade receipt][receipt] cover F1–F3. We verified their presence. We did
not rerun the upstream multi-language corpus here. The optional v1 diagnostic
covers selected compile errors. Neither rejection above provided a structured
diagnostic, even with the option explicitly selected in a separate probe.
This narrows F4 to two reproducible cases. For F5, the [adoption and undo
record](leselang-undo-adoption.md) illustrates why the owner must keep the
original spelling, revision and approval separate from a proposed edit.

## Reproduce with the standalone worker

This Linux fixture needs only Python 3, `timeout` and the trusted pinned
worker. Set `WORKER` to its absolute path. The only host operation is a
synthetic integer read returning 7. The driver has no draft, live application
or model. It is a test fixture for this binary, with no production dispatcher.
Each case gets one fresh process. The normal Suzaku client keeps profiling
and compile diagnostics off.

```sh
# Point WORKER to a trusted, locally built leselang-agent-worker.
timeout 15s python3 - "${WORKER:?set WORKER first}" <<'PY'
import json
import subprocess
import sys

def nest(count, call, tail, name="x"):
    for i in reversed(range(count)):
        tail = f"bind({name}{i}: {call}, body: {tail})"
    return tail

def run(label, source):
    scope = dict(window="meter", epoch="sample", session="run1")
    op = dict(name="meter.read", parameters={}, result="integer", capability="meter.read")
    start = dict(agent_worker_version=4, kind="start", profile="lese.operations",
                 scope=scope, source=source, arguments={}, grants=["meter.read"],
                 compile_diagnostics="v1", operations=[op])
    with subprocess.Popen([sys.argv[1], "--profile-operations=v1", "--serve"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL, text=True) as p:
        ready = json.loads(p.stdout.readline())
        assert ready == dict(agent_worker_version=4, kind="profile_ready", profile_version=1)
        print(json.dumps(start), file=p.stdin, flush=True)
        count = 0
        while True:
            frame = json.loads(p.stdout.readline())
            if frame["kind"] != "request":
                break
            r = frame["request"]
            count += 1
            assert r["operation"] == "meter.read" and r["arguments"] == {}
            assert r["request_id"] == count <= 62
            assert all(r[k] == v for k, v in scope.items())
            reply = dict(transport_version=1, **scope, request_id=count,
                         status="ok", value="7", error=None)
            answer = dict(agent_worker_version=4, kind="reply",
                          challenge=frame["challenge"], reply=reply)
            print(json.dumps(answer), file=p.stdin, flush=True)
        code = p.wait(timeout=3)
        profile = frame["worker_profile"]
        assert count == profile["exchange_count"]
        print(label, frame["kind"], code, count, profile["effects_accepted"],
              "diagnostic" in frame)

read = "meter.read()"
for n in (15, 16, 17):
    run(f"bound-{n}", "fn main() = " + nest(n, read, "x0"))
    run(f"direct-{n}", "fn main() = " + nest(n - 1, read, read))
row = nest(2, read, read)
five = nest(4, "row()", "row()")
for g in (1, 2, 3, 4):
    body = nest(2, read, nest(g, "five()", "x1", "y"))
    run(f"group-{g}", f"fn row() = {row}\nfn five() = {five}\nfn main() = {body}")
PY
```

Columns are case, terminal kind, exit code, exchanges observed, Effects
accepted and presence of a structured diagnostic. The two 16-read runs
have different outcomes even though the host returns the same constant.

```text
bound-15 report 0 15 15 False
direct-15 report 0 15 15 False
bound-16 error 1 0 0 False
direct-16 report 0 16 16 False
bound-17 error 1 0 0 False
direct-17 error 1 0 0 False
group-1 report 0 17 17 False
group-2 report 0 32 32 False
group-3 error 1 0 0 False
group-4 error 1 0 0 False
```

## Build and verification scope

- Suzaku working tree on `dd98000a9b699f6b1f48cafc34dd3034b3ea75bf`.
  The release-profile CLI used Rust 1.95.0, the lockfile and no default
  features. SHA-256 `5d628d83def4ee4c4b52da5912cd3f407b3c5756e4e75682353929443c4c11da`.
- LeseLang 0.3.7, [source revision][source]
  `14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d`. The worker matched the
  [earlier local build](leselang-037-highlighted-candidate.md) at SHA-256
  `46a1c84d18caf24e2345eea7dcaae7ada24b802a7ab9987cb9f93db5717281b1`.
  Scalar `lese.operations`, worker v4, transport v1, discovery schema 1.
- The [official-worker suite](../../../scripts/test-leselang-integration.py)
  passed 54/54 methods. Separately, the [private IBus host checks](../../../scripts/test-leselang-native.py)
  passed 9/9 groups. The worker ran isolated tasks. The native checks used
  synthetic input clients without submitting text to a desktop application.
- The registry has 37 distinct operations and 33 Assistant proposals. Native
  CLI scripts remain unavailable. No real model or end-to-end native script
  ran. The [panel measurements](input-performance-0.11.6.md) measure Suzaku
  rendering and window lifetimes independently of the LeseLang evaluator.

[source]: https://github.com/Team-silvortex/leselang/tree/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d
[parser]: https://github.com/Team-silvortex/leselang/blob/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d/crates/leselang-syntax/src/lib.rs#L638-L642
[catalog]: https://github.com/Team-silvortex/leselang/blob/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d/crates/leselang-hir-core/src/catalog_source.rs#L125
[protocol]: https://github.com/Team-silvortex/leselang/blob/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d/docs/operations-host-protocol.md#discovery-compatibility-policy
[corpus]: https://github.com/Team-silvortex/leselang/blob/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d/fixtures/application-operations/consumer-admission-v1/README.md
[receipt]: https://github.com/Team-silvortex/leselang/blob/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d/packages/README.md#keep-a-worker-only-upgrade-receipt
