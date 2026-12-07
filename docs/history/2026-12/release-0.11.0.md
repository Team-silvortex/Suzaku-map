# 0.11.0 source preparation and acceptance

Date: 2026-12-07. Source baseline:
`4d6ea2fa4b793f65e801eadca7b294ea405126b7`. The user authorized committing,
pushing and publishing a Linux representative prerelease only after exact-source
CI and package acceptance. No scheduled task is restored and no personal
installation, input service or private configuration is changed.
See the [release notes](../../releases/0.11.0.md) for product scope.

## Metadata and preserved data

Version/build **0.11.0/59** updates five authoritative files and eight values:
Cargo manifest/root lockfile version, Android version/build and both macOS
plist versions/builds. The previous commit title was 0.10.9, but its actual
metadata remained 0.10.8/58; this release synchronizes the metadata rather than
retroactively changing that commit or inventing a past package.

The 372 dependency packages and 371 registry checksums are unchanged. The four
lexicon files, 26 optional-pack files (25 JSON and README), and three SDK files
match the baseline byte-for-byte. Application changes are the previously
developed assistant, shared connection/admission boundaries and independent
configuration persistence, with their tests and English-first documentation.
Three previously tracked generated Python cache files are removed and ignored;
no source or historical evidence is removed with them.

## Verification

Release checks use Rust 1.95.0, locked offline dependencies, at most two compile
jobs and serial Rust tests. Individual commands retain their full output and
actual process exit status in `/tmp/suzaku-release-0.11.0.4ZcgF9/`; those temporary
logs are not a permanent artifact. Development results linked from the release
notes are not added to these release totals.

Completed checks so far:

- The auxiliary/surface recovery preflight passed both targets (2 tests).
- The 22 source, native-fixture and data-retention guard suites passed 312 tests;
  documentation tests passed 52, package-document tests 21 and tensor tests 34.
  The documentation structure, 300 package-audit links, 71-function/81-cell tensor,
  version/data comparison and formatting checks also passed.
- The current 0.11.0 CLI passed all 44 interoperability tests with the official
  LeseLang worker from commit `1122a926b1aa80973dc526dc17180d39ff1fa577` (worker
  SHA-256 `ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`).
  The private native `J` fixture independently passed all seven groups. Neither
  run connected a real model or the personal desktop session.
- The checksum-pinned Gitleaks 8.30.1 scan passed the existing 165-commit history
  and the staged change set. A final staged scan remains required before commit.
- ShellCheck was initially absent from `PATH`, so that launch did not run a
  check. The retained upstream 0.9.0 tool subsequently passed the exact CI script
  list. Its archive matches the locally recorded SHA-256 in the
  [previous preparation record](release-0.10.8.md#original-failures-and-repairs);
  this is not a new independent publisher-digest claim or a system installation.

The complete Rust run and independent UI/headless/lint gates are still in
progress. No complete-run total, remote CI result or installation-package
publication is asserted by this preparation record yet.

## Acceptance boundaries

The assistant's model checks use controlled synthetic services. They do not
establish real-model instruction quality, provider billing semantics, production
Silvortex login/inference or personal desktop acceptance. Dialogue and native
authority remain in memory; assistant settings are separate from IME/panel
backups. Private Linux windows are not Windows/macOS runtime acceptance or a
power-loss durability guarantee. Local results cannot replace the new commit's
eight remote gates or the accepted artifact's source and byte validation.

The prior baseline's CI was recovered separately: run `47135990809` first lacked
a macOS runner, then its one-day staging artifact had expired. Targeted macOS
and package/clean-install retries completed all eight checks on the unchanged
baseline. That success does not validate this 0.11.0 working tree.
