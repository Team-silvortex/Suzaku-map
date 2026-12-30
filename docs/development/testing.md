# Build and test Suzaku

English source · [简体中文参考](../zh-CN/development/testing.md) · [Developer handbook](README.md)

Run Linux and Rust checks from the repository root. Private tests leave your IME and model
account untouched. See [Android variants, JNI and emulators](../../android/development.md).

## Prepare the build environment

[CI](../../.github/workflows/ci.yml) pins Rust 1.95.0, Ubuntu 24.04 and the committed `Cargo.lock`.
Full Linux builds need a C compiler, `pkg-config` and development libraries for IBus/GLib,
X11, xkbcommon, Wayland, EGL and Vulkan. Graphics and app tests also need D-Bus, Xvfb, CJK
fonts, Python GI, GTK and Qt. Follow CI's full dependency list. A skipped test never counts as a pass.

```sh
cargo build --locked --all-features --bin panel --bin linux_ime_host --bin linux_ime_probe --bin suzaku_tool
```

See the headless gate for an offline CLI or shared library. Linux builds only a skeleton of
`macos_ime_host`. Native linking and input require macOS. Dev and test profiles save space by
disabling debug info and incremental builds. Use `-j 2` to limit jobs and `--offline` with a full cache.

Keep `__pycache__/` and `*.py[cod]` ignored and out of commits. Use `python3 -B` to skip bytecode.
Follow the [artifact retention rules](../../CONTRIBUTING.md#keeping-local-disk-use-bounded).
Treat a package-scoped Cargo clean as an explicit cache reset, separate from versioned
release retirement. Preview it, confirm affected builds and programs are idle, preserve
needed executables, then rebuild. Never shrink builds by deleting third-party caches,
release backups, failure logs or personal data.

Measure with `du -sh .git target/debug target/release` and `git count-objects -vH`.
Cargo links each integration target separately. Filter a [suite](../../tests/README.md) by
module. Use the [four daily vocabulary suites](lexicons.md#run-vocabulary-regressions).
Preview cleanup before renaming targets, while Cargo still recognizes the old names.
Rebuild the same profiles and measure again.

## Run the Rust gates

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features -- --test-threads=1
```

Run the headless gate in addition to the full-feature checks.

```sh
cargo clippy --locked --no-default-features --all-targets -- -D warnings
cargo test --locked --no-default-features --lib --bin suzaku_tool --bin macos_ime_host --test leselang_worker -- --test-threads=1
cargo build --locked --no-default-features --bin suzaku_tool --bin macos_ime_host
```

FFI tests share process state. Keep the full suite single-threaded and record its exit
status, failures and ignores. Report retries separately. Run ignored native/UI checks
only through their isolated entry points below. Desktop acceptance requires all features.

### Check a resized candidate list

With dependencies cached, run these three layout checks without a desktop.

```sh
cargo test --locked --offline --all-features --lib -- --exact --test-threads=1 \
  ime::gpu::candidate_list::tests::middle_source_survives_regrouping_until_the_next_user_scroll \
  ime::gpu::scene_basics::bottom_dock_tests::a_full_native_page_can_reuse_the_last_single_row_viewport \
  ime::gpu::scene_basics::bottom_dock_tests::a_compressed_native_row_cannot_steal_a_click_without_room_for_its_label
```

Expect three passes. [Identical labels](../../src/ime/gpu/candidate_list.rs) keep their
reading position as columns change. The [two height checks](../../src/ime/gpu/bottom_dock_tests.rs)
verify that one row keeps all six choices selectable and a label too tall to fit has no target or hint.
Run [UI tests](#run-private-ibus-and-graphics-tests) for presses spanning a resize or field change.
See [GTK trials](../history/2026-12/in-flight-edits.md#a-clickable-strip-with-no-readable-word)
for text received by the editor. Acceptance still requires the full Rust gate.

## Check documentation and static guards

```sh
python3 -B scripts/check-documentation.py
python3 -B scripts/test-documentation.py
python3 -B scripts/test-package-docs.py
python3 -B scripts/test-ci-release-graph.py
python3 -B scripts/functional-tensor.py --check
python3 -B scripts/test-functional-tensor.py
python3 -B scripts/test-offline-pack-shipping.py
python3 -B scripts/test-local-artifacts.py
python3 -B scripts/test-android-emulator.py
python3 -B scripts/test-gtk3-event-observer.py
python3 -B scripts/check-package-audit-links.py .
python3 -B scripts/test-ast-guard.py
python3 -B scripts/run-ast-guard.py test-native-model-fixture.py
```

These checks leave your IME untouched. See CI for language, keypad, shortcut, editor and IBus
lifetime tests. Use `run-ast-guard.py` for AST tests. Run ShellCheck and `bash -n` on shell changes.

The GTK 3 tests split synthetic frames inside a Chinese character and reject malformed
complete records. Identical redraws can leave no second log entry. Compare [visible
choices with the text the editor received](../history/2026-12/in-flight-edits.md#what-the-observer-could-establish).

After implementation or test changes, update source digests and evidence as required by
the [functional network](../functional-network.md). After moving documentation, check
relative links and the package's static documentation inventory.

## Run private IBus and graphics tests

```sh
bash scripts/test-linux-ci.sh ibus
bash scripts/test-linux-ci.sh ibus-custom-shortcuts
LIBGL_ALWAYS_SOFTWARE=1 bash scripts/test-linux-ci.sh ui
```

The runners create private D-Bus and IBus addresses, XDG directories, configuration,
sockets and virtual displays where needed. Local synthetic providers test failures, late
responses and model controls without downloading or starting a real model.

The full `ibus` gate runs four fresh private sessions for core lifecycle, core composition,
recovery and HTTP fallback, each limited to 120 seconds. The mutually exclusive
`SUZAKU_NATIVE_*_ONLY` options cover only their selected checks. `SUZAKU_NATIVE_CORE_PART` requires
`SUZAKU_NATIVE_CORE_ONLY=1` and selects `lifecycle` or `composition`. CI also runs offline-pack,
inline-preedit and control-I/O checks. The UI runner verifies real single-instance startup
and requires each named opt-in test. A missing test fails the run.

Keep private-session wrappers, deadlines, required-test lists and failure propagation.
Do not pass personal `DISPLAY`, `IBUS_ADDRESS`, configuration or active host directories
into these tests. Resolve environment permission failures within the isolated setup.

### Diagnose graphics initialization

```sh
SUZAKU_PANEL_SURFACE_DIAGNOSTICS=1 bash scripts/test-settings-chain-audit.sh
```

This flag enables detailed logs for one private run. Match bounded `Suzaku GPU init:` JSON
records from `start` to `success` or `failure` by process, initialization, stage and device-attempt
IDs. Surface creation, adapter selection and device requests have separate stages. The adapter
and backend appear before the request. If the optional `alpha-preference` transparency attempt
fails, the existing `selected-adapter` path still runs. The flag adds no software fallback.
By default, logs summarize failures. Names and drivers require the flag. Logs always exclude
input text and model configuration.

`Parent device is lost` alone cannot establish whole-GPU failure. Save the original exit status,
full log and matching kernel records. Avoid repeated stress runs after device loss.
`LIBGL_ALWAYS_SOFTWARE=1` cannot guarantee software Vulkan. For comparison, verify installed
Mesa Vulkan ICD/EGL vendor files, select them for that command only and check the logged adapter.
Keep hardware failures on record. Software results cannot establish hardware acceptance.

## Run application workflows

```sh
bash scripts/test-linux-apps.sh gtk3
bash scripts/test-linux-apps.sh candidates
bash scripts/test-linux-apps.sh latency
bash scripts/test-linux-apps.sh cloud-wait
bash scripts/test-linux-apps.sh panel-wait
bash scripts/test-linux-apps.sh assistant
bash scripts/test-linux-apps.sh assistant-mutter
bash scripts/test-linux-apps.sh bottom-layout
bash scripts/test-linux-apps.sh auto-layout
bash scripts/test-linux-apps.sh vocabulary
bash scripts/test-linux-apps.sh keyboard
bash scripts/test-linux-apps.sh lifecycle
bash scripts/test-linux-apps.sh qt5
bash scripts/test-linux-apps.sh qt6
```

Use only private displays. Run GTK3, candidate positioning and layout in both default and synchronous IBus modes. The `linux-apps` job also covers editor, browser, recovery, settings and data checks.

- [Latency](../history/2026-12/candidate-latency-0.11.7.md) measures edits through a settled frame. Set `SUZAKU_CANDIDATE_QA_BURST=1` for five letters or backspaces.
- [Cloud wait](../../scripts/fixtures/candidate_wait.py) checks consent, typing, deadlines, cancellation, local fallback and proxy use with a stalled loopback TLS handshake. Repeat with `SUZAKU_GTK3_QA_SYNC_MODE=1`.
  GTK3 replays [full drafts](../history/2026-12/cloud-adoption-0.11.8.md) and [long sentence endings](../history/2026-12/long-completion-0.11.9.md). Check page order, Japanese follow-up, stale replies after retyping in all three languages, undo, alternate selection and exact Enter text.
- [Panel wait](../../scripts/test-linux-panel-wait.py) counts loopback requests, holds replies during edits and checks keyboard and mouse input. Return from Settings, press Down and verify both folded sentence choices and undo. [Both workflows](../history/2026-12/panel-prediction-ownership-0.11.8.md) run without credentials.
- The optional [Assistant workflow](../../scripts/test-linux-assistant.py) checks rapid F6 returns, numbered choices, undo, one-time draft review and the text saved by GNOME Text Editor. Both variants need xprop and xwininfo. Use `assistant` with Xvfb and JWM or `assistant-mutter` with headless Mutter and Xwayland. The latter checks which window actually receives a click after moving or resizing the assistant. Repeat both with `SUZAKU_GTK3_QA_SYNC_MODE=1`. See the [desktop test record](../history/2026-12/assistant-window-handoff.md) for the scope of each run.
- `vocabulary` runs all six language partitions in separate 240-second sessions. The two `packs` partitions cover 14 of 25 catalog packs. Focused runs establish only the selected scope.

Personal desktops, physical keyboards and daily installations require separate acceptance.
Returning to chat alone cannot establish an input-method fault.

## Build and validate distribution packages

Use a fresh output directory for packages built from this source.

```sh
suzaku_package_output=$(mktemp -d /tmp/suzaku-package-check.XXXXXX)
bash scripts/package-linux.sh --output "$suzaku_package_output"
bash scripts/test-linux-package.sh "$suzaku_package_output"
bash scripts/test-linux-install.sh "$suzaku_package_output"
```

Packaging never installs or starts user services. Content checks run the new package's
diagnostics. Installation, upgrade and removal tests require Docker and a controlled Ubuntu
container. Dependencies may need network access. Personal directories and desktop sockets stay
unmounted. Inspect third-party downloads read-only first. Package tests execute code.
Publication requires the exact commit's remote CI, an accepted artifact and independent asset
verification as described in [Linux packaging and data management](../linux-packaging-data.md).

## Interpret acceptance results

- Synthetic HTTP tests cover transport and interaction. Report real model quality and latency separately, with the selected model and service.
- Windows and macOS desktop CI covers compilation. Native input, windows and installation still require platform tests.
- Keep earlier results in the [release records](../releases/README.md) and [history index](../history/README.md). Verify each new commit independently.
