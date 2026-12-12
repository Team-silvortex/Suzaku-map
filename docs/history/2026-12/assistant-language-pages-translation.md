# Assistant language changes, candidate pages and translation

Recorded 2026-12-12 on the working tree based on Suzaku 0.11.2, build 61,
`ebde9a2700605dc8b96a6ff7121dba33260b2f14`. This extends the earlier
[completion settings check](leselang-completion-settings.md). For the controls
and commands, see [Quick actions](../../assistant.md#quick-actions).

## What the user confirms

| Action | Confirmation and effect |
| --- | --- |
| Input language | Review the named language in Assistant. The host saves the setting, preserves the current editable spelling and rebuilds candidates. A status poll cannot acknowledge the request. |
| Candidate page | Return to the public target field and authorize once. One native selection moves to the first row of the adjacent six-item page. No adoption, wraparound or commit follows. |
| Translation | Review the target in Assistant. Only the separate Translate button in the panel binds the source and requests a translation. Applying a result is another explicit action. |

The traditional tray language control clears the current draft. The Linux
assistant uses a separate host request for the three canonical language IDs.
It never falls back to the old control. The host checks input ownership
before completing the save. Changing language invalidates old candidate
selections and undo history tied to the previous interpretation.

## Verification

- The [worker example](../../../examples/leselang/language-tools.lese) produced
  Japanese input, Portuguese output, revision 2, three effects and
  `persisted=false` with the pinned LeseLang worker. All 50 integration
  checks passed. The catalog contains 35 distinct operations, with 25 local,
  27 native and five settings operations. Local and native share 22.
  The assistant presents 31 operations including four settings actions.
- The private native queue test selected indices 6, 12, 6 and 0. It kept
  the seed intact and rejected stale revisions and out-of-bounds pages.
  Seven private IBus protocol groups passed. The Linux composition suite
  checked language changes with real host state, stale operations and exact
  draft retention. The old-host simulation rejected the unknown request.
- The private window test exercised group selection, proposal confirmation,
  failed and successful language receipts, and opening the French translation
  tool without a request. The translation fixture checked all eight targets.
  The quick-action tests covered eight interface languages at 420, 640 and
  960 pixels. The scoped Rust suite passed 1,621 tests with 32 explicit
  ignores. The separate Linux UI gate passed 26 tests.

The window test supplied synthetic settings receipts. The IBus test used an
isolated bus. No personal desktop session, physical keyboard, live model,
remote CI or release package is covered. Maturity scores remain unchanged.
