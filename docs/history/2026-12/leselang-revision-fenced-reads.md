# LeseLang revision-fenced candidate reads

Recorded 2026-12-03 on Suzaku 0.10.8/build58, base
`6877427c7fe3a9d2da3b95fb874817efddba0fe7`, with the preceding uncommitted
candidate-metadata and named-task-input work retained. This increment addresses
the application-owned observation consistency discussed in the
[consumer feedback](leselang-consumer-feedback.md). It adds no language runtime
or worker protocol extension.

## Added contract and compatibility

Both isolated and native owners expose four appended operations:

| Operation | Result | Authority |
| --- | --- | --- |
| `suzaku.candidates.list_at(revision)` | `string_list` | `suzaku.read` |
| `suzaku.candidates.kind_at(index, revision)` | `string` | `suzaku.read` |
| `suzaku.candidates.source_at(index, revision)` | `string` | `suzaku.read` |
| `suzaku.candidates.weight_at(index, revision)` | `integer` | `suzaku.read` |

The shared registry now contains 28 operations. Each target publishes its own
25-operation subset, below the pinned worker's limit of 32. All of each target's
previous twenty-one declarations retain their names, parameters, results,
capabilities and order. Frozen SHA256 values of their canonical JSON arrays are:

| Target | Previous twenty-one declarations |
| --- | --- |
| Isolated | `25318b0b35b8b7b875854178322d8a90555023b9b67b8782707a474f69c9541a` |
| Native | `af6db182cdcebba7038a21494bba194c44d648ce59b65f9ee7f936b840a66dd9` |

The earlier eighteen-declaration hash tests remain unchanged. Worker declarations
still contain exactly four protocol fields. Discovery's separate `coverage`
description adds `requires_revision`, derived from the typed revision parameter,
instead of equating revision checks with mutation. It adds no worker field,
grant, native attachment or implicit permission.

After exact argument/type and canonical integer checks, each new read rejects a
past or future revision with `stale_revision` before looking up its index. A
successful read returns the same value as the original unfenced read, without
selecting, editing, predicting, advancing the revision or sending native edit
IPC. An empty pool returns `[]` for `list_at`; indexed metadata rejects an
unavailable index. All four reads work at `u64::MAX`; writes there still fail
with `revision_exhausted`.

## Owner boundaries and remaining scope

This is a revision fence, not a frozen or atomic multi-call snapshot and not
historical-version retrieval. Native owners must continue supplying authoritative
frame updates. Focus/privacy/host/context changes, pending or uncertain edits,
revision regression and same-revision candidate-content/metadata changes retain
their existing rejection behavior. Cursor geometry is independent of the text
revision. An owner combining reads must discard its aggregate on any rejection,
resolve the binding explicitly and choose whether to start a new observation.
There is no automatic retry or resend.

The [new example](../../../examples/leselang/candidate-observation.lese) runs in
the isolated CLI with a nonempty pool. It reads one revision, a fenced list and
the first candidate's three fenced metadata fields: five successful operations,
no edit and no revision advance. It returns only the list; the unused metadata
reads still execute. Its SHA256 is
`90e54588dad3a46fbc7ca0465942205560be0f6622039efc2eaa0cb53547dc2e`.

Existing unfenced operations and assistant commands remain unchanged. The
assistant already binds each single-operation grant to its displayed target
revision; no duplicate `_at` commands are added. If future assistant commands
construct these new IDs, their argument builder must use `requires_revision`
rather than `mutates`. Native language enumeration/switching, settings, packs,
translation, cloud account control, model planning, native CLI scripts and
automatic commits are not added. The [English guide](../../development/leselang-integration.md#revision-fenced-candidate-reads)
owns current usage instructions.

## Tests before and after implementation

Tests were added before implementation. The focused Rust `fenced` selection
exited 101: 16 selected, three passed, thirteen failed, 837 unrelated tests
filtered. The preserved twenty-one-declaration hashes already passed. Failures
were missing declarations, fields or handlers, not a compilation failure.
The official-worker suite exited 1: all 38 preceding methods passed; all six new
methods failed, with 23 failure entries across their subtests. These are not 23
separate methods. Expectations were retained through implementation, apart from
updating discovery and total-suite counts for the appended operations.

The six new methods' aggregate source SHA256, located through the AST, stayed
`6d1c4be33a00c721ddb311c6630d726f8984abcad9ec57fec58359a2540a1962`.
They cover English, Chinese and Japanese value equivalence and unchanged state,
the checked-in example, stale reads after edits, fresh reads, empty pools,
index/type errors, and ungranted operations in direct and cold branches.
Noncanonical wire integers and maximum-revision fixtures require direct Rust
tests; the official compiler emits canonical integers, and bounded scripts do
not advance to the maximum revision.

The complete affected-target all-feature run finished with actual exit 0 in
99.916 seconds, Rust 1.95.0, locked offline dependencies, at most two build jobs
and serial tests:

| Target | Passed | Failed | Explicitly ignored | Filtered |
| --- | --- | --- | --- | --- |
| Library | 851 | 0 | 2 | 0 |
| Panel | 375 | 0 | 29 | 0 |
| CLI | 43 | 0 | 0 | 0 |
| Controlled worker fixtures | 9 | 0 | 0 | 0 |

That is 1,278 passes and 31 existing explicit ignores across four selected
targets, not a whole-project regression. Native bridge/session tests use
in-memory frames, simulated receipts and private synthetic sockets; new reads
also verify no socket connection is opened. No personal input method is used.

A separately built all-feature CLI passed all 44 methods against the source-built
official evaluator at commit `1122a926b1aa80973dc526dc17180d39ff1fa577`.
Its binary SHA256 remained
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.
Strict all-target/all-feature Clippy with `-D warnings` finished with actual
exit 0 in 42.966 seconds.

The GPU-free Lese library group independently passed 100 tests, with 700
unrelated library tests filtered; the full CLI and controlled-worker targets
passed 43 and nine tests respectively, with zero filtered. These are focused
headless checks, not a full headless-library regression. The separately built
GPU-free CLI passed all 44 official-worker methods. Strict GPU-free all-target
Clippy with `-D warnings` finished with actual exit 0 in 36.797 seconds.

Documentation, package-documentation and tensor suites passed 52, 21 and 34
tests. Navigation/link checks, 300 source-tree package audit links, formatting,
diff whitespace checks and the frozen source digest passed. The tensor's
source SHA256 is
`2fe39c7947bacf6244eb71c67942eb2cf2ff8c4042d268e8f1577d7db74f0483`.
All 220 preexisting evidence objects, including the 218 from HEAD, and all 80
maturity vectors and limits remain unchanged; one new development evidence
record is appended. Package-documentation checks are not installation-package
acceptance. Current usage stays in the English guide, with this dated record
kept as separate development evidence; no earlier release or feedback record
was rewritten.

Receipts are under `/tmp/suzaku-lese-fenced.QUFVHh/` and may disappear. Earlier
records and their scopes remain intact; their UI and real-IBus checks are not
relabelled as newly executed checks for this change. No new GUI, physical
keyboard, real model, platform login, installation-package or release acceptance
is established. No upstream issue or upstream runtime change is made, and no
dependency, credential, personal service/configuration, commit, push, release or
recurring task is changed.
