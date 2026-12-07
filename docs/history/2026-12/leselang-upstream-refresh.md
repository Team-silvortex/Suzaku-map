# LeseLang upstream compatibility refresh

Recorded 2026-12-07 on Suzaku 0.11.0/build 59, based on
`d51ac13d30e2703ac7b969ee7f0946d203f13215`, with this adaptation uncommitted.
This is a source compatibility check, not a new Suzaku release or installation.
The [current guide](../../development/leselang-integration.md) owns usage.

## Exact upstream and build identity

The initial GitHub `main` query and independent clean checkout identified
[`a5807b3a3cb3567f8a9492da7bba47728a3e53fc`](https://github.com/Team-silvortex/leselang/commit/a5807b3a3cb3567f8a9492da7bba47728a3e53fc).
The final read-only query found one further upstream commit:
[`a7be15b66108fbfe9a6a914cec03f6fb213ae173`](https://github.com/Team-silvortex/leselang/commit/a7be15b66108fbfe9a6a914cec03f6fb213ae173).
The separate clean checkout, rebuilt worker and final 48-method interoperability
run were advanced to that exact commit. Both commit subjects are `0.3.1`, but
`project/version.json` still registers project 0.3.0
at `fb5e28cb3f29b3f9d8b5a685ce8966dcffe835f9`; the Rust packages and worker
`--version` also say 0.3.0. No tag or GitHub Release was returned by the version
queries. This record does not invent a registered 0.3.1 release from a commit
subject. It identifies the development checkout by its full SHA.

The separate official worker was built with locked, offline dependencies,
Rust 1.95.0, the upstream `lean` profile and two build jobs. Upstream continues
to pin Rust 1.98.0; this local build is not an upstream toolchain-policy change.
The build target was kept outside the upstream checkout, whose tracked and
untracked status remained clean. The final `a7be15b` executable SHA256 is
`8726aae0118e3e9db82981ff1b76387682b640e9a60c175f0028d2adab41b0bb`.
That digest identifies this local Linux build, not binaries rebuilt on other
hosts or with another compiler. Suzaku does not bundle or automatically select it.
The preliminary `a5807b3` build was
`01d7bcdd7cbc39a5067b332db39e15272270c32391c7b5f2748e3aa290234b33`;
its earlier passing run is not substituted for the final commit's acceptance.

The older worker remains the source-built executable from
`1122a926b1aa80973dc526dc17180d39ff1fa577`, SHA256
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.
No upstream or Suzaku dependency manifest or lockfile was changed.

## What changed and what did not

The new source retains scalar worker v4, transport v1, `lese.operations`, fixed
`main`, named-string task inputs and all six scalar encodings. Integers remain
canonical unsigned decimal strings through `u64::MAX`; signed values are not
an omitted Suzaku feature. Grants, revisions and successful effect accounting
retain their original admission checks.

The final `a5807b3` → `a7be15b` delta changes scalar-worker diagnostic wording
from "JavaScript" to "host" for explicit `lese.operations`; it leaves the
legacy profile's wording intact. The wire schema, limits and execution semantics
are unchanged. Suzaku already returns fixed error codes instead of these raw
diagnostics. The other changes concern the upstream JavaScript registered-GUI
consumer, which Suzaku does not import. No additional host-code change was
needed for that final delta.

The upstream `--describe-operations` addition addresses the capability-discovery
request in the earlier [consumer feedback](leselang-consumer-feedback.md).
Suzaku now exposes `leselang worker-check --worker ABSOLUTE_PATH` as an explicit
offline compatibility query. It validates the actual executable's response,
not the registered-object `--describe` catalog, and returns a host-owned summary.
The check neither authenticates the executable nor grants capabilities. The
existing `run` path does not acquire a mandatory preflight or silent fallback;
older explicitly selected workers can still run their verified contract.

The combined registry remains 28 operations, with distinct 25-operation subsets
for isolated and native targets. Each fits the current scalar worker capacity
of 32; embedding's default of 64 does not apply. Suzaku retains its own limit
of 64 effects although the worker advertises 256. No operations, model calls,
native attachment, system commits, shell access, or personal-data access were
added. The assistant still prepares typed single-operation proposals and does
not execute Lese scripts. Its native grants remain separate from model output.

The comparison also found a pre-existing boundary error: Suzaku counted only
the payload while upstream wire limits include LF. Start payloads are now at
most 131071 bytes, request payloads 65535 and outer received payloads 524287,
before their single terminating byte. Inner JSON and report-text bounds retain
their own byte definitions. Exact accepted boundaries and one-byte overruns
are covered without changing the declared limits.

## Retained failures and controls

The first real-worker run executed 47 methods, all assertions successful, but
returned exit 1 because the newly extended runner still required exactly 44.
The exact-count guard was corrected to 47 rather than removed. The complete
rerun passed 47 methods with actual exit 0. Adding the new discovery case then
required exactly 48; against the previously built CLI it produced one expected
failure for the missing command, with the other 47 methods passing.

For the LF regression, the five old production comparisons/read-budget lines
were temporarily restored while retaining the corrected boundary fixtures.
The restricted-environment transport run passed 21 and failed four: two real
overrun cases and two synthetic-helper process-inspection errors. The unchanged
transport suite in an environment able to inspect its own child processes
passed 23 and failed only the two expected boundary cases. The separate padded
request test also failed as expected: the old code accepted a 65536-byte
payload plus LF and published a result. The corrected comparisons were then
restored. No unrelated helper test, assertion, timeout or protocol budget was
relaxed to obtain those controls.

## Verification scope

The final upstream commit's capability-discovery integration target passed all
three tests with actual exit 0. Its scalar-operations unit group also passed
seven tests, with 26 unrelated tests filtered; this is not the upstream's full
suite. The current host's full official-worker gate requires
48 methods, preserving all original 44 and adding integer precision/bounds,
Boolean/none/Unicode results and explicit capability checking. Controlled
executables separately check malformed and duplicate fields, insufficient
limits, no inherited environment or start payload, extra output, EOF, exit
status and deadlines. An executable's own summary cannot prove those properties.

The independent all-feature affected-target run completed with actual exit 0:

| Target | Passed | Failed | Explicitly ignored | Filtered |
| --- | --- | --- | --- | --- |
| Library | 938 | 0 | 2 | 0 |
| Panel | 401 | 0 | 29 | 0 |
| CLI | 53 | 0 | 0 | 0 |
| Controlled worker fixtures | 15 | 0 | 0 | 0 |

That is 1,407 passes and 31 original explicit ignores across four selected
targets, not the whole-project suite. The ignored environment-specific UI
cases were not turned into successes. The run includes the corrected exact
frame boundaries, malformed discovery records and authority/late-result guards.

Separate headless runs also exited 0: the Lese library group passed 105 tests
(782 unrelated tests filtered), the complete CLI target passed 53 and the
controlled-worker target passed 15 (both with zero filtered or ignored tests).
These overlap the all-feature coverage and are not added to its pass count.

The rebuilt all-feature CLI passed all 48 official-worker methods against
the final `a7be15b` executable (actual exit 0, 8.872 seconds). The preliminary
`a5807b3` run also passed 48 but remains a separate checkpoint.
A separate old-worker run passed the same
47 non-discovery methods and explicitly verified that the old binary's new
discovery query fails rather than falling back to execution. Excluding that
one unavailable feature in the old-worker check does not alter the 48-method
new-worker gate or claim old discovery support.

The separately built native host passed all seven private real-IBus J/no-commit
protocol groups, with no desktop context or physical keys. This is not a
complete worker-to-native-script path; CLI scripts remain isolated.
Strict all-target/all-feature Clippy with `-D warnings` exited 0 (41.707 seconds).
Formatting, documentation/link checks, 52 documentation tests, 21 package-doc
tests, 34 functional-tensor tests and all 300 packaged audit links passed.
All existing maturity scores and evidence records remain unchanged.

Transient logs are under `/tmp/suzaku-leselang-update.juGU0l/`; this record
retains the source/build identity, failures and acceptance scope after those
temporary logs expire. No model service was called during verification.

These checks use synthetic text, explicit binaries and private test state.
They do not establish real-model quality, new GUI acceptance, physical keyboard
behavior, personal IBus installation, cross-platform runtime acceptance or new
remote CI/package publication. No recurring task or personal input-method
service/configuration is changed.
