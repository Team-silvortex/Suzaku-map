# LeseLang consumer feedback

Recorded 2026-12-03 for LeseLang and Suzaku maintainers. Suzaku's isolated task
adapter now passes named strings through the existing worker-v4 contract, so one
program can handle different English, Chinese and Japanese input fragments.
This closes a Suzaku integration gap; it does not require a language or protocol
extension. The remaining feedback concerns future worker capability discovery,
embedding dependencies and application-owned consistency.

The selected evaluator is the source-built worker at LeseLang commit
`1122a926b1aa80973dc526dc17180d39ff1fa577`. Suzaku's base is
`6877427c7fe3a9d2da3b95fb874817efddba0fe7`, version 0.10.8/build58, with the
preceding uncommitted candidate-metadata work retained. These findings describe
those versions, not every later LeseLang revision.

## Reusing a task with separate input data

The [new example](../../../examples/leselang/task-inputs.lese) takes
`fragment: string`, reads the host revision, appends that fragment using the
returned revision, and reads the final seed. The same source turns `hel` + `lo`
into `hello`, `ni` + `hao` into `nihao`, and `nihon` + `go` into `nihongo`.
The local candidate lists include `hello`, `你好` and `日本語`, respectively.
Each task uses three successful host operations and advances the revision once.

`--arg NAME=VALUE` and `--arg-file NAME=FILE` supply data independently of source,
initial draft and capability grants. They preserve empty strings, whitespace,
Unicode, additional equals signs, and text resembling source code or CLI options.
Such text does not become a program or permission. The original `run` API and
`RunOptions` stay unchanged; Rust callers opt into `run_with_arguments`.

The adapter follows the existing contract: at most eight distinct ASCII names,
4096 UTF-8 bytes per string, 16 KiB total value bytes, no NUL, and no reserved
names. Files use the existing bounded regular-file reader. Invalid local input
fails before worker lookup; entry-name/type binding and grant checks run in the
official evaluator before any operation. Diagnostics contain no argument values
or filenames. The [current guide](../../development/leselang-integration.md#reusable-task-inputs)
owns the full interface and data-output boundaries.

This behavior already existed upstream in the
[scalar host contract](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/docs/operations-host-protocol.md)
and [worker implementation](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/hosts/registered/src/worker/operations.rs).
Suzaku had always sent an empty `arguments` object. Updating that consumer
boundary enabled reuse without modifying the compiler, VM or operation catalog.

## Feedback for the LeseLang maintainers

### Keep worker and embedding capabilities distinct

The worker compiles `main` and binds entry inputs as strings. Rust embedding
already provides selectable entries and typed scalar task inputs through
`compile_entry`, `compile_task` and `start_with_arguments`; see the
[embedding API](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/crates/leselang-vm/src/embedding.rs).
The current string entry is sufficient for Suzaku's fragment workflow. If later
tasks need multiple entries or typed non-string inputs over stdio, expose them
through an explicitly versioned worker extension rather than implying those
features are missing from the language or adding unknown fields to v4.

### Make worker limits easy for consumers to discover

Worker v4 accepts 1–32 operation declarations. Suzaku has 24 distinct operations
overall but sends only the isolated target's 21; its native target also has 21,
with a different subset. Each target therefore has eleven declaration slots
remaining. This is capacity planning, not a present overflow.

Embedding's configurable default catalog limit is 64, not the stdio limit of 32.
The [worker admission code](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/hosts/registered/src/worker/operations.rs)
and [embedding limits](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/crates/leselang-vm/src/embedding.rs)
are separate contracts. A versioned, machine-readable description of profiles,
entry modes, scalar encodings and byte/catalog budgets would reduce adapter
guesswork during upgrades. It should be distinct from `--describe` of the
registered-object host. Suzaku should continue publishing executable per-target
subsets; no unconditional limit increase or broader grant is needed now.

### Clarify the dependency policy for embedding consumers

LeseLang's HIR, syntax and runtime crates pin production `serde` to `=1.0.228`;
Suzaku requires `^1.0.229`. Those declared ranges do not intersect. For examples,
compare [runtime-core's manifest](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/crates/leselang-runtime-core/Cargo.toml)
with [Suzaku's manifest](../../../Cargo.toml). The independent worker keeps each
dependency graph and lockfile separate, so current execution remains usable.
This iteration did not run a new embedded dependency-resolution trial.

Document whether exact production pins are intentional for these unpublished
library crates, and whether compatible ranges can be supported while retaining
reproducible lockfiles. The VM's own Serde dependency is development-only, but
its transitive production pins still matter. Conversely, do not report the
registered host's production `serde_json` pin as a production VM requirement:
the core crates use that dependency only for development.

### Keep observation consistency with the application owner

Suzaku's separate native metadata reads can observe different owner updates.
That is not a VM snapshot defect. Each read validates its current frame; changed
metadata under the same revision retires the binding, but successive reads do
not freeze a multi-call snapshot. See the
[native bridge](../../../src/leselang/native.rs) and the
[candidate metadata record](leselang-candidate-metadata.md).

Before a future native script combines candidate text, type, source and weight,
Suzaku should provide an owner-defined consistent read or revision fence. An
upstream host-integration example could explain this pattern without making the
VM responsible for freezing application state or relaxing grant checks. The
current task-input work remains isolated and adds no native script execution.

## Verification and retained failures

New tests were first exercised against the old behavior. The public API's
admission group passed one and failed one; both new controlled-worker tests
failed because the argument map was still empty. The CLI group passed fourteen
and failed four. Official interoperability retained all 32 old methods passing;
five of six new methods failed, producing 24 failure entries with subtests.
The new negative-input method already passed on rejection. These are not 24
separate test methods, and expected failures are not passing implementation
evidence. Test expectations stayed fixed during implementation.

The first strict Clippy run rejected `repeat(1)` in the new UTF-8 boundary
fixture. Replacing that one-character construction with the identical literal
preserved its exact 4096-byte input and all assertions. The complete CLI group
then passed again (43/43), followed by strict all-target/all-feature Clippy with
`-D warnings` (actual exit 0, 11.62 seconds). No lint suppression or boundary
relaxation was added.

The complete affected-target all-feature run finished independently with actual
exit 0, Rust 1.95.0, locked offline dependencies, at most two build jobs and
serial tests:

| Target | Passed | Failed | Explicitly ignored | Filtered |
| --- | --- | --- | --- | --- |
| Library | 836 | 0 | 2 | 0 |
| Panel | 375 | 0 | 29 | 0 |
| CLI | 43 | 0 | 0 | 0 |
| Controlled worker fixtures | 9 | 0 | 0 | 0 |

These are 1,263 passes and 31 explicit ignores in four selected targets, not a
whole-project regression. The separately built all-feature CLI passed all 38
official-worker methods, including three-language reuse, literal/file input,
4096-byte and 16-KiB exact boundaries, invalid binding, and grant isolation in
direct and cold branches. The evaluator binary SHA256 remained
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.

The GPU-free build independently passed the complete 85-test Lese library group
(700 unrelated library tests filtered), all 43 CLI tests and all nine controlled
worker fixtures. Its freshly built CLI passed all 38 official-worker methods.
Strict GPU-free all-target Clippy with `-D warnings` passed independently in
42.90 seconds. These focused headless groups are not a full headless-library
or whole-project regression.

Documentation, package-documentation and tensor suites passed 52, 21 and 34 tests.
Navigation, source-tree package audit links (300), formatting and the frozen
source digest passed. All 218 old evidence objects and all 80 old maturity
vectors/limits were retained, with the two new development records added rather
than rewritten historical results. Package-documentation checks do not establish
acceptance of a newly built installation package.

The preceding metadata record's 25-case private UI gate is historical evidence,
not a newly executed UI gate for task inputs. This change does not modify the
native bridge, assistant UI or edit transport.

Receipts are under `/tmp/suzaku-lese-inputs.Zlv7ff/` and may disappear. No upstream
issue was filed, no upstream code or dependency pins were changed, and no
personal input service, installed package, account, credential or real model was
used. This work creates no commit, push, release or recurring task.
