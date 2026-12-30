# LeseLang application operations

English source · [简体中文参考](../zh-CN/development/leselang-integration.md) · [Developer handbook](README.md#integrations) · [Desktop Assistant](../assistant.md) · [Phone settings](../../android/assistant.md#keyboard-settings-with-the-assistant)

`suzaku_tool leselang` runs bounded scripts on Linux through LeseLang's official `lese.operations` protocol. Each run owns either a temporary draft or a fresh settings preview. CLI scripts have no access to your everyday IBus session, panel, model services, cloud accounts or personal configuration through Suzaku.

The typed registry defines **43 distinct operations**. The two draft targets share 24. Local adds three and native adds five. Settings adds five. The keyboard preview reuses the settings revision read and adds six operations.

| Target | Operations | CLI execution | Panel use |
| --- | ---: | --- | --- |
| `local` | 27 | Default. Isolated English, Chinese or Japanese draft | None |
| `native` | 29 | Discovery only | One authorized operation on a focused public input field |
| `settings` | 5 | Isolated preview starting in standard mode | Review completion, input language or translation target in Assistant |
| `keyboard` | 7 | Isolated list of proposed keyboard changes | Android can review several settings on one card |

The desktop assistant can prepare **33** operations, comprising all 29 native operations and four settings operations. The settings revision belongs to the owner and stays out of model proposals.

The [Android assistant](../../android/assistant.md#keyboard-settings-with-the-assistant) can prepare **13** operations. Six overlap with desktop. Six are keyboard preferences. The phone-only typing level uses the current model grant outside the worker catalogs. See `android_keyboard_proposals.operations` and `keyboard_settings` in the coverage report. To build a local command, use `command_arguments` for positional order and `arguments` for allowed values. For example, `/themes` takes `light` then `dark`, regardless of JSON key order.

`leselang coverage` lists the proposal names in `assistant_proposals.operations`.
The `assistant_ui` flag requires the GPU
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
target/debug/suzaku_tool leselang describe --target settings
target/debug/suzaku_tool leselang describe --target keyboard
```

<a id="prepare-the-050-worker"></a>
<a id="prepare-the-051-worker"></a>

### Prepare the 0.5.2 worker

The Linux CLI uses scalar v4 and starts a fresh worker for each script.
Keep your existing grants and settings. After checking the new build, point
`--worker` at its absolute path. The Android assistant uses Suzaku's
[shared operation definitions](../../android/assistant.md#keyboard-settings-with-the-assistant)
and asks for confirmation on the phone. It does not run the Linux worker.
A CLI keyboard preview leaves the phone's settings untouched.

Use a trusted local clone containing both the [0.5.2 candidate registration](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/project/version.json)
and its [designated source](https://github.com/Team-silvortex/leselang/blob/18e6d83c0eacebb96969839f1cd5e781ce6d22a5/hosts/registered/Cargo.toml)
(`18e6d83c0eacebb96969839f1cd5e781ce6d22a5`).
The source tree's own `project/version.json` still lists 0.5.1. The
[Suzaku pin](../../scripts/leselang-worker.json) identifies both commits and
the digests of the two upstream lockfiles.

The [offline builder](../../scripts/prepare-leselang.py) needs Linux, Python 3.12+,
Git, Rust 1.98.0 installed through rustup and cached crates for the registered
host and Rust schema, including `serde_json 1.0.157`. To fill a missing or
outdated cache, run `cargo +1.98.0 fetch --locked`
with `--manifest-path hosts/registered/Cargo.toml` and then with
`--manifest-path packages/rust/schema/Cargo.toml` in a separate checkout of the
designated source. Run the following from the Suzaku repository.

```sh
python3 -B scripts/prepare-leselang.py --checkout /path/to/leselang \
  --tool "$PWD/target/debug/suzaku_tool" &&
worker="$PWD/target/leselang/0.5.2/leselang-agent-worker" &&
"$worker" --version &&
target/debug/suzaku_tool leselang worker-check --worker "$worker"
```

Run the block together. If preparation fails, stop before using any
existing worker. Expect `leselang-agent-worker 0.5.2` from `--version`.
Use `worker-check` to inspect scalar capabilities. This check alone cannot
establish the binary's origin.

The builder exports only the pinned Git tree. It checks the worker version,
discovery bytes, real execution, nesting limits and all four catalogs with
LeseLang's own Rust schema. A successful build leaves the worker and `build.json`
in the ignored version directory. A conflicting directory stays intact.
For a disposable check, run just the Python command with `--check-only`.
It discards that build, so the path above might still name a previous
file. Suzaku never selects the worker automatically or bundles it with
the application. The builder does not install it globally.

### Run a script

Use the absolute worker path prepared above in place of the example path.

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

target/debug/suzaku_tool leselang run examples/leselang/adopt-selected.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --text hel --allow suzaku.read --allow suzaku.edit
```

The first example returns local candidates. The second switches to Simplified Chinese, enters `nihao`, selects index 0, and reads the draft. A successful report includes the evaluator's return value and Suzaku's observed `seed`, `draft`, `language`, `revision`, candidate text, and operation count. Selection changes only this run's draft. The third example demonstrates replacement, append, Unicode scalar deletion, and candidate navigation, ending with the raw seed `hell`.

No capabilities are granted by default; repeat `--allow` for each grant. `--text-file FILE` supplies input instead of `--text`. Attach literal text that starts with `--`, as in `--text=--help`; use `--text=` for an empty draft. These values are host data, never options, grants, or source code interpolation. Keep private text out of command-line arguments that may be logged. Source and text files must be bounded UTF-8 regular files; final-path symlinks are rejected.

### Preview completion settings

Run the [completion example](../../examples/leselang/completion-mode.lese) with a named mode and explicit grants.

```sh
target/debug/suzaku_tool leselang run examples/leselang/completion-mode.lese \
  --target settings --worker /absolute/path/to/leselang-agent-worker \
  --arg choice=deep --allow suzaku.read --allow suzaku.completion
```

The script reads the preview revision, sets the requested mode and reads it back. The report includes `mode="isolated_settings_preview"`, `completion_mode="deep"`, `revision="1"`, `effects=3` and `persisted=false`. Every run starts again at `standard` and revision `"0"`. The preview cannot read or write personal settings, run a prediction or edit a draft. It rejects `--text`, `--text-file`, `--language` and draft editing grants. The default draft target rejects `suzaku.completion`.

The [language tools example](../../examples/leselang/language-tools.lese) previews a change to Japanese input and a Portuguese translation target. Each change needs its own grant.

```sh
target/debug/suzaku_tool leselang run examples/leselang/language-tools.lese \
  --target settings --worker /absolute/path/to/leselang-agent-worker \
  --arg inputId=ja --arg targetId=pt \
  --allow suzaku.read --allow suzaku.language --allow suzaku.translation
```

The expected report includes `input_language="ja"`, `translation_target="pt"`, `revision="2"`, `effects=3` and `persisted=false`. An unset language or target is `null`. The preview reads no draft, opens no panel and requests no translation.

Rust callers can use `preview_settings(worker, source, grants, timeout, pairs)`. It uses the same worker protocol, argument bounds, deadlines and report validation as the draft runner. To change your own mode, follow the [Assistant confirmation steps](#panel-local-operation-assistant).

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
inputs, scalar encodings, execution defaults, and sufficient limits for all
four catalogs. The pinned worker allows 32 operations per target, leaving
five local, three native, 27 settings and 25 keyboard slots.
The `worker_features` map reports `compile_diagnostics_v1`, `compile_diagnostics_v2`
and `execution_profile_v1` independently. Missing, duplicated or malformed
version entries cannot establish support. Optional features default to off.
If a worker requires a larger minimum catalog, discovery can report
`targets.settings.supported=false` while both draft targets remain compatible.
Larger advertised capacities do not
increase Suzaku's own budgets. The result contains only the host's compatibility
summary, not arbitrary worker fields or diagnostics.

No source, draft, task arguments, grants, personal environment or model settings
are sent. `--text`, `--arg` and `--allow` are invalid for this command. The same
100–10000 ms timeout range applies; a complete response must be followed by EOF
and successful process exit. Malformed, duplicated, oversized or extra output,
incompatible capabilities and unsupported discovery fail explicitly, with no
automatic retry or execution fallback.

Check the executable's origin separately. Discovery cannot grant access or
attach a target. An ordinary run can still use an older trusted v4 worker that
lacks discovery. A run with an optional feature requires a successful check.

### Call a read-only task by ID

The [interface](../../src/leselang/interface.rs) projects the same typed
registry into [Lese interface v1](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/operation-interface.md).
`interface` lists operation signatures, effects and task steps. `tasks` returns
the `lese.tasks` catalog. Neither command needs an executable or a grant.

```sh
target/debug/suzaku_tool leselang interface --target native
target/debug/suzaku_tool leselang tasks
target/debug/suzaku_tool leselang invoke preview_candidates \
  --worker "$worker" --allow suzaku.read --language zh-Hans --text nihao
target/debug/suzaku_tool leselang invoke read_completion_mode \
  --target settings --worker "$worker" --allow suzaku.read
target/debug/suzaku_tool leselang invoke read_settings_revision \
  --target keyboard --worker "$worker" --allow suzaku.read
```

Local has ten tasks, native eight, settings two and keyboard one.
Only native excludes `invoke`. All tasks take zero
named arguments and require exactly `suzaku.read`. The draft is host input.
No task accepts caller-supplied steps, a program file or an edit grant.

`preview_candidates` reads `suzaku.revision`, passes that exact value to
`suzaku.candidates.list_at` and returns a typed list containing `你好`.
The host verifies the order, arguments, result type and actual value before
publishing the result. A response carries the task ID, target, effect count
and result without the rest of the draft snapshot. Use `run` for editable
scripts and Assistant for reviewed native actions.

### Request compiler reasons or timing

The new [`run_registered_v3_detailed` Rust API](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/hosts/registered/README.md)
can locate the first syntax error in an in-process GUI v3 call. Suzaku's CLI
uses the scalar v4 diagnostics below. An error message alone cannot tell you
whether an edit took effect.

```sh
target/debug/suzaku_tool leselang run examples/leselang/preview.lese \
  --worker "$worker" --allow suzaku.read --text hel \
  --compile-diagnostics v2 --execution-profile v1
```

Both `run` and `invoke` support either option independently. Version `v1`
diagnostics distinguish an unknown operation from an argument type mismatch.
Version `v2` adds syntax call depth and the compiler's call, node and depth
limits. Suzaku accepts a reason only before the first request, checks editor
spans as UTF-8 byte ranges and returns fixed codes. Other worker rejections
keep `leselang_worker_rejected`. Raw messages and identifiers stay private.

With `--execution-profile v1` the host waits for the exact `profile_ready`
record before sending source, arguments or grants. On success, `worker_profile`
contains `compile_ns`, `vm_local_ns`, `exchange_ns`, `exchange_count` and
`effects_accepted`. Missing or unusable samples become `null`. These are
worker measurements. They exclude startup and cannot prove a setting was
saved or a native edit committed. Unsupported options stop before execution.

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

The [shared registry](../../src/leselang/registry.rs) defines parameters, results, capabilities, mutation status, and target availability for discovery and dispatch. Declarations sent to the official worker contain exactly the protocol's four allowed fields. `coverage` reports target support, `mutates` and `requires_revision` separately. Candidate metadata appended three declarations after each draft target's original eighteen. Four revision-fenced reads followed. Highlight adoption and one-step undo follow all 25 earlier local declarations and all 27 earlier native declarations, including native page navigation. Their names, signatures and order are unchanged.

The [authority module](../../src/leselang/authority.rs) checks grants, targets, arguments and revisions for all four targets.
Each [owner](architecture.md#lese-operation-admission-and-execution) handles execution, frame checks and receipts.

Run the [keyboard example](../../examples/leselang/keyboard.lese) with the pinned worker to preview a right-handed layout and a light/dark pair.

```sh
target/debug/suzaku_tool leselang run examples/leselang/keyboard.lese --target keyboard \
  --worker "$worker" --allow suzaku.read --allow suzaku.keyboard \
  --arg side=right --arg day=baihu --arg night=xuanwu
```

The [preview](../../src/leselang/keyboard.rs) starts at revision zero. Each admitted proposal increments its own revision. The report lists both proposals with `persisted` and `device_attached` false. Android accepts no scripts or grants from the CLI. Its [chat adapter](../../src/assistant/mobile.rs) can group two to five distinct preferences for one local decision. Fixed and day/night themes share one slot. Invalid steps reject the group. Only the device owner can save the whole card against one unchanged revision.

Isolated drafts and the native bridge share 24 operations.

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
| `suzaku.candidates.adopt_selected(revision)` | Revision after making the highlighted candidate the editable seed, integer | `suzaku.edit` |
| `suzaku.candidates.undo_adoption(revision)` | Revision after restoring the spelling replaced by the last adoption, integer | `suzaku.edit` |

The [highlight example](../../examples/leselang/adopt-selected.lese) moves one
row, adopts the full replacement and appends `!`. Each edit uses the revision
returned by the previous operation. An empty list or stale revision stops the
script before adoption. Nothing is committed to an application.

The [undo example](../../examples/leselang/undo-adoption.lese) uses the
same first two edits and then restores the spelling. Run it with `--text hel`
and grants for `suzaku.read` and `suzaku.edit`. The isolated draft keeps one
previous spelling in memory for the current run. Reads, failed operations and
adopting identical text preserve it. Any other successful mutation consumes
or replaces it. An unavailable undo returns `no_adoption` with no deletion.

These three operations are available only for isolated drafts:

| Operation | Result | Required capability |
| --- | --- | --- |
| `suzaku.language.set(language, revision)` | Revision after switching language, integer | `suzaku.language` |
| `suzaku.languages.list()` | Available language IDs, string_list | `suzaku.read` |
| `suzaku.prediction.status()` | Prediction status, string | `suzaku.read` |

The native bridge adds five operations. Each requires `suzaku.edit` and returns the confirmed host revision.

| Operation | Host behavior |
| --- | --- |
| `suzaku.candidates.adopt(index, revision)` | Adopt a candidate as an editable draft without committing to the application |
| `suzaku.draft.backspace(revision)` | Let the host cancel Compose, undo adoption, or backspace |
| `suzaku.composition.continue(revision)` | Continue input using the host's explicit-selection and space semantics |
| `suzaku.candidates.page_next(revision)` | Select the first row of the next six-slot page |
| `suzaku.candidates.page_previous(revision)` | Select the first row of the previous six-slot page |

Both page operations use the same absolute row calculation as the native panel. A move from row 5 to the next page selects index 6, and returning from index 6 selects index 0. There is no wraparound. An empty list returns `no_candidates` and an unavailable page returns `selection_boundary`. Neither a boundary nor a page selection commits the draft.

The [settings host](../../src/leselang/settings.rs) owns the mode, optional language choices and an independent revision in memory.

| Operation | Result | Required capability |
| --- | --- | --- |
| `suzaku.settings.revision()` | Current settings revision, integer | `suzaku.read` |
| `suzaku.completion.read()` | `standard` or `deep`, string | `suzaku.read` |
| `suzaku.completion.set(mode, revision)` | Next settings revision, integer | `suzaku.completion` |
| `suzaku.settings.language.set(language, revision)` | Next settings revision, integer | `suzaku.language` |
| `suzaku.translation.prepare(target, revision)` | Next settings revision, integer | `suzaku.translation` |

Completion accepts `standard` or `deep`. Input language accepts `en`, `zh-Hans` or `ja`. Translation accepts those three plus `ko`, `es`, `fr`, `de` and `pt`. Settings operations require an exact ID. Every accepted change consumes the current settings revision, including a repeated choice. Invalid IDs, stale revisions and overflow leave the object unchanged. Only the panel can apply a reviewed change to the live application.

Named parameters `text`, `language`, `target` and `mode` are strings. `index` and `revision` are integers. Source programs use named arguments and integer expressions. Wire integers are canonical unsigned decimal strings, avoiding precision loss from JSON floating-point numbers.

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

A fixed 350 ms absolute deadline covers preparation, queueing, connection, writing, reading, and owner acceptance. Dequeueing cannot restart it. CLI runs use their own budgets and never enter this queue.

The owner must call `observe_frame` for every subscription, focus, privacy, and context update, and `cancel` on disconnect. Preparation and background execution share a revocable lease. Revocation, cancellation, rebinding, and destruction invalidate old jobs. A session cannot rebind while a task remains in flight: even after cancellation, drain its completion, resolve possible effects, and recover explicitly. Dropping the session cancels work, closes the queue, and joins its sole thread.

The [`J` edit transport](../../src/platform/linux_ime_sync/owned_edit.rs) accepts typed non-Commit operations bound to host, context, and revision. The C host rechecks them in the IBus main context, applies existing semantics, and immediately freezes `1 + one JSON frame + newline` for the existing nonblocking IPC writer. The client requires EOF on the same connection, an advanced revision, the same public context, and no duplicate JSON fields. Subscription frames cannot fill in missing success bytes. An unsupported edit fails without switching protocols.

The `U` action inside `J` requests one undo from the focused engine. It carries
no replacement text. Only the host can see the saved spelling. A missing record,
an unfinished Compose sequence or an out-of-budget spelling blocks restoration.
The client requires a changed, nonempty seed in the matching receipt. Older
hosts cannot perform this action. There is no fallback to Backspace, `A` or
`E`. The engine also checks the hidden spelling before honoring an adoption
undo via `J` Backspace. Choosing the same literal again by number or through
the panel preserves an existing undo.

`J` rejects continuation during an unfinished Compose sequence without cancelling Compose. This prevents hidden state from producing multiple scalars and bypassing the budget. The bridge also rejects over-budget Continue receipts. Cancellation, timeout, and lost receipts mean execution was unconfirmed, not that no edit happened. Late success is not adopted automatically; there is no retry or rollback.

The native bridge selects rows on adjacent pages without exposing screen geometry. Language switching, completion mode and translation setup use separate settings operations. The bridge excludes prediction status, packs, translation requests and cloud login. System commits, shell, file access and computer control remain outside all four catalogs.

## Panel local operation assistant

Open the separate Assistant window from the tray. Its slash commands work locally;
ordinary messages use an independently configured model only after enablement
and, for cloud connections, separate consent. The default has no model connection.
See [assistant configuration and conversation](../assistant.md). Window history
and model conversation are RAM-only and discarded on close; neither is copied
into the main draft, settings search or persisted preferences.

The assistant prepares one proposal at a time. A command or model response alone grants no authority. The confirmation location depends on the target.

**Completion settings.** On Linux, submit `/completion` to check the current mode, `/completion deep` for sentence continuation or `/completion standard` for regular completion. Click the matching action once **inside Assistant**. You can stay in that window. The action is bound to the displayed proposal, mode and settings revision. Wait for input settings to finish syncing if the action is unavailable. A read uses `suzaku.read`. A change needs the separate `suzaku.completion` grant.

A read or a request for the current mode displays the confirmed mode without writing. For a change, the panel sends only the mode through the Linux input settings path and waits for a matching receipt. If confirmation is missing, check the current mode before preparing another change. The settings request contains no draft text. Model enablement, cloud consent and text submission remain separate. The `/mode` command reports whether a draft is composing.

**Input language.** Submit `/input en`, `/input zh` or `/input ja` and confirm the language in Assistant. The Linux panel uses a separate draft-preserving change and waits for the host to confirm it. An older host rejects this request. There is no fallback to a change that might drop the draft. The native command `/language` remains read-only. `/language ja` is invalid.

**Translation.** Submit `/translate` with a target such as `/translate fr`. The choices are `en`, `zh`, `ja`, `ko`, `es`, `fr`, `de` and `pt`. Confirmation opens the translation tool with the chosen target. Review the text there and click **Translate** to send a request. The proposal cannot carry draft text, start the request or apply its output. Both `/input` and `/translate` accept `zh-Hans` as well as the local shortcut `zh`.

**Native input.** Prepare the proposal, return to a public field in the target application, then click the one-time grant in the native candidate panel without taking focus. Each grant provides only the required `suzaku.read` or `suzaku.edit`, bound to the displayed host, context, revision and proposal generation. Press and release must use the same pointer and the same successfully rendered button. A proposal is consumed once, including on failure, with no automatic retry.

| Command | Prepared operation |
| --- | --- |
| `/draft`, `/seed`, `/candidates`, `/language` | Read the rendered draft, raw seed, candidates, or language |
| `/revision`, `/count`, `/selected`, `/mode` | Read the revision, candidate count, selected zero-based index, or composition mode |
| `/kind N`, `/source N`, `/weight N` | Read one candidate's metadata; the canonical one-based UI index `N` (1–32) is translated to wire index `N - 1` |
| `/next`, `/previous`, `/select N` | Navigate or select candidates; `N` is a canonical decimal UI index from 1 to 32 and must identify an available candidate |
| `/page next`, `/page previous` | Select the first row of the adjacent candidate page. `/select N` still counts from the start of the list |
| `/adopt` | Continue from the highlighted candidate, including after changing pages |
| `/adopt N` | Continue from candidate N, counting from 1 across the full list |
| `/undo` | Restore the spelling replaced by the last adoption if still available |
| `/append TEXT`, `/replace TEXT` | Append or replace with literal text |
| `/clear`, `/backspace`, `/continue` | Clear, invoke host backspace, or continue input |

Commands do not trim text implicitly, chain execution, or parse shell, JSON, or Lese. `TEXT` preserves all whitespace after the first separating space and is limited to 1024 UTF-8 bytes and 256 Unicode scalars, with no control characters. See [editing a message](../assistant.md#while-composing) for caret movement and deletion. Enter confirms an active IME preview without preparing a proposal.

All reads still require a presented one-time `suzaku.read` grant. `/selected` reports a zero-based index: a result of `0` is the candidate addressed by `/kind 1` or `/select 1`. Metadata proposals carry no revision argument; the grant remains bound to the observed revision like other reads. In **Candidates**, choose **Original input** to review the seed or **Adopt** to prepare `/adopt`. Adoption needs a separate edit grant against the current highlight. Both forms keep the draft editable.

The displayed candidate list and the authorization strip use one-based
positions. An unavailable candidate keeps its proposal pending and disables
approval. A local read can display the full 4096-byte list plus numbering,
across multiple pages. The assistant model receives none of this output.
Use **Edit → Undo choice** for a one-step undo. A native frame does not tell
the panel whether a spelling is still available. If the action is unconfirmed,
check the draft before doing anything else.

Entering any application editing window, privacy changes, focus loss, disconnects, draft updates, scaling, or closing the window invalidates old targets or gestures. Disconnect boundaries survive mailbox coalescing. The assistant's known input contexts cannot become native targets. Native session sends and the old panel `A`/`E` path are mutually exclusive; assistant actions do not clear existing typing queues. The 350 ms confirmation deadline continues while the main panel is hidden. Cancellation and timeout establish only missing confirmation.

Candidate availability is a projection of all local native queues, independent of
the host's text revision. Dispatch disables candidate and paging actions;
draining a receipt, rejection, cancellation or timeout reconciles that projection
even when no newer frame is admitted. Other pending input keeps it busy. A
busy-only change retires old candidate/page presses and assistant-strip grants,
but does not rebuild the draft, move the page or finish an active handwriting
stroke. Unchanged idle polls do not invalidate the presented scene. See the
[completion-state regression record](../history/2026-12/assistant-candidate-busy.md).

The assistant uses the current theme, font and UI language. Bottom layout reserves space for the grant strip and hides it on short screens to keep the keyboard visible. Native grants are available only through the Linux path that supports a main panel without taking focus. The desktop model can propose one of 33 supported operations with literal arguments. The owner supplies the revision and requires the same target-specific confirmation as a local command. Multistep Lese scripts, cloud account control and automatic commits remain outside this interface.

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

Each task uses a fresh process with an explicit absolute path and an empty
environment. Ordinary execution uses `--serve`. Profiling uses
`--profile-operations=v1 --serve` after discovery. A single deadline covers
discovery, handshake, command exchange, EOF and exit. On Linux an exclusive
local stream lets the worker send a full frame directly. If setup fails,
Suzaku selects a pipe before starting the process. Both paths keep bounded,
nonblocking reads. On failure Suzaku closes its descriptors, stops the
process group and reaps the child. No shell, PATH lookup, automatic download,
retry or sequential worker session is involved.

The worker is a trusted executable chosen by the user. `env_clear`, Fuel, and the capability catalog do not form an operating-system sandbox. Native candidate calculation has input and output budgets, but Fuel cannot preempt arbitrary Rust callbacks. A later script failure does not roll back in-process edits. Failed runs publish no successful result and discard the temporary draft or settings preview.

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

See the [0.5.2 record](../history/2026-12/leselang-052.md) for the scope of
this upgrade. The [0.5.1 check](../history/2026-12/leselang-051.md) compared
0.5.0 and 0.5.1 on the same Suzaku tree. The [earlier run](../history/2026-12/leselang-050.md)
preserves the comparison with [0.3.7](../history/2026-12/leselang-037-highlighted-candidate.md).

The following release-specific trial expects the exact version and discovery
digest. Every [shipped program](../../examples/leselang) must have a case.
The trial compares ordinary execution with both diagnostic versions under
profiling and removes a required grant from each case. The offline builder
also verifies task bindings, generated programs and nesting against the pinned source.

```sh
python3 -B scripts/test-leselang-integration.py \
  --tool /absolute/path/to/suzaku_tool \
  --worker /absolute/path/to/leselang-agent-worker
```

### Historical verification

The following runs predate the completion settings target. They provide no acceptance result for the preview, Assistant confirmation or settings receipt.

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

The [13 December consumer report](../history/2026-12/leselang-consumer-feedback-2026-12-13.md)
shows how to read five rows with typed helpers and reproduce two compiler
limits with a single read-only meter operation.

See the [scalar protocol](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/operations-host-protocol.md),
[upgrade guide](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/versioning.md#upgrade-from-051-to-052),
[Suzaku host](../../src/leselang.rs) and [CLI](../../src/bin/suzaku_tool/leselang.rs).

Suzaku requires Serde `^1.0.229` and serde_json `^1.0.151`. The 0.5.2 worker
and schema require Serde `=1.0.228` and serde_json `^1.0.157`. Both upstream
lockfiles select serde_json `1.0.157`. Building the worker separately leaves
Suzaku's lockfile intact.

Assistant proposes typed operations. The host handles approval and checks
receipts. Native CLI scripts remain unavailable.
