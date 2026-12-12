# Assistant editing and completion receipts

Checked on 2026-12-12 against the working tree based on [0.11.3](../../releases/0.11.3.md),
`d260601315efb133b04133db9b0128a6951d7e45`. See the [editing guide](../../assistant.md#while-composing).

## Reproductions and corrections

- A focused chat reduced to 960 × 220 could prepare a message with Enter
  even though the field and Send button were absent. The new private window
  regression failed on this path before the fix. Both chat and model settings
  now require a presented editor. Fresh keystrokes can arrive between draws.
  Losing the editor retires its IME preview and keeps the committed text.
  The window can still be closed.
- At 640 × 352 with small text, adding shortcuts displaced the last visible
  history row. The height sweep failed there before the fix. It now checks
  all three text scales at 640 pixels wide from 220 through 616 pixels high
  in four-pixel increments. The transcript keeps navigation and at least one
  row before additional controls appear.
- A failed completion-mode write followed by a matching status read could
  report success. The tray now preserves the origin of the snapshot. The
  owner reconciles controls but reports an unconfirmed operation when no
  write acknowledgement arrives. It does not infer a failed save or retry.

## Ownership and boundaries

| Boundary | Evidence |
| --- | --- |
| Editing and presentation | The [view](../../../src/bin/panel/assistant_view.rs) holds UTF-8 byte boundaries separately for the chat and active model field. Hit positions come from the [rendered line](../../../src/ime/gpu/text_helpers.rs). A fresh press and matching release use the presented generation. A rejected or active preedit blocks repositioning and editor commands. |
| Keyboard and IME | The [window](../../../src/bin/panel/assistant_window.rs) uses the displayed caret for IME placement. Direct insertion, IME commit and deletion preserve the suffix. The private test inspects requests locally and discards them before dispatch. |
| Completion writes | The [tray](../../../src/bin/panel/tray.rs) distinguishes a write response, a status read and an unavailable host. The [panel](../../../src/bin/panel.rs) retires the pending review before reconciling an unacknowledged snapshot. A matching value alone cannot establish who saved it. |
| Execution and resources | Editor actions do not create model jobs, retire transport slots or change grant lifetimes. These checks do not establish whether a remote write completed after a lost response. |

## Local verification

The selected all-features run passed 1,440 tests with 32 explicit ignores.
It covered the library, panel, LeseLang worker, model setup UI, auxiliary
window and surface recovery, and prediction protocol. The isolated Linux UI
gate passed 26 tests. Four settings audit cases passed separately. Strict
all-target, all-feature Clippy passed. These scopes overlap.

During development a new assertion accessed a private input flag and failed
to compile. A test-only observer now reads it. The existing clear-confirmation
test also assumed Enter would prepare an invalid model form. It now uses a
valid form for that action and separately checks rejection and confirmation
reset on invalid input.

The checks used synthetic events, a private Xvfb session, software rendering
and simulated host replies. Physical keyboards, personal desktop sessions,
live model quality and packaged builds remain outside this evidence.

## CI dependency setup

The [0.11.3 Linux package job](https://github.com/Team-silvortex/Suzaku-map/actions/runs/48954402542/job/150568878697)
stopped at dependency installation. The Microsoft Ubuntu 24.04 index returned
HTTP 403 and APT exited with status 100. The working tree scopes APT to the
runner's Ubuntu sources for all three Linux jobs and the PyYAML install.
The original package list, setup hash, test commands, deadlines and acceptance
checks remain in force. The local graph checks and offline APT index listing
exercise source selection only. The hosted runner still needs to verify the
change. Published 0.11.0 assets are unchanged.
