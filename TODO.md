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

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Tactical map** (`src/tactical_hud.rs`, `src/action_preview_ui.rs`, `src/tactical_map_ui/targeting_card.rs`, `src/enemy_intent_ui.rs`, `src/battle_log_ui.rs`).
  Drop repeated SELECTED headings and nested target plates. Keep AP, phase,
  objective, intent and projected effect by the active unit. Defer past rounds to
  the log. Check cover, hazard, reinforcement and hostile phase.

- [ ] **Colony** (`src/colony_map_ui.rs`, `src/colony_ui/focus.rs`, `src/colony_header_ui.rs`, `src/colony_decision_ui.rs`).
  The focus rail mixes status, doctrine and legacy. Remove idle section frames and
  open history on demand. Keep the settlement dominant with current incident,
  price and response in one drawer. Check first contact and convergence.

- [ ] **Operations and briefing** (`src/briefing_deployment_ui.rs`, `src/briefing_intel_ui.rs`, `src/briefing_loadout_ui.rs`, `src/colony_ui/operations.rs`).
  Replace equal intel and loadout blocks with one mission risk, deployed portraits
  and launch. Drop repeated dossier bars and expand equipment on selection. Check
  incomplete and bonded squads.

### P2

- [ ] **Roster and lab** (`src/roster_ui.rs`, `src/equipment_ui.rs`, `src/gene_lab_ui.rs`, `src/skill_ui.rs`, `src/colony_ui/recruitment.rs`).
  Remove repeated portrait surrounds and defer skill history. Keep one operative,
  eligibility, slot or gene change and cost together. Test advanced roster and
  blocked adaptation.

- [ ] **Research, salvage and upgrades** (`src/colony_ui/research.rs`, `src/colony_ui/salvage.rs`, `src/colony_ui/upgrades.rs`, `src/first_hour_investment_ui.rs`).
  Remove empty project plates and defer complete unlock lists. Show current
  investment, stock and outcome with commit. Check first investment and depleted
  salvage.

- [ ] **Debrief and memorial** (`src/ui_debrief.rs`, `src/memorial_ui.rs`, `src/field_return_ui.rs`, `src/field_notes_ui.rs`).
  Drop duplicate result ribbons and collapse field notes. Keep mission verdict,
  casualties, persistent consequences and return by the squad. Test failed
  operation and long memorial.

### P3

- [ ] **Title and guidance** (`src/title_scene_ui.rs`, `src/utility_menu_ui.rs`, `src/help_ui.rs`, `src/first_hour_ui.rs`).
  Preserve the character triptych. Remove extra utility frames and retire
  instruction strips after use. Keep continue and Help reachable. Test fresh
  campaign and reopening guidance.
