# Finding Suzaku guides by task and reader

26 December 2026 · [Documentation index](../../README.md) · [Maintenance policy](../../development/documentation.md)

This review started from [0.12.3 / build 72](../../releases/0.12.3.md) at
`e86b7bf4b7986e7532c371383406565eb0083e91`. It covered the guides, offline
documentation layouts and their checks. The [0.12.0 Linux Alpha](../../releases/0.12.0.md)
remains the public download. The Android guides describe personal source builds.

## What changed

The two home pages and their documentation indexes link directly to
[everyday use](../../users/README.md), [advanced use](../../advanced/README.md)
and [development](../../development/README.md). The first path starts with
a blank editor or Local practice. The second separates desktop prediction,
mobile source selection, chat consent and the Write workspace. The third
maps each surface to its owner and the tests that exercise it.

The [language index](../../languages.md) grew from 26 to 38 pairs.
The English and Chinese advanced guides are new. Eleven existing English pages
gained Chinese references, including all five Android guides. The index itself
is shared. The two portable English pack and SDK guides still travel with their
payloads and use the index for language switching.

The Chinese release list omitted [0.10.8](../../releases/0.10.8.md).
Both lists now point to all 64 version notes. The Chinese functional map
also stopped at F69 in its introductory text. Its feature table now covers
F01–F75 and distinguishes the phone's settings preview from desktop controls.

## Checks and initial failures

- The first documentation suite failed at `38 != 26`. The old assertion counted
  references. The new checks require a reference for every source except the
  shared index and compare the actual table rows with the declared pairs.
- A regression fixture reproduced the missing Chinese source release. The old
  checker also accepted the wrong relative path, an external URL with the same
  filename and a newly registered guide without a translation. The revised
  checks resolve local destinations from each index and reject all four cases.
- Following same-language Markdown links from either project home or either
  documentation index reached every paired guide within two links, without
  crossing through the language index. Tests also remove each of the 18 direct
  entry and return links in turn.
- All 572 existing heading IDs across 64 guide paths remained available.
  Nine collapsible sections retain 1,208 lines of earlier Chinese candidate,
  packaging and shortcut notes. The six frozen sources and their archive
  manifest remain byte-identical. The archive check reverses 846 link edits.
- Adding general navigation to the Chinese portable guides broke the tar and
  Debian payload checks. The catalog had 30 links where the contract allows
  25 payloads and one English-source link. The extra navigation now lives
  in the parent guides. The package assertions and payloads are unchanged.
- The [documentation checks](../../development/documentation.md#checks) inspect
  the checkout and staged tar and Debian documentation trees. This review
  involved no application installation, device trial or provider request.

## Source and evidence boundaries

The tensor includes the documentation checker and its tests in its source digest.
Only the snapshot metadata changes in this review. The previous snapshot used
`3ba900200d2ea1da5ddf73ec2277aaf1b3ae6db9` with a dirty tree and digest
`889a19a209805c558f959b0589354acb0d663b5002d4bb8dbb7e1efead047f8e`.

Previous snapshot note, retained verbatim

> 0.12.3 / build 72 source preparation on 3ba9002. See docs/history/2026-12/release-0.12.3.md for build checks and docs/history/2026-12/project-maintenance.md for the prior note, test grouping, panel transcript, key ownership and disposable Android runs. Maturity scores are unchanged. E-lese-keyboard-2026-12-26 and E-android-everyday-2026-12-26 describe earlier, separate trials.

The [0.12.3 source preparation](release-0.12.3.md) predates these edits.
[CI run 51925144397](https://github.com/Team-silvortex/Suzaku-map/actions/runs/51925144397)
for that source commit ended in failure. Six jobs passed. The
[macOS job](https://github.com/Team-silvortex/Suzaku-map/actions/runs/51925144397/job/160541354548)
was cancelled before a runner started any steps. The
[aggregate gate](https://github.com/Team-silvortex/Suzaku-map/actions/runs/51925144397/job/160551587766)
reported `desktop-check` as `abandoned` and skipped the accepted artifact upload.
There was no rerun. These local documentation changes were outside that run.
