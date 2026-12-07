# Lese admission and local disk cleanup

Recorded 2026-12-07 on source base
`4d6ea2fa4b793f65e801eadca7b294ea405126b7`. This increment shares Lese operation
admission between the isolated and native hosts and resets accumulated
package-owned debug artifacts. It does not change the operation catalog,
dependencies, version metadata, personal input service or installation.

## Shared admission and separate execution owners

The private [authority module](../../../src/leselang/authority.rs) replaces the
two hosts' duplicate grant validation and admission logic. Capability names come
from the existing registry enum. Operation lookup, target availability, explicit
grant, exact argument fields/types and revision fences retain their original
order. Local and native target-unavailable errors retain their different codes.

The isolated host still owns its engine, revision increment and operation count.
The native bridge still observes every public frame and applies uncertainty and
pending-edit barriers before admission. Invalid replacement grants do not mutate
existing authority; valid changes still revoke pending preparations. Mutation
overflow, edit preparation, cancellation, receipt validation and background I/O
remain with their original owners. The helper has no public API and performs no
I/O, prediction, state mutation or native attachment.

The 28-operation union and 25-operation target subsets are unchanged. Existing
declaration hashes and all existing tests retain their assertions; five new unit
tests cover shared admission, permission rejection, error precedence, canonical
arguments, revision fences and maximum-revision admission. Actual overflow is
still checked by the mutation owner, not by shared admission.

## Explicit local cleanup

Cargo's locked/offline package-scoped preview selected only paths under
`target/debug`, reporting 102,304 files and 33.3 GiB. The real cleanup used:

```sh
cargo +1.95.0 clean --locked --offline -p suzaku-map --profile dev
```

It exited 0 and reported **102,273 files removed, 33.2 GiB**. These are Cargo's
actual deletion counts, not the preview counts. This was an explicitly selected
development-cache reset, not semantic-version inference or the artifact
retention planner's version-aware policy. Removed outputs are rebuildable, not
recoverable from a trash directory. No blanket `target/`, `/tmp`, global-cache,
Git-history or remote-release cleanup was performed.

After rebuilding both feature configurations and finishing the checks below,
the working checkout occupies approximately **4.0 GiB** (`du -sh .`), compared
with approximately 37 GiB before maintenance. The 33.2 GiB deletion figure is
Cargo's gross removal, not a claim that rebuilding consumes no space.

Before cleaning, process inspection confirmed that the everyday input-method
host runs from the user installation, not this build directory. An unrelated
Cargo build belonged to another workspace and was left alone. Four existing
debug programs were retained in `target/retained-dev.2v6ffD`, using same-disk
hard links rather than duplicating their bytes:

| Program | SHA256 |
| --- | --- |
| `panel` | `e15ce74386d8230642133aa4eb935daeda76b3a3bf301af94dabe6404c5d2f92` |
| `linux_ime_host` | `6781581bd315d40e96fea6cd179b773479d08ab4ff68d277a01aa64a13a4247e` |
| `linux_ime_probe` | `7ee93cf7407de54e87f9ab797d078d45e06f7e4786e13a81b231f7597db35350` |
| `suzaku_tool` | `fffdbcf6ae6e818b74346184d8f1cb7ef62113a6df4fd8148539c56d7c72a947` |

Separate streaming content hashes confirmed that `target/release` (2,515 files),
`target/release-history-backup.Yno5Yr` (62 files), and those four retained
programs remained byte-identical. Source, lexicons, packs, third-party caches,
release backups and old failure logs were not cleanup targets.

The first post-clean protection check failed because the temporary runner's
receipt filename collided with the audit data filename. The original before
data remained in its output log. Correcting that temporary reader/output name
and comparing against the original log passed independently; the cleanup was
not repeated and no protection hash or expected value was changed.

Three tracked Python 3.14 `.pyc` files were also removed from
`scripts/__pycache__`; their previous bytes remain in Git history. Ignore rules
now cover `__pycache__/` and `*.py[cod]`. The test guide retains `python3 -B` and
the existing manual, preview-first cleanup policy. No automated pruning or
recurring task was introduced.

## Verification

The complete affected-target all-feature run exited 0 in 100.414 seconds using
Rust 1.95.0, locked offline dependencies, at most two build jobs and serial tests:

| Target | Passed | Failed | Explicitly ignored | Filtered |
| --- | --- | --- | --- | --- |
| Library | 856 | 0 | 2 | 0 |
| Panel | 375 | 0 | 29 | 0 |
| CLI | 43 | 0 | 0 | 0 |
| Controlled worker fixtures | 9 | 0 | 0 | 0 |

These 1,283 passes and 31 existing explicit ignores cover four selected targets,
not the whole project. The five new admission tests are included once in the
library count. Existing local/native, revision-fenced, pending/revocation and
declaration-prefix fixtures remain unchanged. The existing local artifact tool
also passed all 17 synthetic tests; that test run does not perform real cleanup.

Strict all-target/all-feature Clippy with warnings denied exited 0 in 44.276
seconds. The separately built all-feature CLI passed all 44 official-worker
methods against the pinned source-built evaluator at LeseLang commit
`1122a926b1aa80973dc526dc17180d39ff1fa577`; its binary SHA256 remained
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.

The GPU-free Lese library selection passed 105 tests, with 700 unrelated library
tests filtered. The complete GPU-free CLI and controlled-worker targets passed
43 and nine tests, respectively, with zero filtered. Strict GPU-free all-target
Clippy exited 0 in 31.097 seconds; its freshly built CLI also passed all 44
official-worker methods. These are focused headless checks, not a full
headless-library regression. Finally the four desktop programs were rebuilt
with all features; they were not installed or launched.

Documentation, package-documentation and tensor suites passed 52, 21 and 34
tests. Navigation, 300 source-tree package audit links, formatting and diff
whitespace checks passed. All 221 preceding evidence objects and all 80 maturity
vectors/limits remain unchanged. The new private module and its tests are
included in the source digest
`7fec85f1e050d86fb658992c3907da2309dcfe5d2ccde0ea81b1d214523d2f1e`.
The English guides explain current ownership and maintenance; this dated record
keeps measured results separate from earlier UI/native/release acceptance.

Receipts are under `/tmp/suzaku-architecture-disk.HIVymB/` and may disappear.
Earlier development, UI, native-IBus and release evidence remains unchanged.
This source refactor does not establish new graphical, physical-keyboard,
real-model, platform-login or installation-package acceptance. It creates no
commit, push, release, installation change or service restart.
