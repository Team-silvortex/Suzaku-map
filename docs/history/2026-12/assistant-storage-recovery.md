# Assistant storage initialization recovery

Recorded 2026-12-07 on Suzaku 0.11.0/build 59, based on
`d51ac13d30e2703ac7b969ee7f0946d203f13215`. Earlier uncommitted Lese compatibility,
operation preparation and candidate-availability fixes remain intact. This is
a bounded storage-lifecycle correction, not a release or installation.

## Cause and recovery boundary

The [settings worker](../../../src/bin/panel/assistant_settings.rs) previously
called its store factory once before receiving jobs and permanently cached the
result. If profile resolution failed, repairing the path could not make a later
Load succeed. Even the UI's explicit Reload only returned the original error.

Initialization now belongs to a queued Load. Each Load makes one factory attempt
only while no store has been successfully created. Idle polling does not retry;
Save and Clear neither rerun the factory nor implicitly read a file. They cannot
acquire an observation baseline merely because storage becomes available.

After successful resolution, the same store remains pinned, including after
read/write failures or external conflicts. Its captured path and exact-byte
observation survive; Reload reads that same store rather than locating another
profile. The underlying strict storage format, private atomic writes, locking,
bounded reads and exact-byte Clear rules are unchanged. The factory and file
operations still run on the single-flight storage thread, not the UI/input
thread. No timer, automatic retry, implicit overwrite or new dependency is added.

Existing UI semantics remain: Reload first retires dialogue/proposals and selects
disabled defaults; only a successful Load may restore saved configuration and
consent. Loading does not create a model provider or send a request. Save failure
does not undo an explicitly applied session-only choice or claim durability.

## Negative controls and focused checks

Before the runtime change, the seven-test worker group produced 4 passes and
3 failures, with 430 unrelated tests filtered and actual exit 101 in 7.912
seconds. Recovery and pinning cases failed at the explicit Load; the persistent
failure case observed one factory invocation where a second explicit attempt
was required. Later assertions after those failures are not claimed as executed.

The [private assistant window regression](../../../src/bin/panel/assistant_native_test.rs)
also failed on old code (0 passed, 1 failed, 436 filtered, exit 101 in 3.058
seconds). It creates a test-owned dangling final-component IME symlink in a fresh
QA profile, causing the actual profile resolver to reject the path. After
removing that exact symlink, the same open window/worker still reported
`Assistant settings unavailable; changes are not saved` on explicit Reload.

With the fix, all eight worker tests passed (430 filtered, exit 0 in 8.805
seconds), including five new tests for:

- Initial failure, no implicit Save/Clear recovery, explicit Load and later save/restart.
- One attempt per explicit Load while unavailable, with no idle retries.
- A deliberately blocked resolver staying on the worker and rejecting overlapping jobs.
- A recovered store remaining pinned and rejecting external Save/Clear conflicts.
- Malformed but safely observed bytes retaining exact Clear authority and conflict checks.

The extended private window test passed (1 passed, 437 filtered, exit 0 in
7.067 seconds). Its new case uses production request-owner routing, not a new
rendered-click test. It confirms idle/Save/Clear cannot silently recover, disk
bytes survive, and explicit Reload restores saved recipient/consent without
restarting, constructing a provider, restoring dialogue/proposals or changing
the main draft. A successful explicit Clear returns the fixture to its original
default/no-file state before the existing window/conversation cases run.
Those existing cases retain their assertions and deadlines and use synthetic
loopback HTTP, not an external model service.

## Broader verification

The complete private Linux UI gate (`LIBGL_ALWAYS_SOFTWARE=1 bash
scripts/test-linux-ci.sh ui`) exited 0 in 135.201 seconds: 25 exact panel tests
and the startup-guard CLI test passed. The extended assistant case and the prior
candidate-completion regression are included, not counted again. All existing
per-case deadlines remain. This is isolated Xvfb/D-Bus/XDG testing, not personal
desktop or physical-input acceptance. Mesa's no-DRI3 informational messages did
not prevent presentation assertions; the glyph case reported a Vulkan NVIDIA
adapter, so the environment flag is not a software-rendering guarantee.

The related-target command completed with actual exit 0 in 79.101 seconds:

```sh
cargo test --locked --all-features --lib --bin panel --bin suzaku_tool --test leselang_worker -- --test-threads=1
```

| Selected target | Passed | Failed | Explicit ignores | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Library | 944 | 0 | 2 | 0 |
| Panel | 408 | 0 | 30 | 0 |
| CLI | 53 | 0 | 0 | 0 |
| Controlled worker fixtures | 15 | 0 | 0 | 0 |
| Total | 1420 | 0 | 32 | 0 |

These four targets are not the entire repository suite. The private UI cases
are explicit ignores in the ordinary panel invocation and run separately above;
focused worker and window runs overlap these checks and are not added again.

Strict all-target/all-feature Clippy (`--locked -- -D warnings`) exited 0 in
6.776 seconds. Formatting and whitespace checks passed. CI routing guards passed
23 tests, documentation guards 52, package-documentation guards 21 and tensor
guards 34. Navigation, language references, immutable archive checks and all
300 packaged audit links passed. The tensor keeps its historical maturity scores
and binds source digest
`b5161b3d9ec2aa1c7ccdfb96b9a5c8a1cbddd0fe4e4f229ae0a5921cd1b853cd`.
None of these local results establish remote CI, package installation, real-model
or non-Linux runtime acceptance.

Transient evidence is under `/tmp/suzaku-assistant-storage.RV4SVY/`. All file
mutations are in private fixtures; the real input-method service, personal
configuration and installation are untouched. No commit, push, release or
recurring task is created.
