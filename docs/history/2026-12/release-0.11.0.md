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

Completed checks at the source-commit preparation snapshot:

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

At that snapshot, the complete Rust run and independent UI/headless/lint gates
were still in progress. It did not yet assert a complete-run total, remote CI
result or installation-package publication. The completed results below are a
later receipt, not a rewrite of that intermediate state.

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

## Completed release acceptance

The accepted source is `33ad5a878e80c85e6244f2a548a0f021b8a0e595`, epoch
1796612455. Source commit and push completed while the local full suite was
still running; the committed preparation record is therefore explicitly interim.
No production source was changed to obtain the later results. The final staged
Gitleaks scan also passed before commit.

| Independent local check | Completed result |
| --- | --- |
| Complete locked all-feature Rust run | Actual exit 0; 3,590 passed, 0 failed, 40 original explicit ignores, 334 unique top-level result groups including Doc-tests, zero filtered; 1,534.59 s |
| All-feature/all-target strict Clippy | Actual exit 0; 46.543 s |
| Private UI | Actual exit 0; 24 panel checks and one launch check; 108.46 s |
| Private native IBus | Actual exit 0; lifecycle, composition, recovery and fallback partitions; 154.748 s |
| Headless strict Clippy | Actual exit 0; 27.966 s |
| Complete selected headless command | Actual exit 0; 945 passed, 0 failed, two original ignores, four target groups, zero filtered; 70.086 s |
| Official Lese worker interoperability | Actual exit 0; 44 checks; 9.096 s |
| Private Lese native fixture | Actual exit 0; seven groups; 2.471 s |

These suites overlap and must not be summed. The first headless launch ran in
an environment that denied local TCP/Unix socket creation: actual exit 101,
775 passed, 110 failed and two ignored, with `Operation not permitted` bind
failures. Its log/receipt remain `headless.log` and `headless.json`. The entire
original command, not selected failures, then ran with private local connections
available as `headless-private`; source, assertions and time limits were unchanged.

The exact commit's [remote CI 47739472684](https://github.com/Team-silvortex/Suzaku-map/actions/runs/47739472684)
independently completed all eight required gates. Only its accepted artifact
16027200896 was downloaded. Local checks and the older baseline recovery were
not substituted for any remote gate.

### Package-validator correction

Initial package inspection rejected `unexpected tar payload location` after
the bounded security scan. The validator had omitted five compatibility guide
files deliberately emitted by this source's `scripts/package-docs.py`:
`README.md` (from `docs/linux-packaging-data.md`), `model-providers.md`,
`ibus-candidates.md`, `translation.md` and `interface-languages.md`.
An independent source/byte comparison confirmed those five transformed files
and every internal checksum before the harness was corrected.

The correction requires exactly those five root guides plus the manifest and
checksum document; no arbitrary Markdown files are allowed. Each guide must
be 0644 and match the accepted source after its reviewed link relocation.
Original path, member, duplicate, mode, size, manifest and byte checks remain.
Sixteen synthetic validator cases pass, including new extra/missing/changed
root-guide rejection and link/fence preservation. The unchanged four downloaded
assets then passed full inspection. No package was rebuilt, installed or executed.
The original validator hash was
`659cc1adbc9991fbb1af728b55a72c0c75d61a8d36e7e770cc085a2659fea6b2`;
the corrected validator hash is
`ce6b01ee75a81bf7ad818e9707a46f9eac20441ce1e1a8a8f30679b715c6400e`.
The initial rejection remains in `inspection-initial.json`.

### Publication and authorization

The existing CLI credential returned `403 Resource not accessible by personal
access token` when creating the release draft. A complete list confirmed that
no target draft was left behind. The user's previously designated exact
organization credential in the Login keyring was then used only in the release
child process environment, without printing/storing its value or replacing
existing Git, SSH or CLI authentication. It successfully created draft
471782210. The original 403 is not rewritten as first-attempt success.

Four assets were uploaded without overwriting existing assets, downloaded again
and compared by actual chunks, lengths and SHA-256. Explicit prerelease/non-latest
publication completed at `2026-12-07T03:43:22Z`. Final metadata and a second
post-publication download passed. Exact tag, artifact, asset identities and hashes
are owned by the [publication receipt](../../releases/0.11.0.md#publication-receipt-2026-12-07),
not duplicated into current guides. The temporary evidence directory is
`/tmp/suzaku-publish-0.11.0.TSQa87/`.

The follow-up documentation commit updates current English/Chinese download
entry points and records acceptance; it is not a new package source or tag target.
The personal installation, input-method service, user configuration and canceled
automation remain untouched. Real-model quality and production Silvortex
assistant integration remain outside this release's acceptance.
