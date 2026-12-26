# Contributing

English source · [简体中文参考](docs/zh-CN/CONTRIBUTING.md) · [Developer handbook](docs/development/README.md)

The public target is Linux/IBus on Ubuntu 24.04 amd64. For the Android
personal trials, start with [typing](android/typing.md) and [isolated tests](android/development.md).
For desktop changes, read the
[input rules](docs/ibus-candidates.md), [privacy boundaries](docs/privacy.md)
and [limitations](docs/known-limitations.md) before changing input behavior.
English and Simplified Chinese are the core input-quality targets; Japanese
Romaji/Kana support is expanding, not a full morphological analyzer.

## Build and test

Use Rust 1.95.0 and the committed lockfile. Install the native dependencies listed
in [CI](.github/workflows/ci.yml), then run from the repository root:

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features -- --test-threads=1
```

The [testing handbook](docs/development/testing.md) owns the complete dependency,
headless, private IBus/UI, real-application and packaging workflows. Keep shared-state
FFI tests single-threaded; on constrained machines also limit Cargo jobs and run heavy
commands serially. A missing dependency, OOM or timeout is a failed check, not a skip-to-pass.

Choose [regressions by owner](tests/README.md) and use the
[isolated Android workflow](android/development.md) for mobile changes.
Run the full required lanes for release acceptance. Retain original failures,
assertion strengths and deadlines.
A focused fixture or synthetic provider is not full-gate or real-model acceptance.
Never direct isolated tests at the user's active input session or unrelated windows.

## Changes and reports

- Preserve continuous drafts: Space, punctuation and numbered adoption must not submit.
- Retain source text until acknowledged. Reject stale targets and late results;
  do not replay uncertain writes, inject into private fields or clear a newer draft.
- Keep network/model work off input and UI threads, independent of model names.
- Add regressions using synthetic text. Include localization, focus and small-window cases for UI changes.
- Do not commit credentials, personal settings, real typing logs, model weights or generated packages.
- Report version, OS/session, application, language and exact keys. Use the
  [security policy](SECURITY.md) for vulnerabilities rather than public sensitive details.

## Vocabulary and packs

Vocabulary is ordered data, not decoder code. Use versioned
[lexicon resources](data/lexicons/README.md) and the
[platform-independent interface](src/lexicon.rs); do not hard-code word batches
into algorithms. Preserve historical order, ranking anchors and budgets.
See [lexicon maintenance](docs/development/lexicons.md) and the
[pack SDK](sdk/offline-packs/README.md). Embedded changes require rebuilding;
optional pack changes require normal host and panel restarts.

## Documentation and translations

Write current documentation in English first. Keep Chinese references separate
and link both directions; do not mix duplicate translated sections into one page.
Update the owning guide and [documentation manifest](docs/documentation.json),
not every overview. Preserve old fragments, release receipts and dated evidence.
The [documentation policy](docs/development/documentation.md) defines checks and ownership.

## Release cadence and published-history retention

Versions use `x.y.z`. The patch digit runs from 0 through 9 and the minor
number runs from 0 through 20. Carry into the next component when a range
ends. For example, `0.12.9` advances to `0.13.0` and `0.20.9` to `1.0.0`.
Increment platform build numbers independently. Preview builds from the
working tree keep the current source version and identify the variant separately.

A version bump, push or tag does not automatically require a GitHub Release.
Accumulate routine patches; publish milestones, meaningful reliability/security fixes
or explicitly requested packages. Every selected release still needs all eight exact-commit
CI gates, accepted package/source checks and clean installation/upgrade/removal validation.
Upload four verified assets to a draft, re-download and compare their actual bytes,
then publish as a Linux Alpha prerelease, not latest stable.

Keep the newest complete release, a rollback and representative or pinned older baselines.
Retirement requires an exact reviewed list, complete recoverable asset backup and explicit
authorization. Never move tags, erase documentation history or automate bulk retirement.
See the [release policy](docs/linux-packaging-data.md#release-policy).

## Keeping local disk use bounded

Development/test profiles omit debug symbols and disable incremental compilation.
Explicit debugging overrides are temporary. Preserve third-party caches, build headers,
source/provenance records and failure logs; do not treat personal data or models as build waste.

Local artifacts follow manual graduated retention: newest complete working sets,
previous-version representatives, then older/pinned compatibility samples.
Version/target/profile/features/source identity and actual bytes matter; filenames and
timestamps do not prove equivalence. Unknown provenance is retained.

`scripts/local-artifacts.py plan` only previews an explicit inventory. Before
`apply`, review the exact plan/hash, stop users of those artifacts and acknowledge inactivity.
Apply rechecks the full batch and locks Cargo profiles; it does not recursively delete directories.
Remote release retention is a separate policy.

For an explicitly chosen package-scoped cleanup, stop affected builds/processes and preview first:

```sh
cargo clean --locked --offline -p suzaku-map --profile dev --dry-run
cargo clean --locked --offline -p suzaku-map --profile release --dry-run
```

Inspect the preview before repeating without `--dry-run`. Never blanket-delete
`/tmp`, `target/`, global caches or personal data. Keep synthetic failure fixtures only
while investigating, then remove the exact inactive fixture.

The [archived contribution notes](docs/history/2026-12/contributing-before-english-default.md)
preserve the former detailed validation matrix and historical scopes, not current acceptance.
Contributions use MIT; preserve dependency notices and redistribution terms for external assets.
