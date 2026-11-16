# Mirexis TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Preserve and report unreadable preferences.** `src/audio.rs::AudioSystem::new`
  currently converts every preference-load error to defaults. Distinguish first launch from
  corrupt/unreadable settings, surface a recoverable diagnostic, and avoid silently overwriting the
  original preferences.

- [ ] **P1 — Verify the new tactical camera through actual input.** Exercise selection reveal, FOCUS
  UNIT, drag/pinch, reduced motion, and resize while targeting in `src/game/action_phase.rs` and the
  camera/input modules. Fix reproduced drift or stale picking during easing; keep selection and AP
  unchanged by camera actions.

- [ ] **P1 — Exercise the walk-up colony routes after the UI changes.** Use agent-driven local input
  to enter/leave every working station, open operations, prepare/deploy, return, and reload. Check
  guest versus recruited Waystation characters and modal cancellation; fix reproduced inaccessible
  prompts or action leakage.

- [ ] **P2 — Make rejected enemy commands diagnosable.** `src/tactical_ai.rs` and
  `src/enemy_abilities.rs` discard execution errors. Capture command/unit context, stop repeating a
  rejected action within the phase, and preserve deterministic fallback behaviour.

- [ ] **P2 — Finish migration of retained source-local suites.** Use the existing library to move
  data, save-integrity, and settled tactical algorithm coverage into `tests/`; remove obsolete
  experimental/UI assertions under the current policy.

- [ ] **P2 — Refresh developer documentation for the current implementation.** Reconcile the
  camera/colony evidence with `docs/PHASE_1_ACCEPTANCE_MATRIX.md` and README, remove obsolete
  alternate-target build commands, and keep outstanding engineering findings distinct from the
  separate participant-study record.
