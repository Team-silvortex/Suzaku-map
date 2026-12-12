# 0.11.6 source preparation — 2026-12-13

[0.11.6 / build 65](../../releases/0.11.6.md) follows
`c50a360844b88afe8fee2022faa110f28a97fb17`. The representative Linux
download remains [0.11.0](../../releases/0.11.0.md).

## Development checks before the version change

On the 0.11.5-based working tree, the four guardian themes showed the same
offline English draft in a private Linux display. The exercise covered
word selection, undo and restoring the draft from the floating button.
The README recording uses an isolated GTK editor and retains its original
build label. The theme screenshots show the newer artwork.

The native IBus suite passed its lifecycle, composition, recovery and
HTTP fallback checks. All 26 isolated UI tests passed with Mesa software
rendering. The checks do not establish discrete GPU behavior.

An initial registration check could not create a required local socket
in the restricted environment. The complete CLI, registration and asset
test selection passed with access to local test sockets. A temporary tar
and Debian layout check used development binaries to verify icons, launchers,
checksums and offline documentation without installing either package.

## Checks on 0.11.6 / build 65

The CLI reported 0.11.6. Cargo, the lockfile, Android and both macOS
bundles agreed on the source version. Android and macOS use build 65.
Formatting and strict Clippy across all targets passed with all features
enabled and again with default features disabled for Clippy.

One single-threaded Rust run covered the library, panel, CLI, Linux
registration, 17 UI integration suites and the guardian asset exporter.
Across these 22 targets, 1,634 tests passed, none failed and 32 were
explicitly ignored. This selection leaves the rest of the suite to CI.

The documentation, package layout, offline pack, release graph and
functional inventory checks passed. ShellCheck passed for both modified
Linux packaging scripts. The generated SVGs, Android drawable and compiled
macOS icon matched the checked-in artwork.

## Distribution

This source update has no release tag or binary delivery. The asset checks
cover the Android drawable and macOS icon files. Native Android and macOS
runtime behavior, live model calls and personal desktop upgrades are outside
this record.
