# Independent assistant model window — 2026-12-07

This follows the [task-contract foundation](assistant-task-contract.md) at working
tree `4d6ea2fa4b793f65e801eadca7b294ea405126b7`. Earlier uncommitted work is retained;
package metadata remains 0.10.8/build 58. This is not a release, installed upgrade
or remote CI receipt.

## Implemented boundary

- `HttpAssistantProvider` adapts existing local/cloud transports to an assistant
  request, not a prediction prompt. Explicit identity, separate consent and
  policy are required; there is no model discovery, retry or recipient fallback.
  HTTP request/response limits are 32/128 KiB, with a strict 16 KiB inner result.
- `AssistantRuntime` owns one background thread, bounded queues and one task.
  Configuration changes, cancel and close retire old leases. Noncooperative work
  keeps its slot until drained; reopening cannot create additional workers.
  The original deadline includes queueing and shutdown does not join on the UI.
- The window edits its own RAM connection, enablement and consent. Copying input
  settings copies identity only. Ordinary messages send only assistant context;
  local commands and native operation results do not silently enter it.
- A model may return one registered native Read/Edit proposal, never a grant,
  host, context or revision. The UI previews its exact operation/literal data and
  uses the existing one-time authorization path. No model output executes itself.
- Forty-three new interface keys have all seven non-English translations. Model
  state and failures are fixed localized labels, not provider error bodies.

Current workflow and limits belong to the [assistant guide](../../assistant.md).
Settings do not persist across panel exit. Streaming, multistep scripts,
automatic commits and the Silvortex assistant gateway are not implemented.

## Retained failures and review corrections

The first focused run exited 101: the library passed 58 tests, but one new view
test failed after 66 panel passes and one explicit ignore. After deleting one
emoji, the fixture had 252 UTF-8 bytes and incorrectly expected two Japanese
characters (6 bytes) to fit the 256-byte model-ID limit. The fixture now inserts
one Japanese character (3 bytes); the production limit and rejection assertions
were not relaxed. The independent rerun passed 58 library, 68 panel and 8 CLI
tests, with one original panel ignore.

Review also found two routing/consent gaps before the final selected-target run:
whitespace-prefixed slash text could reach the ordinary-message branch, and
granting consent with an edited-but-unapplied recipient could authorize the old
connection. Owner routing now keeps all leading-whitespace slash input local
(the strict parser still rejects it), and both view and owner require the
displayed recipient to match the applied connection before granting consent.
Revocation remains available even with an invalid dirty editor. New tests retain
these boundaries. No old native authorization assertion or timeout was loosened.

The existing three-snippet history layout also clipped longer model replies and
proposal arguments without a way to inspect the rest. Bounded, Unicode-aware
pages now cover all retained records and the complete proposal, with explicit
previous/next controls and PageUp/PageDown routing. New content opens at its own
starting page. Formatting/control characters are made visible without changing
the stored conversation or operation arguments. Paging grants no authority.

## Independent checks

Commands use Rust 1.95.0, the locked offline dependency set, two build jobs and
single-threaded tests. Temporary logs/exit receipts are under
`/tmp/suzaku-assistant-ui.1mBxhL/`; they are development evidence, not persistent
product data.

- Complete selected-target all-feature run: 918 library + 386 panel + 51 CLI +
  9 controlled Lese-worker tests = **1364 passed, 0 failed, 31 existing ignores**,
  zero filtering, actual exit 0 in 84.264 seconds. This is not all project test
  binaries or Doc-tests. It includes nine assistant HTTP and twelve worker tests.
- Separate existing private GPU test: **1 passed**, actual exit 0 in 16.992
  seconds including rebuild. Private Xvfb/D-Bus/XDG and software Vulkan exercise
  real surfaces and production routing with synthetic events. The added local
  HTTP fixture verifies settings application and enablement, explicit message
  transmission, reply/proposal display, no native edit, unchanged main draft and
  clearing/revocation when disabled. Earlier one-time read/pointer tests remain.
  It sends no physical keys or `J` edits and starts no personal input service.
  Xvfb's EGL/DRI3 warnings remain visible; they did not prevent rendering/assertions.
- Strict desktop Clippy, all targets/all features with `-D warnings`: actual
  exit 0 in 38.984 seconds.
- Independent GPU-free library/CLI regression: **916 passed, 0 failed, 2 existing
  ignores**, zero filtering, actual exit 0 in 81.264 seconds. GPU-free all-target
  Clippy with `-D warnings` also exited 0 in 35.265 seconds.
- Static documentation 52/52, package-documentation 21/21, offline shipping
  11/11 and native CI-partition preservation 19/19 passed separately. English
  navigation/language checks and 300 packaged audit links resolved. Formatting
  and whitespace checks passed.

The results above precede the final history-pagination change. After that change,
the same complete selected-target command independently passed **1369 tests**
(918 library + 391 panel + 51 CLI + 9 worker), with 31 unchanged explicit ignores,
zero filtering and actual exit 0 in 102.553 seconds. Five new pagination tests
reconstruct full multilingual content, verify new-content/resize anchors, retire
old clicks and keep tiny-window controls separate from the composer. A private
window fixture additionally returns a long trilingual HTTP reply to exercise
presented page controls and keyboard routing: **1 passed**, actual exit 0 in
11.055 seconds including rebuild, with 419 other panel tests explicitly filtered.
This remains synthetic HTTP and private UI acceptance, not a real model call.
Final all-target/all-feature strict Clippy exited 0 in 5.621 seconds. Formatting,
the 19 native-partition guards, 34 tensor checks, documentation navigation and
300 packaged audit links were checked again after integration.

## Scope and evidence preservation

Only F71's implementation score rises from 1 to 2: a limited real adapter/UI
route now exists, but settings are session-only and live-model quality remains
unverified. Its other criteria remain `[2, null, 1]`. All 224 preceding evidence
records and all 80 other maturity cells are preserved; two scoped records are
appended. Earlier foundation evidence remains a record of that stage, not a
claim that the new HTTP route was already tested then.
Canonical comparisons confirmed all 224 old evidence hashes unchanged and only
F71's score/limit hash changed among 81 cells. The final implementation/test
source digest is
`e0ab0d804a49078aea8e7973fb15e285580a332ed73bb72f1d1333dde1070fb9`.

No real model, credential lookup by development tools, cloud login, installation,
desktop service/configuration change, dependency/version change, commit, push,
package publication or recurring follow-up was performed. These checks do not
establish cross-platform runtime, personal IBus or installed-package acceptance.
