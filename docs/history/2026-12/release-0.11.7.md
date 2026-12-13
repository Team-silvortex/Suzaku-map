# 0.11.7 source preparation — 2026-12-13

[0.11.7 / build 66](../../releases/0.11.7.md) follows
`dd98000a9b699f6b1f48cafc34dd3034b3ea75bf`. The representative Linux
download remains [0.11.0](../../releases/0.11.0.md).

## Development measurements

The [input and panel report](input-performance-0.11.6.md) records the
development snapshots before the version change. It covers local candidate
replay, session memory, first frames, window reuse, focus transfer and
provider changes. The same 419 candidate vectors matched across all three
languages and the Japanese pack fixture. A synthetic provider that ignored
cancellation reproduced six overlapping calls. After the fix, only the
first and last requests ran, one at a time.

The [LeseLang consumer report](leselang-consumer-feedback-2026-12-13.md)
describes the separate Assistant task limits on the 0.11.6-based tree.

## Checks on 0.11.7 / build 66

The CLI, Cargo manifest, lockfile, Android metadata and both macOS
property lists agreed on 0.11.7. Android and both macOS bundles use
build 66. Formatting and strict all-target Clippy passed. Clippy ran
with all features and again without default features.

One serial run with all features enabled covered the library, panel,
command-line tool and 46 integration targets. It passed 1,949 tests with
zero failures and 34 opt-in tests ignored. This was a selection of the
repository's tests. The full CI suite runs separately on GitHub.

Without default features, the library, command-line tool, macOS host
target and LeseLang worker suite passed 1,011 tests with two opt-in tests
ignored. This selection overlaps the feature-enabled tests.

Private Linux sessions passed 26 UI checks with software rendering, the
custom shortcut gate and the four native IBus partitions. The fallback
partition included 53 HTTP 503 cases and 53 timeouts. The static checks
covered native fixtures, workflow routing, documentation, the release
graph and the functional inventory.

## Source distribution

The working tree uses a local patch to fontdue 0.9.4 for on-demand glyph
preparation. Its [provenance and removal criteria](../../../vendor/fontdue/NOTICE-SUZAKU.md)
accompany the source and licenses. The upstream line endings of
`src/layout.rs` are preserved.

Temporary tar and Debian layouts used development binaries. The package
tests checked both sets of notices against all six source files, verified
checksums and launchers, and exercised the offline pack catalog and SDK.
ShellCheck passed on the updated package test. Both layouts were removed
after these local checks.

This source update has no release tag or published installation package.
Hardware GPU performance, physical keyboard behavior on a personal
desktop, live model latency and native Android and macOS runtime behavior
are outside this record.
