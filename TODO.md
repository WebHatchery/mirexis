# Mirexis TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Add settings recovery.** Show a persistent, actionable settings warning and allow a
  deliberate retry or reset after a load failure; report subsequent write failures as well.
- [ ] **P1 — Exercise native preference preservation.** Start with an isolated corrupt or
  unreadable slot, change settings, and confirm the original bytes remain intact through restart.
- [ ] **P1 — Verify browser settings read failures.** Use checked browser storage reads so a
  blocked localStorage read is distinguishable from a missing slot, then exercise recovery.

- [ ] **P1 — Verify the new tactical camera through actual input.** Exercise selection reveal, FOCUS
  UNIT, drag/pinch, reduced motion, and resize while targeting in `src/game/action_phase.rs` and the
  camera/input modules. Fix reproduced drift or stale picking during easing; keep selection and AP
  unchanged by camera actions.

- [ ] **P1 — Exercise the walk-up colony routes after the UI changes.** Use agent-driven local input
  to enter/leave every working station, open operations, prepare/deploy, return, and reload. Check
  guest versus recruited Waystation characters and modal cancellation; fix reproduced inaccessible
  prompts or action leakage.

- [ ] **P2 — Exercise rejected enemy command recovery.** Reproduce an execution rejection during an
  enemy phase and verify the diagnostic and deterministic fallback in a running game. Normal
  selection validates commands immediately before execution, so this path has not yet been exercised.

- [ ] **P2 — Finish migration of retained source-local suites.** Use the existing library to move
  data, save-integrity, and settled tactical algorithm coverage into `tests/`; remove obsolete
  experimental/UI assertions under the current policy.

- [ ] **P2 — Refresh developer documentation for the current implementation.** Reconcile the
  camera/colony evidence with `docs/PHASE_1_ACCEPTANCE_MATRIX.md` and README, remove obsolete
  alternate-target build commands, and keep outstanding engineering findings distinct from the
  separate participant-study record.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The recorded client output is 1904x1022. Check window borders and work-area clamping.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `shared_settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
