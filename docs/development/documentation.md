# Documentation policy

English source · [简体中文参考](../zh-CN/development/documentation.md) · [Developer handbook](README.md)

Write the English source first. Give each task a single home and link to it from
the relevant guides. Chinese references help readers follow the same paths.

## Content ownership

| Content | Location |
| --- | --- |
| Overview, representative download and shortest start path | Root README |
| Three direct paths in each language | Project home and [documentation index](../README.md) |
| First sentence, switching and recovery | [Everyday use](../users/README.md) |
| Optional services, consent, customization and data | [Advanced use](../advanced/README.md) |
| Architecture, testing, formats and integration contracts | docs/development/ |
| Mobile workflows and isolated emulator checks | [Android guides](../../android/README.md) |
| Cargo integration targets and moved test files | [Test index](../../tests/README.md) |
| Functional relationships and maturity evidence | functional-network.md and functional-tensor.json |
| Version changes, migration and exact publication receipt | docs/releases/version.md |
| Dated investigations, failures and acceptance runs | docs/history/year-month/ |

Each fact has one owning page. Other entry points link to it.
Keep the entry pages within 120 lines. Put commands, data batches and audit results in their owning guides.

## English sources and translations

[The documentation manifest](../documentation.json) declares the English sources
and their Chinese counterparts. Default paths such as `docs/ibus-candidates.md`
stay stable; Chinese references live under `docs/zh-CN/`, with a root
`README.zh-CN.md` entry.

- Use English headings and explanatory prose in canonical pages. Keep original
  command names, API fields and language examples; do not translate protocol identifiers.
- Link each language pair in both directions. The two portable catalog/SDK README
  files use the [language index](../languages.md) instead, keeping runtime copies
  self-contained. Label Chinese migration references
  as references rather than claiming line-for-line parity or current acceptance.
- Update English when behavior changes, then update or flag affected translations.
  Translation work must not silently alter commands, limits, consent or failure semantics.
- Add a current guide and its reference to the manifest, [language index](../languages.md)
  and relevant reader guides. Only the shared language index has no separate translation.
- Existing release notes, audits and immutable snapshots retain their original
  language. New release notes and investigations should be authored in English.
  Preserve exact source identities, failures and verification boundaries.
- Functional tensor identifiers, evidence and legacy human labels remain stable.
  The English functional-network guide explains them; language cleanup does not raise scores.

Preserve older heading links and the original evidence inside any collapsed history.

## Editing and review

1. Decide whether the change is current behavior, a version change or a dated investigation.
2. Edit its owning page; update navigation only where necessary.
3. Verify commands, paths, limits and platform scope against the implementation.
4. Keep source preparation, local checks, exact remote CI and package acceptance distinct.
5. Publish download changes only after publication is actually verified.
6. Check English/Chinese links, old fragments, package copies and evidence paths.

The [English](../releases/README.md) and [Chinese](../zh-CN/releases/README.md) indexes must link every version note,
including source-only versions. List the primary and rollback download tags first, in that order.
Keep both project home pages and first-run guides aligned with those tags. The documentation check compares the download
links and install commands with the primary release's asset names. A source-only
version bump leaves them unchanged. Label any demo with its recording version.

Keep relative links and stable page addresses. Preserve aliases when a move
is necessary. Add missing guides outside `docs/` by exact path in
[`LINKED_GUIDES`](../../scripts/package-docs.py). The [package checks](../../scripts/test-package-docs.py)
follow Markdown links and headings in both layouts. Code links require the
source tree. Keep build output and local configuration out of the guides.
English and Chinese pack and SDK mirrors adjust only payload links. Retain
language navigation, original runtime READMEs and archived source bytes.

## Guardian artwork

Edit the shapes and colors in `src/ime/gpu/guardians.rs`. Check the small artwork
on both light and dark trays at 16, 22 and 32 px. Regenerate the SVGs and Android
drawables with `cargo run --locked --example guardian_assets -- --write`.
The Android theme picker and assistant use 24 dp emblems. The collapsed
keyboard and setup screen use the full guardian art.
Run `/usr/bin/python3 -B scripts/export-macos-icon.py` for the shared ICNS on
Linux with PyGObject, librsvg and Pycairo. Verify with `cargo test --locked --example guardian_assets`
and the same Python command with `--check` on the same renderer versions.

Capture all four panels at the same size using an offline sample draft. Keep the
recorded build label on older demos. Both READMEs and the offline documentation
package use the same checked-in files.

## Checks

Run these checks from the repository root.

```sh
python3 -B scripts/check-documentation.py
python3 -B scripts/test-documentation.py
python3 -B scripts/test-package-docs.py
python3 -B scripts/test-offline-pack-shipping.py
python3 -B scripts/check-package-audit-links.py .
python3 -B scripts/functional-tensor.py --check
python3 -B scripts/test-functional-tensor.py
```

The checker follows direct links from each home and index to all three reader guides,
then back to that language's index. Tests follow local links to each guide in the same language,
match each row of the bilingual index and check both release indexes. The archive check
verifies old fragments and reverses the archived link changes. Package tests cover both offline layouts. Test actual installations separately.

## Historical records

The [2026-10 archive](../history/2026-10/pre-reorganization/manifest.json)
records source commits, original/archive hashes and reversible link relocation.
It is immutable provenance. Add a new record for later reorganizations rather
than rewriting that manifest or turning historical results into current claims.
