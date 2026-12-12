# 0.11.5 source preparation — 2026-12-12

[0.11.5 / build 64](../../releases/0.11.5.md) is based on
`fd856731fb43dcf8916f4de6509c81a0cb9a90df`. The representative Linux
download remains [0.11.0](../../releases/0.11.0.md).

## Reproduce the Linux CI failure

In [CI run 48968173707](https://github.com/Team-silvortex/Suzaku-map/actions/runs/48968173707/job/150612644646#step:28:1),
the focus case passed and the next English reset failed in
`check_language_shortcut_slow_io`. The remote assertion omitted the error
text. The aggregate job then rejected the failed Linux check.

The unmodified test initially passed locally. In a temporary copy of that
commit, delaying the settings worker by 120 ms after a canceled save removed
its staged file reproduced the failure at the next case, `private`. The
host reported that it was still saving settings. The file can disappear
before the worker releases its permit.

The private IBus tests now observe one blocked worker and require the
worker to exit, the file sync to finish and the staged file to disappear.
The next reset still gets one attempt. The production writer, deadlines
and original regression fingerprints are unchanged.

The same injected delay passed after the fix. The delay exists only in the
temporary experiment. On the 0.11.4 baseline with just the CI fix, the
normal isolated control run passed 91 cases. The development tree passed
all 91 cases in each of three fresh sessions before the version change.

## Window focus checks before the version change

An isolated window test reproduced Assistant preedit overwriting the
standalone draft. The regression now checks the draft, caret, delayed
composition events and candidates in a new external field. In a separate
Xvfb run, a simulated window manager answered the development panel's
activation requests. The panel draft progressed from `ac` to `abc` and
then `abdc` across two F6 round trips with the caret between letters.

These checks used synthetic input. They do not establish behavior on a
personal GNOME desktop, a physical keyboard or a live model.

## Source inventory

The Cargo manifest and lockfile, Android configuration and two macOS
property lists contain eight version edits. All 372 locked dependency
entries and 371 checksums match the parent. The 33 lexicon, offline pack
and SDK files also match it byte for byte.

The [functional tensor](../../functional-network.md) retains all 75
functions and 87 maturity vectors. Its 659 implementation and test paths
have SHA-256 `d92d27a289b406617fb86189aa4db107a2f97c43edb33a7237819a8e45a750d7`.
The recorded head and dirty flag describe the pre-commit tree.

## Local checks for build 64

Rust 1.95.0 used locked dependencies offline. Formatting and 420 checks
passed across the CI graph, private fixtures, documentation, assets and
functional inventory. An initial direct invocation of the folder test
refused to run outside its private session. With the workflow's private
D-Bus setup, the test passed all three folder actions.

The isolated IBus control run passed all 91 cases. The separate custom
shortcut run passed, including ten long English and Chinese workflows.
Strict Clippy passed for all targets with all features enabled and with
default features disabled. The library and panel targets passed 985 and
456 tests respectively, with 32 explicit ignores between them.

### Graphics initialization

The first Xvfb UI run exited with status 101. During the Assistant reopen
case, the twelfth window initialization returned Vulkan `Device(Lost)` on
the discrete NVIDIA adapter. The panel reported an unconfirmed operation
where the test expected the earlier cancellation message. The kernel logged
two Xid 32 entries for the same process in that second. The cause remains
unresolved. No further hardware stress run was attempted.

A separate full UI run selected the Mesa Vulkan driver for that command
only. The diagnostics identified llvmpipe on every device request. All 26
isolated tests passed, including the original Assistant assertion. None of
the 171 rendering samples reported missing glyphs. No assertion or timeout
changed between runs.

The results here describe completed local checks. Hardware recovery, full
release acceptance and a new binary distribution are outside this record.
