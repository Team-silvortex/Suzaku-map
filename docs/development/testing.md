# Build and test Suzaku

English source · [简体中文参考](../zh-CN/development/testing.md)

Run these commands from the repository root. Linux is the runtime acceptance platform
for native input and distribution packages. The standard development checks use private
sessions; they do not register a personal input method, switch desktop engines or require a model.

## Prepare the build environment

The [CI workflow](../../.github/workflows/ci.yml) pins Rust 1.95.0, Ubuntu 24.04 and the
committed `Cargo.lock`. A full Linux build needs a C compiler, `pkg-config`, IBus/GLib,
X11, xkbcommon and Wayland/EGL/Vulkan development libraries. Graphics and application
tests also need D-Bus, Xvfb, CJK fonts, Python GI, GTK, Qt and the workflow's test tools.
Use that dependency list as the authority; a dependency-related skip is not a pass.

```sh
cargo build --locked --all-features --bin panel --bin linux_ime_host --bin linux_ime_probe --bin suzaku_tool
```

For the offline CLI or shared library, rendering dependencies are optional:

```sh
cargo build --locked --no-default-features --bin suzaku_tool --bin macos_ime_host
```

On Linux, this `macos_ime_host` build checks the platform skeleton, not macOS native
linking or input. Development and test profiles disable debug information and incremental
caching to limit disk use. Add `-j 2` on constrained machines and avoid concurrent full
builds. `--offline` is suitable when all dependencies are cached; dependency downloads
and model execution are separate activities.

Keep generated Python bytecode out of commits (`__pycache__/` and `*.py[cod]`
are ignored); `python3 -B` avoids creating it during the checks below. Use the
[local disk policy](../../CONTRIBUTING.md#keeping-local-disk-use-bounded) for
artifact retention. A package-scoped Cargo clean is a separate, explicit cache
reset: preview it, check that affected builds/programs are inactive, preserve
needed executables, then rebuild. It is not version-aware release retirement.
Do not clear third-party caches, release backups, failure logs or personal data
to make a development build smaller.

Measure with `du -sh .git target/debug target/release` and `git count-objects -vH`.
Cargo links each integration target separately. Choose a [suite](../../tests/README.md)
and filter by module. Use the [four daily suites](lexicons.md#run-vocabulary-regressions)
for vocabulary. Preview cleanup before renaming targets, while Cargo can still
identify their old names. Measure again after rebuilding the same profiles.

## Run the Rust gates

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features -- --test-threads=1
```

The headless gate adds these checks without replacing the full-feature checks:

```sh
cargo clippy --locked --no-default-features --all-targets -- -D warnings
cargo test --locked --no-default-features --lib --bin suzaku_tool --bin macos_ime_host --test leselang_worker -- --test-threads=1
cargo build --locked --no-default-features --bin suzaku_tool --bin macos_ime_host
```

Keep the suite single-threaded because some FFI tests share process-wide state. Record
the original exit status, failures and explicit ignores. Partial retries do not constitute
one complete successful run. Run ignored native/UI tests through their isolated entry
points below; do not apply `--ignored` to the whole suite. Desktop acceptance uses the
full feature set. Smaller vocabulary checks are listed in [lexicon maintenance](lexicons.md).

## Check documentation and static guards

These checks validate CI structure, feature evidence, package contents and test fixtures
without starting a personal input method:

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
python3 -B scripts/check-package-audit-links.py .
python3 -B scripts/test-ast-guard.py
python3 -B scripts/run-ast-guard.py test-native-model-fixture.py
```

CI also runs language, keypad, shortcut, editor-observation and IBus payload-lifetime
guards. Follow the workflow for the full list and invoke AST tests through
`run-ast-guard.py` where specified; importing the module is not the test entry point.
Run ShellCheck for changed shell scripts; `bash -n` only checks syntax.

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

The complete `ibus` entry runs four fresh private sessions: core lifecycle, core
composition, recovery and HTTP fallback. Each session retains its 120-second limit.
Mutually exclusive `SUZAKU_NATIVE_*_ONLY` selections run focused checks, not the complete
gate. `SUZAKU_NATIVE_CORE_PART` requires `SUZAKU_NATIVE_CORE_ONLY=1` and selects
`lifecycle` or `composition`. CI additionally runs offline-pack, inline-preedit and
control-I/O scopes. The UI runner requires each named opt-in test and checks actual
single-instance startup; a missing test cannot become a successful zero-test run.

Keep private-session wrappers, deadlines, required-test lists and failure propagation.
Do not pass personal `DISPLAY`, `IBUS_ADDRESS`, configuration or active host directories
into these tests. Resolve environment permission failures within the isolated setup.

### Diagnose graphics initialization

Enable detailed logging for one private test run:

```sh
SUZAKU_PANEL_SURFACE_DIAGNOSTICS=1 bash scripts/test-settings-chain-audit.sh
```

Each `Suzaku GPU init:` line contains bounded JSON. Correlate process, initialization,
stage and device-attempt IDs across `start` and `success`/`failure`. Surface creation,
adapter selection and device requests have separate stages; the adapter/backend appears
before the request. `alpha-preference` is an optional transparency attempt; failure still
uses the existing `selected-adapter` path. The flag adds diagnostics, not a software fallback.
Default output contains failure summaries; detailed names and drivers require the flag.
Logs exclude input text and model configuration.

`Parent device is lost` alone does not identify a whole-GPU failure. Preserve the original
exit status, complete log and contemporaneous kernel records; avoid repeated stress runs
after device loss. `LIBGL_ALWAYS_SOFTWARE=1` does not guarantee software Vulkan. For a
software comparison, verify installed Mesa Vulkan ICD/EGL vendor files, select them only
for that command and confirm the actual adapter in the log. Keep hardware failures in
the record; software results do not establish hardware acceptance.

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

Use a fresh output directory for packages built from this source:

```sh
suzaku_package_output=$(mktemp -d /tmp/suzaku-package-check.XXXXXX)
bash scripts/package-linux.sh --output "$suzaku_package_output"
bash scripts/test-linux-package.sh "$suzaku_package_output"
bash scripts/test-linux-install.sh "$suzaku_package_output"
```

Packaging does not install or start user services. Content checks execute diagnostics
from the newly built package. Installation checks require Docker and test installation,
upgrade and removal in a controlled Ubuntu container; container dependencies may require
network access. Personal directories and desktop sockets are not mounted. Inspect
third-party downloads read-only first; executable package tests are not archive viewers.
Publication also requires the exact commit's remote CI, accepted artifact and independent
asset verification described in [Linux packaging and data management](../linux-packaging-data.md).

## Interpret acceptance results

- Synthetic HTTP tests cover transport and interaction. Report real model quality and latency separately, with the selected model and service.
- Windows and macOS desktop CI covers compilation. Native input, windows and installation still require platform tests.
- Keep earlier results in the [release records](../releases/) and [history index](../history/README.md). Verify each new commit independently.
