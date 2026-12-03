# English-default documentation migration

Date: 2026-12-03. Source baseline: `2b927fe4b8709524d4af3e01f110e0cab1b36167`,
0.10.7/build 57, with pre-existing uncommitted integration work. This is a
documentation migration, not a version, publication, installation or runtime acceptance.

## Maintained structure

The [documentation index](../../README.md) separates user tasks, development,
integration contracts, release receipts and historical evidence. English is the
maintained source language at the existing guide addresses; this does not change
the application's interface-language defaults.

The [manifest](../../documentation.json) declares 31 English sources and 26 Chinese
reference pairs. The [language index](../../languages.md) connects them. Chinese
references preserve pre-migration explanations and batch details rather than
claiming synchronized translations or new verification. Existing release notes,
audit evidence and functional tensor labels retain their original language.

Current guides distinguish local assistant proposals, registered cloud clients,
unfinished GUI/session wiring and actual published functionality. Source-only
integration work is not added to the 0.10.6 download contract. The representative
download and rollback remain 0.10.6 and 0.10.2 respectively.

## Preservation and packaging

The six frozen 2026-10 sources retain their hashes and 846 reversible link
relocations. The [former contribution guide](contributing-before-english-default.md)
preserves all 999 source lines from the baseline commit, changing only Markdown
destinations and adding its provenance notice. Its original SHA-256 is
`18feec1474874be41dc95d1f0cdc36687bbd3338c3d7e415c119476f572022ba`.

Language navigation, legacy fragments and incoming links to every canonical guide
are checked. Two portable English README files retain sibling-only links and use
the language index for Chinese navigation. New package builds include the language
tree and root Chinese entry. Only payload links in the two packaged Chinese pack/SDK
references are rebased to existing runtime resources; source backlinks and other
document bytes remain intact. Published packages are not rewritten.

## Static verification

Independent final checks exited 0:

| Check | Result |
| --- | --- |
| Documentation navigation and provenance | 17 bounded entries; 31 English sources; 26 reference pairs; frozen 6-source archive verified |
| Documentation regression tests | 52 passed |
| Package documentation tests, tar and Debian layouts | 21 passed |
| Offline-pack shipping/navigation tests | 11 passed |
| Functional tensor tests | 34 passed; counts and installed-slot distinction retained |
| CI release-graph static tests | 21 passed |
| Packaged audit-link check | 300 links resolved |
| Tensor source digest and whitespace checks | Passed; no maturity score changed |

The first checks exposed obsolete Chinese sentence parsers in two static guards,
one missing incoming source-map anchor, and broken packaged Chinese payload links.
The parsers now check the English facts with source-backed counts; the alias and
targeted package mapping have regressions. Existing assertions were not removed.

No application binaries, input sessions, model calls, network registration,
installation or remote CI ran for this migration. These static results do not
replace Rust, native UI/IBus, real login, model or package-installation acceptance.
Automated language declarations and headings also do not prove translation quality.
