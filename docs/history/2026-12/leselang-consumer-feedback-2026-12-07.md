# LeseLang consumer feedback: capability discovery and native application integration

Recorded 2026-12-07 for Team Silvortex / LeseLang maintainers.
Prepared from Suzaku's completed compatibility refresh, not a new runtime,
release or performance acceptance run.

## Summary

The scalar worker remains a useful model-independent application boundary.
The new `--describe-operations` command closes our earlier capability-discovery
request: Suzaku can inspect the selected worker without submitting a program,
draft or grant. The final worker passed all 48 Suzaku interoperability methods.
No blocking upstream scalar-protocol defect was reproduced in that scope.

The next improvements should reduce the work each application repeats:
portable consumer-conformance vectors, explicit discovery evolution rules,
a shorter worker-only upgrade recipe, and privacy-safe failure classification.
These are integration requests, not a request to enlarge authority, add a model
provider dependency or turn LeseLang into an operating-system controller.

## Evidence and applicability

| Item | Inspected or tested identity |
| --- | --- |
| Suzaku | 0.11.0/build 59; base `d51ac13d30e2703ac7b969ee7f0946d203f13215`, with the compatibility changes still uncommitted |
| Final LeseLang checkout | `a7be15b66108fbfe9a6a914cec03f6fb213ae173`, clean |
| Interface | Scalar worker v4, transport v1, discovery schema 1, explicit `lese.operations` |
| Local Linux worker SHA-256 | `8726aae0118e3e9db82981ff1b76387682b640e9a60c175f0028d2adab41b0bb` |
| Application catalog | 28 operations overall; isolated and native targets each declare a different 25-operation subset |
| Capacity | 32 worker declarations per target; seven slots remain. Suzaku retains its own 64-effect budget despite the worker's 256-request ceiling |

The [refresh record](leselang-upstream-refresh.md) owns the build details,
retained failures and complete verification scope. In brief: final-worker
interoperability 48/48; old-worker execution compatibility 47/47 with unavailable
discovery explicitly rejected; selected all-feature Rust targets 1,407 passes
and 31 original explicit ignores; strict Clippy passed. Seven private real-IBus
protocol groups passed separately. That last result is **not** an end-to-end
worker-to-native-script test. The assistant still proposes one typed operation
at a time, and CLI scripts still use isolated drafts.

This report does not establish new GUI acceptance, real-model quality, physical
keyboard behavior, cross-platform runtime support or performance improvements.

## What the earlier feedback has already achieved

The [2026-12-03 feedback](leselang-consumer-feedback.md) remains an immutable
record of its older versions. Its follow-up status is:

| Earlier topic | Current status and ownership |
| --- | --- |
| Discover scalar worker capabilities independently of the GUI catalog | Addressed upstream by `--describe-operations`; now exercised by Suzaku's explicit `worker-check` |
| Keep worker and embedding contracts distinct | Current upstream guidance distinguishes fixed `main`/named strings/32 declarations from embedding's typed entries and configurable limits; no extension is needed for our present tasks |
| Keep multi-call observation consistency with the application owner | Upstream now documents a revision-fenced example; Suzaku added owner-checked candidate reads. Neither promises an automatic multi-call snapshot |
| Reuse a program with separate input data | Already supported upstream; Suzaku's earlier argument forwarding closed its own adapter gap |
| Direct Rust embedding dependencies | Still a separate open integration constraint, not a new regression or a blocker for the worker path |

The current [version policy and build-inventory tooling][versions] also already
separate a registered release baseline, a development checkout and delivered
artifact bytes. The suggestions below build on those tools rather than asking
LeseLang to invent another identity mechanism.

## New feedback and proposed acceptance criteria

Priorities below describe suggested integration work order, not security
severity or a release-blocking defect classification.

### F1 — Ship reusable, byte-exact consumer-admission vectors (first priority)

**Observed:** Suzaku had an off-by-one error in its adapter: it counted the
payload but omitted the terminating LF from three frame boundaries. The
[upstream contract][protocol] already says to include LF. This was a **Suzaku
bug**, not an upstream specification failure. Restoring the old comparisons
made the fixed boundary tests fail, and correcting them made the affected
regression pass. The test runner also initially reported exit 1 despite 47
successful methods because its expected method count was stale; that was a
second consumer-maintenance error, not a worker failure.

**Request:** extend or package the existing [application-operation fixtures][fixtures]
as a small language-neutral conformance corpus for downstream decoders and
dispatchers. Keep two roles explicit: testing a real worker's emitted behavior,
and feeding synthetic bad frames to a host's admission code. Upstream already
has a portable [external-worker wire probe][probe]; these are complementary.

Useful cases from our adapter include exact-limit and one-byte-overrun frames
(including LF), compact inner JSON versus outer framing, duplicate keys,
noncanonical or overflowing `u64` strings, a report-leading BOM versus U+FEFF
inside a quoted result, trailing output, and a valid report followed by a
nonzero process exit. Use reproducible vector generators where storing large
payloads would be wasteful. Preserve duplicate-field examples as raw text or
bytes; parsing and reserializing them first can erase the defect being tested.

**Acceptance:** vectors have stable case IDs, byte/counting rules, expected
admission outcomes and expected host-dispatch/commit counts. A host can consume
them without importing a JavaScript GUI runtime. Keep process/deadline scenarios
separate from deterministic codec vectors. Suzaku can contribute its
[controlled-worker cases](../../../tests/leselang_worker.rs),
[transport boundaries](../../../src/leselang/transport.rs) and
[real-worker tests](../../../scripts/test-leselang-integration.py), generalized
to the existing meter fixture instead of publishing Suzaku-specific grants.

### F2 — State discovery evolution rules explicitly (first priority)

**Observed:** machine-readable discovery works well, but not every numeric
field means the same thing. A larger catalog capacity need not enlarge our
catalog or grant set. In contrast, `initial_fuel` and `exchange_timeout_ms`
describe worker-selected execution behavior rather than negotiated host maxima.
Suzaku currently checks those defaults exactly and keeps stricter host budgets.
The [schema-1 example][capabilities] supplies values and the protocol explains
counting units; consumer evolution policy deserves an equally explicit example.

**Request:** add a compatibility matrix distinguishing required fields and
encodings, additive metadata, advertised maxima, and execution defaults. Specify
what a consumer should do with a new schema, a new profile, unknown fields,
reduced capacity, or changed defaults. Do not silently raise the old default
profile or reinterpret a v4 field to obtain compatibility.

**Acceptance:** a reference consumer preserves its own limits, rejects missing
or incompatible requirements, treats unsupported discovery as unavailable, and
does not turn a capability check into authorization. Old-build compatibility is
an explicit, previously verified choice, never an automatic execution fallback.
Larger capacities alone do not make tests or budgets less strict. No immediate
increase from 32 declarations is requested; our two targets each still fit.

### F3 — Add a short worker-only upgrade receipt recipe (documentation priority)

**Observed:** both inspected development commit titles were `0.3.1`, while the
registered baseline, Rust package metadata and `--version` remained `0.3.0`.
That is consistent with upstream's separation of development and registration;
it is not evidence of a broken release. It nevertheless makes a brief consumer
status such as "using 0.3.1" misleading. We had to retain exact source and
executable identities separately from successful protocol discovery.

**Request:** place a concise native-worker-only recipe beside the scalar
quickstart. Join the existing `build-manifest.mjs create/verify` workflow with
`--describe-operations` and the downstream's own acceptance result. The current
inventory tool already supports worker-only artifacts; no duplicate build-info
command or mandatory JavaScript SDK is needed.

**Acceptance:** the example distinguishes registered baseline, actual checkout
and dirty state, package/protocol versions, artifact hash and consumer test
scope. It demonstrates development trials separately from a clean registered
release using `--require-baseline`. Explain that byte verification relies on a
trusted inventory/distribution channel and does not prove source provenance by
itself; an executable's capability response proves even less. This report
inspected the existing tool and documentation, not a new inventory acceptance run.

### F4 — Consider versioned, redacted terminal failure categories (next interface work)

**Observed:** scalar v4's terminal error carries a bounded diagnostic string;
host replies already distinguish `rejected` and `uncertain` with an error code.
These are different layers. Compiler diagnostics can contain source or input,
so Suzaku deliberately collapses a valid worker error to `leselang_worker_rejected`
instead of displaying or parsing its text. The final upstream patch changed
"JavaScript" to "host" in some diagnostics; our behavior correctly did not
depend on that wording. See the [terminal contract][protocol] and
[Suzaku's error admission](../../../src/leselang.rs).

**Request:** for a future explicitly selected contract, consider stable,
low-cardinality terminal reason codes and a phase indicator separate from raw
diagnostics. Suggested categories include admission, compilation/type checking,
resource budget, rejected host exchange and uncertain completion. These names
are proposals, not fields Suzaku currently accepts. Do not add fields to v4's
exact terminal envelope without a compatible, versioned selection mechanism.

**Acceptance:** codes do not embed source, arguments, paths or credentials, and
human wording/localization can change without changing behavior. A failure after
an effect is never represented as rollback or permission to retry. Even an
evaluator phase is not proof of application state: the host retains its receipts
and reconciles uncertain writes through a freshly authorized read. No automatic
retry is requested. This is a diagnostics/UX improvement, not a newly observed
execution-correctness failure.

### F5 — Extend the model-neutral application recipe, not the model API (follow-up)

**Observed:** the same Suzaku typed catalog can serve manual commands and model
proposals without making model output authoritative. The application owns live
grants, revisions, session identity, dispatch and acceptance. Existing upstream
[guarded-job and revision-fence examples][guarded] already explain important parts
of this boundary; we should reuse them, not request another Agent control API.

**Request:** add a small native draft-editor walkthrough connecting proposal,
application preview/authorization, typed dispatch and owner receipt acceptance.
Demonstrate a focus/context change, changed revision, revoked grant, cancellation
and a late completion. The input may be a deterministic stub: the reference
must not require any model vendor, cloud account or network service.

**Acceptance:** proposed text cannot enlarge grants; an old result cannot edit
a new draft or input context; cancellation does not imply rollback. A draft edit
does not become system text submission, keyboard injection, shell access or
whole-computer automation. Keep application policy outside the evaluator.
Suzaku's own multi-step native script support still needs separate design and
end-to-end acceptance; the current 48-method isolated gate and seven-group IBus
gate must not be combined into a claim that it already exists.

## Carry-forward constraints and recommended sequence

The direct-embedding Serde issue remains separate: Suzaku declares `^1.0.229`,
while the selected upstream HIR/syntax/runtime-core production manifests pin
`=1.0.228`. We re-read those declarations; we did not run a new embedded
dependency-resolution trial. The VM's own Serde dependency is development-only.
Keep the earlier dependency-policy question open without requiring either
project to weaken its lockfile or block the independent worker path.

Recommended order: contribute F1 vectors; document F2/F3 using existing tooling;
discuss F4 before selecting a new terminal contract; develop F5 jointly with a
real native-application acceptance plan. No new grammar, signed-integer type,
unbounded catalog, model integration or transport replacement is required for
the currently verified Suzaku workflows.

This report is saved for maintainer handoff only. No upstream issue or message
was posted, no upstream files were edited, and no commit, push, release,
installation or personal service/configuration change was made for this report.

[protocol]: https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/docs/operations-host-protocol.md
[capabilities]: https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/fixtures/application-operations/worker-capabilities-v1.json
[fixtures]: https://github.com/Team-silvortex/leselang/tree/a7be15b66108fbfe9a6a914cec03f6fb213ae173/fixtures/application-operations
[probe]: https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/consumer/javascript/agent/operations-wire.test.mjs
[versions]: https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/docs/versioning.md
[guarded]: https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/docs/guarded-jobs.md
