# Shared assistant operation preparation

Recorded 2026-12-07 on Suzaku 0.11.0/build 59, based on
`d51ac13d30e2703ac7b969ee7f0946d203f13215`. The preceding uncommitted LeseLang
refresh and feedback documents are retained. This is a bounded architecture
increment, not a release, installation or real-model acceptance run.

## Why the boundary changed

The raw assistant proposal contract accepts canonical unsigned integer strings,
including `u64::MAX`. That remains useful structural validation and its existing
tests remain unchanged. The panel, however, can only prepare candidate indices
0–31. Previously a structurally valid model reply with index `32` could enter
accepted conversation history and only then fail in panel plan preparation.
Execution already failed closed; the defect was inconsistent admission and UX,
not a privilege bypass or an unauthorized native edit.

## One preparation policy, separate execution ownership

The new [operations module](../../../src/assistant/operations.rs) owns a pure
projection of the existing registry and the assistant's static preparation
rules. It does not read a frame, service, file, credential or model state.
`AssistantProposal::prepare` returns an immutable `PreparedAssistantOperation`
with private fields, no `Debug`/serialization, and no target, grant or revision
state. Returned argument objects are copies. The owner may format arguments
with a fresh revision only where the existing operation declares one; this is
not proof that the revision is current or that any capability is granted.

The raw proposal and response `validate`/`validate_for` contracts stay unchanged.
`AssistantTask::run` adds preparation after response validation and before it
can produce an accepted completion. This applies to every injected provider,
not just HTTP. Invalid preparation leaves the previously accepted conversation
unchanged, ends the pending task, makes no retry and permits a new explicit
request. Cancellation/deadline checks still surround result acceptance.

The HTTP adapter generates its advertised operations from the same projection;
its prompt and structured schema specify zero-based candidate indices 0–31.
The schema guides generation, not authority or complete validation: control
characters, literal bounds and actual candidate availability still have their
own checks. Future unknown argument shapes fail closed in this projection.
New operations using existing shapes still need reviewed UI labels and the
existing catalog-to-plan tests.

The panel now wraps the shared prepared value instead of maintaining another
text/index validator and revision assembler. Slash commands retain their exact
grammar, literal text, one-based UI indices, error categories and labels.
Both local commands and model proposals converge on the same prepared data.
The operation count stays 28 overall and 25 per target. The native owner still
checks actual candidate availability, target identity, revision and fresh
one-time authority, and accepts an authoritative receipt. No automatic execute,
system commit, native CLI script or model-context import was added.

## Retained negative controls

With the preparation API present but the task-delivery gate deliberately not
yet added, the new synthetic history regression failed: index `32` was accepted
instead of returning `InvalidProposal` (0 passed, 1 failed, 942 filtered;
actual process exit 101). The test also covers `u64::MAX` and recovery with 31
after the corrected implementation; the initial failure stopped at its first
case and is not claimed as two separately observed failures.

The new schema/projection regression independently failed against the old HTTP
schema: it had no bounded index enumeration (0 passed, 1 failed, 942 filtered;
actual exit 101). After adding the gate and using the shared projection/bounds,
the focused assistant groups passed: library 84/84 with 862 unrelated tests
filtered; panel 83 passed, one original explicit ignore and 346 filtered.
That command exited 0 in 18.687 seconds. No old assertion, timeout or authority
check was loosened.

Six new tests cover all eight indexed operations at 0, 31, 32 and `u64::MAX`,
history preservation/recovery, all 25 advertised shapes, unknown-shape rejection,
immutable data/forged authority, and schema/preparation agreement. Existing raw
integer validation and panel command tests retain their assertions.

Strict all-target/all-feature Clippy initially rejected a nonminimal Boolean
expression in the new index guard (actual exit 101). The guard was rewritten
equivalently with `is_none_or(index >= limit)`, without suppressing the lint or
changing a limit. The final strict command (`-D warnings`) exited 0 in 40.779
seconds. Final runtime checks below use that corrected source.

## Final verification scope

The single final all-feature related-target command exited 0 in 103.097 seconds:

```sh
cargo test --locked --all-features --lib --bin panel --bin suzaku_tool --test leselang_worker -- --test-threads=1
```

| Selected target | Passed | Failed | Original explicit ignores | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Library | 944 | 0 | 2 | 0 |
| Panel | 401 | 0 | 29 | 0 |
| CLI | 53 | 0 | 0 | 0 |
| Controlled worker fixtures | 15 | 0 | 0 | 0 |
| Total | 1413 | 0 | 31 | 0 |

These are four selected targets, not the complete project suite or a fresh
GPU-window/IBus acceptance run. The earlier equivalent guard also passed these
targets (97.157 seconds); the final result above is an independent completed
run, not a combination of partial retries.

The separate GPU-free assistant group passed 84 tests with no failures/ignores
and 809 unrelated tests filtered (`cargo test --locked --no-default-features
--lib assistant -- --test-threads=1`, actual exit 0, 12.225 seconds). It includes
private synthetic HTTP requests, not real model calls. These overlapping tests
are not added to the 1413 total.

Formatting and whitespace checks passed. Documentation guards passed 52 tests,
package-documentation guards 21, and functional-tensor guards 34. Navigation,
language references, immutable archive checks and all 300 packaged audit links
passed. The tensor retains its previous evidence and maturity scores and binds
the updated source digest
`092697b44aa17f9dba882b0c74bffbf40b44ab63205e364284f2e66cdbb58a54`.

Transient logs are under `/tmp/suzaku-assistant-preparation.4wiUjj/`. Earlier
Lese interoperability, private IBus, GPU-window and release receipts retain
their own exact source and scope; they are not relabeled as new acceptance.
Only synthetic providers and private test state are used. No real service,
personal input session, installation, version metadata, dependency, commit,
push, release or recurring task is changed by this increment.
