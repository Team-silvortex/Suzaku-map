# LeseLang application operations

English source · [简体中文参考](../zh-CN/development/leselang-integration.md)

`suzaku_tool leselang` runs bounded scripts through LeseLang's official `lese.operations` protocol. Each CLI run creates an isolated in-memory draft and reuses Suzaku's English, Chinese, and Japanese candidates and language selection. It does not connect to the everyday IBus session, panel, model services, cloud accounts, or personal configuration. The execution transport currently supports Linux.

One typed catalog defines 28 operations. Isolated drafts can execute 25; the native bridge supports a different subset of 25. Linux also provides an explicit native session queue and same-connection IBus edit receipts, used by the panel's local operation assistant. CLI scripts remain isolated. `describe --target native` only lists bridge declarations; it does not attach to a running input method.

`coverage` reports compiled capabilities separately: `assistant_ui` requires the GPU
feature, and `native_assistant_attachment` requires Linux and GPU. Neither grants
authority or attaches a target. `assistant_model=true` describes the compiled
HTTP adapter, not a configured/enabled model or real-service acceptance;
`native_cli_scripts` remains false.

LeseLang owns compilation, type checking, Fuel, and Effect scheduling. Suzaku owns the catalog, explicit grants, draft revisions, native operations, and observed results. Scripts cannot grant themselves capabilities. The catalog exposes no system commits, keys, shell, file I/O, or network operations.

## Build and run

The offline tool needs no `gpu` feature, windows, GPU initialization, or additional Cargo dependencies:

```sh
cargo build --locked --no-default-features --bin suzaku_tool
target/debug/suzaku_tool leselang describe
target/debug/suzaku_tool leselang coverage
target/debug/suzaku_tool leselang describe --target native
```

The current tested source is upstream commit [`a7be15b66108fbfe9a6a914cec03f6fb213ae173`](https://github.com/Team-silvortex/leselang/tree/a7be15b66108fbfe9a6a914cec03f6fb213ae173). Its commit title is `0.3.1`, but the registered project baseline and worker package still identify themselves as **0.3.0**. The full source SHA, not that title or `--version` alone, identifies this integration trial. Suzaku does not bundle or automatically download the worker. Verify that exact clean commit in a separate LeseLang checkout, then follow its toolchain instructions to build it:

```sh
git rev-parse HEAD
cargo build --locked --manifest-path hosts/registered/Cargo.toml --profile lean --bin leselang-agent-worker
```

The upstream workspace pins Rust 1.98.0 and declares no MSRV at this commit. A local check also built this standalone worker with 1.95.0; that result does not change upstream toolchain policy. Replace the example worker path with the absolute path of your build:

```sh
target/debug/suzaku_tool leselang run examples/leselang/preview.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --language zh-Hans --text nihao --allow suzaku.read

target/debug/suzaku_tool leselang run examples/leselang/compose.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --allow suzaku.read --allow suzaku.edit --allow suzaku.language

target/debug/suzaku_tool leselang run examples/leselang/controls.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --allow suzaku.read --allow suzaku.edit
```

The first example returns local candidates. The second switches to Simplified Chinese, enters `nihao`, selects index 0, and reads the draft. A successful report includes the evaluator's return value and Suzaku's observed `seed`, `draft`, `language`, `revision`, candidate text, and operation count. Selection changes only this run's draft. The third example demonstrates replacement, append, Unicode scalar deletion, and candidate navigation, ending with the raw seed `hell`.

No capabilities are granted by default; repeat `--allow` for each grant. `--text-file FILE` supplies input instead of `--text`. Attach literal text that starts with `--`, as in `--text=--help`; use `--text=` for an empty draft. These values are host data, never options, grants, or source code interpolation. Keep private text out of command-line arguments that may be logged. Source and text files must be bounded UTF-8 regular files; final-path symlinks are rejected.

### Check an explicitly selected worker

Before adopting a new executable, query its scalar contract without submitting
a program or opening an application session:

```sh
target/debug/suzaku_tool leselang worker-check \
  --worker /absolute/path/to/leselang-agent-worker --timeout-ms 5000
```

This Linux command uses the upstream `--describe-operations` mode, not the
registered-object catalog returned by `--describe`. It validates discovery
schema 1, worker v4, the `lese.operations` profile, `main` with named string
inputs, scalar encodings, execution defaults, and sufficient limits for both
target catalogs. Current output reports 25 operations per target, a worker
capacity of 32 and seven remaining slots. Larger advertised capacities do not
increase Suzaku's own budgets. The result contains only the host's compatibility
summary, not arbitrary worker fields or diagnostics.

No source, draft, task arguments, grants, personal environment or model settings
are sent. `--text`, `--arg` and `--allow` are invalid for this command. The same
100–10000 ms timeout range applies; a complete response must be followed by EOF
and successful process exit. Malformed, duplicated, oversized or extra output,
incompatible capabilities and unsupported discovery fail explicitly, with no
automatic retry or execution fallback.

A successful check is **not** executable provenance, a grant, native attachment,
or proof that every workflow works. Obtain the worker from a trusted source and
verify its source/build identity separately. This opt-in check is not injected
into `run`: an older explicitly selected worker with a previously verified v4
contract remains usable even if it does not support capability discovery.

## Reusable task inputs

One `.lese` program can receive different caller-supplied strings without editing
its source. The [task-input example](../../examples/leselang/task-inputs.lese)
reads the current revision, appends a named `fragment`, and reads the resulting
raw seed. With an initial seed of `hel` and fragment `lo`, it returns `hello`:

```sh
target/debug/suzaku_tool leselang run examples/leselang/task-inputs.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --text hel --arg fragment=lo --allow suzaku.read --allow suzaku.edit
```

`--text` initializes this run's draft; `--arg` supplies data to `main`. Arguments
do not initialize or edit the draft by themselves. A program that simply returns
`input`, as in `fn main(input: string) = input`, needs no application grant.
Calling an editing operation still requires its normal capability and revision,
including when the call appears in a branch that will not execute.

Repeat `--arg NAME=VALUE` or `--arg-file NAME=FILE` for distinct names; both forms
can be mixed. The first `=` separates the name from its value or path. Empty
literal values and further `=` characters are preserved, not trimmed. File
inputs use the same bounded regular-file, UTF-8 and final-symlink checks as source
files; FIFOs are rejected without waiting. For text that should not appear in
process arguments, prefer an explicitly selected file, for example
`--arg-file fragment=/absolute/path/to/fragment.txt`.

The worker-v4 task contract allows zero to eight named **strings**. Names are
1–64 ASCII bytes, starting with a letter or `_` and continuing with letters,
digits or `_`. `fn`, `true`, `false`, `none`, `body` and names starting with
`_lese_` are reserved. Each value is at most 4096 UTF-8 bytes, all values total at
most 16 KiB, and NUL is forbidden. Multiline text is data, not source. Duplicate
names across either input form fail rather than using a last-write rule.
The existing start-frame byte budget still applies after JSON escaping.

Rust callers can use `run_with_arguments(worker, source, options, pairs)`, where
`pairs` is `Vec<(String, String)>`. It validates names, duplicates and value
budgets before looking up or starting the worker. The original `run` signature
and `RunOptions` are unchanged; `run` supplies an empty argument map. Missing,
extra or wrongly typed entry bindings fail in the official evaluator before any
operation executes. Errors do not echo input text or filenames. Arguments are
not added as a separate report field, but explicitly returning or adopting their
text can include it in the normal successful result.

This uses the existing v4 `arguments` field: no protocol extension, extra grant,
new operation, native attachment or source rewriting is involved. The worker
entry remains `main`; its string task inputs are distinct from the richer scalar
inputs and selectable entries available through LeseLang's embedding API.

## Operation catalog and targets

The [shared registry](../../src/leselang/registry.rs) defines parameters, results, capabilities, mutation status, and target availability for both discovery and dispatch. Declarations sent to the official worker contain exactly the protocol's four allowed fields. `coverage` reports target support, `mutates` and `requires_revision` separately; these are not additional worker declaration fields. Candidate metadata appended three declarations after each target's original eighteen. Four revision-fenced reads now append after those twenty-one; all earlier names, signatures and order remain unchanged, including the original seven. Each target fits the pinned worker's 32-declaration limit, with seven slots remaining.

The private [authority module](../../src/leselang/authority.rs) applies the same
grant, target, argument and revision admission rules to both hosts. It does not
execute operations. Native frame/pending checks, mutations and authoritative
receipts remain with their existing owners; see the
[architecture boundary](architecture.md#lese-operation-admission-and-execution).

These 22 operations work with both isolated drafts and the native bridge:

| Operation | Result | Required capability |
| --- | --- | --- |
| `suzaku.revision()` | Current draft revision, integer | `suzaku.read` |
| `suzaku.draft.read()` | Draft rendered by the selected candidate, string | `suzaku.read` |
| `suzaku.seed.read()` | Raw input seed, string | `suzaku.read` |
| `suzaku.candidates.list()` | Current candidate text, string_list | `suzaku.read` |
| `suzaku.candidates.count()` | Candidate count, integer | `suzaku.read` |
| `suzaku.candidates.selected()` | Selected zero-based index, integer | `suzaku.read` |
| `suzaku.candidates.kind(index)` | `unknown`, `literal`, `word`, or `sentence`, string | `suzaku.read` |
| `suzaku.candidates.source(index)` | `local` or `model`, string | `suzaku.read` |
| `suzaku.candidates.weight(index)` | Bounded ranking weight, integer from 0 to 100 | `suzaku.read` |
| `suzaku.candidates.list_at(revision)` | Candidate text at the supplied current revision, string_list | `suzaku.read` |
| `suzaku.candidates.kind_at(index, revision)` | Candidate kind at that revision, string | `suzaku.read` |
| `suzaku.candidates.source_at(index, revision)` | Candidate source at that revision, string | `suzaku.read` |
| `suzaku.candidates.weight_at(index, revision)` | Candidate ranking weight at that revision, integer from 0 to 100 | `suzaku.read` |
| `suzaku.language.read()` | Current language ID, string | `suzaku.read` |
| `suzaku.composition.mode()` | `idle` or `composing`, string | `suzaku.read` |
| `suzaku.draft.replace(text, revision)` | Revision after replacement, integer | `suzaku.edit` |
| `suzaku.draft.append(text, revision)` | Revision after append, integer | `suzaku.edit` |
| `suzaku.draft.clear(revision)` | Revision after clearing the draft, integer | `suzaku.edit` |
| `suzaku.draft.delete_last(revision)` | Revision after deleting one final Unicode scalar, integer | `suzaku.edit` |
| `suzaku.candidates.select(index, revision)` | Revision after selection, integer | `suzaku.edit` |
| `suzaku.candidates.next(revision)` | Revision after selecting the next candidate, integer | `suzaku.edit` |
| `suzaku.candidates.previous(revision)` | Revision after selecting the previous candidate, integer | `suzaku.edit` |

These three operations are available only for isolated drafts:

| Operation | Result | Required capability |
| --- | --- | --- |
| `suzaku.language.set(language, revision)` | Revision after switching language, integer | `suzaku.language` |
| `suzaku.languages.list()` | Available language IDs, string_list | `suzaku.read` |
| `suzaku.prediction.status()` | Prediction status, string | `suzaku.read` |

The native bridge adds three operations with host semantics. Each requires `suzaku.edit` and returns the confirmed revision:

| Operation | Host behavior |
| --- | --- |
| `suzaku.candidates.adopt(index, revision)` | Adopt a candidate as an editable draft without committing to the application |
| `suzaku.draft.backspace(revision)` | Let the host cancel Compose, undo adoption, or backspace |
| `suzaku.composition.continue(revision)` | Continue input using the host's explicit-selection and space semantics |

Named parameters `text` and `language` are strings; `index` and `revision` are integers. Source programs use named arguments and integer expressions. Wire integers are canonical decimal strings, avoiding precision loss from JSON floating-point numbers.

The original, unfenced indexed metadata reads take only a zero-based `index`, not `revision`. They do not select, reorder, predict, edit, or advance the revision; an empty list or out-of-range index returns `invalid_candidate_index`. Each native read uses the current validated public frame. Separate calls are not an atomic snapshot across intervening owner updates. The isolated tool has no concurrent owner and records each successful read in its existing operation count.

Types and sources are authoritative metadata, not guesses from labels. Some local English and Japanese providers still report `unknown`; the bridge preserves that value. Isolated weights use the existing host conversion, `score.clamp(0.0, 100.0).round() as u8`; native weights come directly from the frame. These are ranking weights, not probabilities, and are not necessarily comparable between targets. A `model` source says where an existing candidate came from; reading it neither enables nor calls a model.

Isolated writes require the current revision. Every successful write advances it, even when writing the same value. Invalid languages, out-of-range indices, stale revisions, and extra arguments fail explicitly instead of inheriting silent engine no-ops. Replacement uses the language engine's seed normalization, so this is not a general text editor that preserves all whitespace. Candidate results use `Candidate.text`, not decorated display labels.

`seed.read` and `draft.read` are deliberately different. After entering `hel` and previewing `hello`, append still starts from `hel`, joining the literal fragment without inserting spaces. `delete_last` removes one Unicode scalar, not a grapheme cluster or native backspace action. Deleting an empty seed returns `empty_draft`; selection reads and navigation without candidates return `no_candidates`; invalid indices return `invalid_candidate_index`; navigation past either end returns `selection_boundary`. Failure preserves the revision. Clearing affects the current draft, not session history. Isolated prediction status is `disabled` because it connects to no model.

### Revision-fenced candidate reads

Capture `suzaku.revision()` and pass that value to `list_at`, `kind_at`,
`source_at` and `weight_at` when combining candidate text and metadata.
The [observation example](../../examples/leselang/candidate-observation.lese)
reads the revision, text list and first candidate's three metadata fields:

```sh
target/debug/suzaku_tool leselang run examples/leselang/candidate-observation.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --text hel --allow suzaku.read
```

The example needs a nonempty candidate pool and currently runs only in the
isolated CLI. It returns the text list after five successful operations, without editing or
advancing the draft revision. The metadata reads still execute even though the
example returns only the list. Each call needs `suzaku.read`, not `suzaku.edit`.
Reads neither start a prediction nor send native edit IPC.

`requires_revision` is independent of `mutates`: these four reads check the
supplied revision but never increment it. Wire revisions must be canonical
unsigned decimal strings, like other revision parameters. A past or future
revision returns `stale_revision` before index lookup. A current-revision
`list_at` returns `[]` for an empty pool; indexed reads reject an empty pool or
out-of-range index. Reads remain valid at the maximum revision `u64::MAX`,
where a write would fail with `revision_exhausted`.

This is a fence, not an atomic or frozen multi-call snapshot. The native owner
must still observe frame updates: same-revision changes to candidate contents or
metadata make the binding uncertain, and focus, privacy, host, context and
pending-edit checks still apply. Cursor geometry is not covered by the text
revision. Combine only successful reads tied to the same revision; if any read
fails, discard that aggregate and let the owner explicitly resolve the binding
before starting a new observation. There is no automatic retry or resend.

The existing unfenced operations and panel commands remain available unchanged.
Panel commands already bind their one-operation grant to the displayed target
revision; these low-level additions do not add duplicate assistant commands,
multi-operation UI scripts or CLI native attachment.

## Native bridge and host ownership

The [native bridge](../../src/leselang/native.rs) binds to a public, focused `NativeComposition`. Every operation rechecks its explicit grant, host, context, and host revision. Edits map to existing `NativeOperation` variants. Native backspace and continuation retain host semantics rather than becoming guessed text replacements. The bridge allows one unconfirmed edit and sends no IPC itself.

A trusted owner follows `dispatch → queue and execute once → accept`. `dispatch` returns a read scalar or a non-cloneable `PreparedNativeEdit`. Preparation is not execution success. The owner must associate that object with the authoritative receipt for that same operation; an asynchronous subscription snapshot is not a receipt. `accept` validates the target, advanced revision, and determinable edit result, returning the actual host revision rather than assuming an increment of one.

Loss of focus, privacy or context changes, revocation, timeout, cancellation, or missing trusted receipts make the binding `uncertain`. The owner must resolve the in-flight effect and explicitly `rebind`. There is no automatic resend or rollback. New grants and bindings cannot revive old preparation objects, and a late receipt cannot move an observed revision backwards. Explicit native writes retain draft budgets. Because public frames do not include the explicit-selection lock, continuation conservatively checks every possible adopted text plus a space against the budget.

### Linux native session queue

The application owner creates [`NativeSession`](../../src/leselang/native_session.rs) with an explicit absolute socket path, current public frame, and grants. It does not discover or attach to the everyday input method automatically. `dispatch` immediately returns a read scalar or `Queued`; nonblocking `poll` returns a validated `NativeEditReceipt` containing the result and authoritative frame. Each session has one worker thread, one queue slot, and one unconfirmed operation. UI and IBus call threads do not wait for socket I/O.

A fixed 350 ms absolute deadline covers preparation, queueing, connection, writing, reading, and owner acceptance. Dequeueing cannot restart it. This queue is separate from CLI worker request budgets; `leselang run` still executes isolated drafts only.

The owner must call `observe_frame` for every subscription, focus, privacy, and context update, and `cancel` on disconnect. Preparation and background execution share a revocable lease. Revocation, cancellation, rebinding, and destruction invalidate old jobs. A session cannot rebind while a task remains in flight: even after cancellation, drain its completion, resolve possible effects, and recover explicitly. Dropping the session cancels work, closes the queue, and joins its sole thread.

The [`J` edit transport](../../src/platform/linux_ime_sync/owned_edit.rs) accepts typed non-Commit operations bound to host, context, and revision. The C host rechecks them in the IBus main context, applies existing semantics, and immediately freezes `1 + one JSON frame + newline` for the existing nonblocking IPC writer. The client requires EOF on the same connection, an advanced revision, the same public context, and no duplicate JSON fields. Subscription frames cannot fill in missing success bytes. An older host that does not recognize `J` fails; there is no fallback to `A`, `E`, or system text commits. Existing panel `A`/`E` behavior is unchanged.

`J` rejects continuation during an unfinished Compose sequence without cancelling Compose. This prevents hidden state from producing multiple scalars and bypassing the budget. The bridge also rejects over-budget Continue receipts. Cancellation, timeout, and lost receipts mean execution was unconfirmed, not that no edit happened. Late success is not adopted automatically; there is no retry or rollback.

Native language switching, prediction status, pagination geometry, settings, packs, translation, and cloud login are not wired into this catalog. Future operations should be added by their module owners as executable typed operations with bounded catalogs per target. System commits, shell, file access, and computer control remain outside the current catalog.

## Panel local operation assistant

Open the separate Assistant window from the tray. Its slash commands work locally;
ordinary messages use an independently configured model only after enablement
and, for cloud connections, separate consent. The default has no model connection.
See [assistant configuration and conversation](../assistant.md). Window history
and model conversation are RAM-only and discarded on close; neither is copied
into the main draft, settings search or persisted preferences.

The assistant window prepares one proposal and cannot grant execution authority. Its input field takes focus away from the original application. Prepare a proposal, return to a public field in the target application, then click the one-time grant in the native candidate panel without taking focus. Each grant provides only the required `suzaku.read` or `suzaku.edit`, bound to the displayed host, context, revision, and proposal generation. Press and release must use the same pointer and the same successfully rendered button. A proposal is consumed once, including on failure, with no automatic retry.

| Command | Prepared operation |
| --- | --- |
| `/draft`, `/seed`, `/candidates`, `/language` | Read the rendered draft, raw seed, candidates, or language |
| `/revision`, `/count`, `/selected`, `/mode` | Read the revision, candidate count, selected zero-based index, or composition mode |
| `/kind N`, `/source N`, `/weight N` | Read one candidate's metadata; the canonical one-based UI index `N` (1–32) is translated to wire index `N - 1` |
| `/next`, `/previous`, `/select N` | Navigate or select candidates; `N` is a canonical decimal UI index from 1 to 32 and must identify an available candidate |
| `/adopt N` | Adopt a candidate as an editable draft without committing to the application |
| `/append TEXT`, `/replace TEXT` | Append or replace with literal text |
| `/clear`, `/backspace`, `/continue` | Clear, invoke host backspace, or continue input |

Commands do not trim text implicitly, chain execution, or parse shell, JSON, or Lese. `TEXT` preserves all whitespace after the first separating space and is limited to 1024 UTF-8 bytes and 256 Unicode scalars, with no control characters. The input field currently supports typing and backspace at the end. IME preedit is a preview; Enter that confirms preedit does not prepare an operation.

All reads still require a presented one-time `suzaku.read` grant. `/selected` reports a zero-based index: a result of `0` is the candidate addressed by `/kind 1` or `/select 1`. Metadata proposals carry no revision argument; the grant remains bound to the observed revision like other reads. The six quick-action buttons are unchanged; the extra commands are typed into the assistant.

Entering any application editing window, privacy changes, focus loss, disconnects, draft updates, scaling, or closing the window invalidates old targets or gestures. Disconnect boundaries survive mailbox coalescing. The assistant's known input contexts cannot become native targets. Native session sends and the old panel `A`/`E` path are mutually exclusive; assistant actions do not clear existing typing queues. The 350 ms confirmation deadline continues while the main panel is hidden. Cancellation and timeout establish only missing confirmation.

Candidate availability is a projection of all local native queues, independent of
the host's text revision. Dispatch disables candidate and paging actions;
draining a receipt, rejection, cancellation or timeout reconciles that projection
even when no newer frame is admitted. Other pending input keeps it busy. A
busy-only change retires old candidate/page presses and assistant-strip grants,
but does not rebuild the draft, move the page or finish an active handwriting
stroke. Unchanged idle polls do not invalidate the presented scene. See the
[completion-state regression record](../history/2026-12/assistant-candidate-busy.md).

The assistant uses the current theme, font, and UI language. Bottom layout reserves space for the grant strip and hides it on short screens rather than covering the keyboard. Native grants are available only through the Linux path that supports a main panel without taking focus. Model replies may propose one registered native Read/Edit operation, previewed with literal arguments and subject to the same one-time grant. Multistep Lese scripts, cloud account control and automatic commits remain outside this interface.

## Execution and failure boundaries

```text
Source and caller grants → Evaluator compilation and type checking
                                      ↓ request
Suzaku checks version, scope, sequence, challenge, capability, and revision
                                      ↓ reply
Evaluator continues → Final report → EOF and actual exit 0 → Publish this run's result
```

The transport uses worker v4, the `lese.operations` profile, and transport v1. Each run receives a fresh random scope. Repeated challenges, stale or cross-scope requests, nonconsecutive IDs, duplicate JSON fields, extra fields, and wrong types are rejected. The report must match the actual successful operation count, profile, scalar limits, and Fuel range. Extra output after it or a nonzero exit fails the run.

| Budget | Current limit |
| --- | --- |
| Source | 16 KiB, no NUL |
| Input draft | 1024 UTF-8 bytes and 256 Unicode scalars, no control characters |
| Named task inputs | At most 8 distinct names, 4096 UTF-8 bytes per string, 16 KiB total value bytes, no NUL |
| Local candidate list | No truncation; at most 64 entries and 4096 UTF-8 bytes in total; excess fails |
| Whole run | Default 5 seconds; allowed 100–10000 ms; receiving a frame does not restart it |
| Host operations | At most 64; each request has a 1–5000 ms budget within the whole-run deadline |
| Fuel | Official worker starts at 10000; evaluator meters it |
| Wire | Start 128 KiB; request 64 KiB; canonical inner request serialization 32 KiB; report text 128 KiB; outer receive 512 KiB |
| stderr | Drained separately, 64 KiB total; no text echo; excess fails |

Wire-frame limits include the terminating LF; the inner request and report-text limits do not count an outer frame. Suzaku keeps its own 64-operation budget even though the current worker advertises 256 requests. Upstream capacity is not permission to perform more application operations.

Script execution uses only the caller's explicit absolute worker path with `--serve`; the separate compatibility check uses only `--describe-operations`. Both clear the inherited environment and use no shell, PATH search, automatic download, or retry. Linux pipes are nonblocking. The total deadline includes sending, receiving, and actual process exit. Failure closes pipes, terminates this isolated process group, and reaps the child. Status errors use redacted codes rather than echoing evaluator source diagnostics.

The worker is a trusted executable chosen by the user. `env_clear`, Fuel, and the capability catalog do not form an operating-system sandbox. Native candidate calculation has input and output budgets, but Fuel cannot preempt arbitrary Rust callbacks. A later script failure does not roll back in-process edits; failed runs publish no successful result, and their temporary drafts are discarded.

## Verification entry points

Routine checks use in-memory operation tests and controlled local worker fixtures without downloading LeseLang:

```sh
cargo test --locked --all-features --lib leselang:: -- --test-threads=1
cargo test --locked --all-features --bin suzaku_tool leselang:: -- --test-threads=1
cargo test --locked --all-features --test leselang_worker -- --test-threads=1
cargo test --locked --all-features --lib platform::linux_ime_sync:: -- --test-threads=1
cargo test --locked --all-features --bin panel assistant -- --test-threads=1
```

CI also runs strict Clippy, library and tool regressions, and the tool build with `--no-default-features`, retaining the existing full-feature gates. Shared theme, font, and speech state need no GPU; existing GPU type paths remain compatible.

Real evaluator interoperability requires two explicitly supplied built programs. Missing dependencies cause failure rather than a skip or download:

```sh
python3 -B scripts/test-leselang-integration.py \
  --tool /absolute/path/to/suzaku_tool \
  --worker /absolute/path/to/leselang-agent-worker
```

The 2026-12-02 input-operation checks recorded library tests 62/62 and CLI tests 13/13 in both default and GPU-free builds, controlled worker fixtures 7/7, and pinned official-worker interoperability 26/26. Strict all-target/all-feature and GPU-free Clippy, formatting, functional tensor, and documentation checks passed. Native bridge tests used in-memory frames and simulated receipts; they did not establish personal IBus, assistant UI, or real-model acceptance.

The native protocol also has a [private IBus test](../../scripts/test-leselang-native.py). Build a new host before running it:

```sh
cargo build --locked --features linux-ibus --bin linux_ime_host
/usr/bin/python3 -B -u scripts/test-leselang-native.py \
  --host /absolute/path/to/new/linux_ime_host
```

It creates isolated HOME/XDG, D-Bus, IBus, and synthetic Factory engine instances. It connects to no desktop input context, sends no keys, and reads no personal Compose or configuration. It tests the real C host protocol and engine, not assistant UI, physical keyboards, desktop focus, or a complete Lese-worker-to-application workflow.

The 2026-12-03 native-queue checks recorded full-feature Lese library 72/72, native synchronization 17/17, CLI 13/13, controlled worker fixtures 7/7, official-worker offline interoperability 26/26, and private real-IBus protocol 7/7 groups. Strict all-target/all-feature and GPU-free Clippy passed. Regressions cover single-flight execution, revocation, disconnect, cancellation, Drop cleanup, absolute deadlines, and older hosts returning only ACK. Duplicate fields and over-budget Compose receipts have frozen vectors. These were complete runs of each focused group, not full-project regression or release acceptance.

Panel integration checks on the same day recorded 367 ordinary panel tests passed and 29 environment-specific tests explicitly ignored. A separate complete UI gate passed 24 private Xvfb panel tests and one startup/single-instance test. Lese library 72/72 and strict all-target/all-feature and GPU-free Clippy passed independently. Assistant cases used real GPU windows and production event routing with synthetic IME/window events and native frames. They covered preparation only, rejected late text after focus loss, IME Enter handling, AltGr, stale gestures, one-time read grants, and discarding memory on close. They injected no desktop keys, sent no `J` edits, and called no model. The preceding private IBus tests cover the real C edit protocol. The first UI run found unnecessary cleanup and resize without assistant state; after making that path a no-op, the original complete gate passed independently without relaxed rendering assertions or deadlines.

The subsequent [candidate metadata record](../history/2026-12/leselang-candidate-metadata.md) keeps the new indexed-read, assistant-command and official-worker checks separate from those earlier runs. It preserves the original failures and declaration hashes rather than rewriting release evidence or claiming complete application coverage.

The [task-input checks and LeseLang consumer feedback](../history/2026-12/leselang-consumer-feedback.md) record reusable parameterized tasks and distinguish completed Suzaku adaptation from potential upstream improvements. That record does not change the earlier UI, native-protocol or release acceptance scopes.

The subsequent [revision-fenced read record](../history/2026-12/leselang-revision-fenced-reads.md) records the four appended read operations, preserved twenty-one-operation prefixes and separately executed regressions. It addresses the owner-consistency feedback without changing the worker protocol or establishing frozen snapshots, native CLI scripts or new UI acceptance.

The [2026-12-07 upstream refresh](../history/2026-12/leselang-upstream-refresh.md)
records the exact new source and local executable digest, explicit capability
checking, LF boundary correction and separate compatibility tests. Earlier
release and consumer records keep their original pins and outcomes.

The [December follow-up feedback](../history/2026-12/leselang-consumer-feedback-2026-12-07.md)
separates resolved upstream requests from new conformance, discovery-policy,
upgrade-receipt and diagnostics proposals, with native-assistant limits explicit.

Source references: [official scalar host protocol](https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/docs/operations-host-protocol.md), [upstream version policy](https://github.com/Team-silvortex/leselang/blob/a7be15b66108fbfe9a6a914cec03f6fb213ae173/docs/versioning.md), [application integration](../../src/leselang.rs), and [CLI](../../src/bin/suzaku_tool/leselang.rs).

Direct Rust embedding is currently blocked by incompatible Serde requirements: Suzaku uses `^1.0.229`; this LeseLang commit pins `=1.0.228`. Each project retains its own dependencies and lockfile, communicating through the official process protocol without copying or modifying the language runtime. The separate assistant model adapter proposes typed operations rather than executing Lese scripts; CLI isolation and native script restrictions remain intact.
