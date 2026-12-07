# Assistant configuration persistence — 2026-12-07

Source-only development on the existing dirty `4d6ea2f` working tree; package
metadata remains 0.10.8/build 58. Earlier source changes and evidence are retained.
This is not a release, installation, remote CI or real-model receipt.

## Boundary

The assistant now owns a separate `assistant.json` beside the selected IME
settings. It stores versioned connection identity, enablement, assistant cloud
consent and request policy. Credentials are environment-variable references;
conversation, replies, drafts, account sessions and native grants are not stored.
Existing IME/panel backup and restore deliberately do not include this file.

The synchronous store is bounded to 16 KiB and runs on one independent settings
worker in the panel. Loading, saving and clearing are single-flight. The GUI
shows pending/saved/unconfirmed state separately from the model task, including
on the conversation page. The normal exit hook allows two seconds to finish an
outstanding file operation; this is not a forced-exit/power-loss guarantee.

Observed bytes and a cooperative lock protect against silent concurrent updates.
Save uses private staging, atomic publication and directory synchronization.
On Unix, unexpected ownership, group/other access, executable/special modes,
hard links and nonregular files are rejected. Final symlinks are not followed.
IME file names colliding with `assistant.json`, and final-component IME symlinks,
disable this store rather than allowing an alias to modify IME settings. A small
invalid JSON file can be explicitly cleared, but not overwritten by an ordinary
save. Oversized or unreadable/unsafe files need manual repair. These checks are
not a transaction against malicious same-user filesystem races.

Reload/clear immediately retire dialogue and proposals, even for an unchanged
model identity. Clear requires two fresh UI actions; storage changes or other
actions retire the confirmation. Loading never sends a model request, and a
failed reload stays disabled. Closing only the assistant window leaves the
process-owned storage worker alive. Storage busy contributes to event-loop wakeup
even while the window is hidden. Saved consent does not authorize automatic text
transmission or native operations.

## Retained failures

- The first compile failed with E0282 for the new channel's unannotated item
  type. Adding `sync_channel::<Operation>` fixed the compile; no test assertion
  changed.
- The next focused run passed 78 library tests, then failed two new worker tests
  after 79 panel passes. Their temporary directories inherited a group-writable
  umask, so the production private-directory guard correctly rejected saving.
  The fixture now explicitly creates 0700 directories; no guard was relaxed.
- The first private-window run reached restoration but failed the new clear
  assertion. The reopened controlled window had not received a focus event, so
  production correctly ignored both clicks. The fixture now supplies that event
  and additionally asserts the visible first-click confirmation before the
  second click. The old focus/gesture protections and timeout remain unchanged.

Review also replaced misleading I/O error labels: rename or removal can succeed
before directory synchronization fails. The interface therefore reports an
unconfirmed saved/cleared state instead of promising the old file is unchanged.

A later review found that an existing model runtime revoked saved cloud consent
again when a reload first switched through disabled defaults. Successful private
file loads now reapply saved consent only after establishing that exact identity;
ordinary recipient changes still revoke it. A new synthetic runtime regression
checks both paths without creating a provider or sending a request. The first
complete related-target run predates this correction; its result is not reused
as final acceptance. Documentation validation also caught a 201-line architecture
entry; joining its storage-summary paragraphs restored the existing 200-line
limit without relaxing the documentation gate.
Strict Clippy subsequently rejected one needless borrow in the new symlink
fixture; that expression was corrected without changing its assertion or lint.

## Checks

Rust checks use 1.95.0, locked offline dependencies, two build jobs and
single-threaded tests. Logs and actual process-exit receipts are retained in
`/tmp/suzaku-assistant-persistence.KryVxI/`.

- Focused independent rerun: **78 library + 82 panel + 8 CLI = 168 passed**,
  zero failures, one existing explicit ignore; actual exit 0 in 18.268 seconds.
  Filtering is intentional. It includes 20 storage, three settings-worker and
  six new persistence-view tests alongside the prior assistant tests.
- Private Xvfb/D-Bus/XDG GPU rerun: **1 passed**, 428 unrelated panel tests
  filtered, actual exit 0 in 11.513 seconds including compilation. It exercises
  save, same-config reload, recreated process-owned state, empty restored
  conversation and two-click clear through production window routing. The main
  input draft and display settings remain unchanged; saved JSON is checked not
  to contain synthetic dialogue/draft/proposal text. Existing local HTTP and
  native one-time-read assertions remain. No personal IBus service, physical
  keyboard event, real model or installed package participates. Software-renderer
  EGL/DRI3 warnings remain visible in the log.

After the saved-consent correction, the complete related-target all-feature run
independently passed **938 library + 401 panel + 51 CLI + 9 controlled Lese-worker
tests = 1399 passed**, zero failures, 31 existing explicit ignores and zero
filtering, actual exit 0 in 83.123 seconds. This is the complete selection of
those targets, not all project integration binaries or Doc-tests. It precedes
only the test-only needless-borrow correction mentioned above.

On the final source, strict all-target/all-feature Clippy with `-D warnings`
passed (actual exit 0, 40.017 seconds), and the GPU-free assistant selection
passed **78 library + 8 CLI = 86 tests** (actual exit 0, 9.622 seconds; unrelated
tests filtered). The private GPU fixture was independently rerun in a third new
profile: **1 passed**, 429 unrelated tests filtered, actual exit 0 in 16.113
seconds. Formatting and whitespace checks also passed.

Documentation tests 52/52, package-documentation tests 21/21, offline-pack
shipping 11/11, native partition guards 19/19 and tensor tests 34/34 passed.
Navigation/language validation passed with 32 English originals and 26 Chinese
reference pairs. The source tensor retains all 226 old evidence records and all
maturity scores; only F71's scope/limitation changes with the added persistence
record. Earlier historical records remain unchanged rather than being relabeled
as current persistence acceptance.

## Remaining acceptance

Windows ACL/hard-link parity, macOS runtime behavior, installed desktop behavior,
slow/removable/network filesystems, forced termination and power-loss durability
are not qualified here. Conversation persistence, assistant backup/import/export,
desktop-keyring setup, streaming, multistep automatic execution and a Silvortex
assistant gateway remain outside this change. See the maintained
[assistant guide](../../assistant.md) for the current user workflow.
