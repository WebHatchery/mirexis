# Phase 1 Hardening Record

Status: automated and internal verification complete; external playtests pending

## Reliability paths

| Path | Evidence | Result |
|---|---|---|
| New game | Touch-visible **NEW OPERATION**, two-step replacement confirmation when a save exists, immediate autosave | pass |
| Continue | Browser refresh followed by **CONTINUE** restores the serialized city goal; finished tactical saves reopen the debrief with its reconstructed outcome and materialized mission context | pass |
| Tactical save/load | Existing persistence tests and **MENU** → **SAVE** / **LOAD** controls | pass |
| Victory and defeat | Deterministic outcome tests plus first-hour tests for both outcome values | pass |
| Recovery | Failure advances to debrief and city; Ilya's routed recovery conversation precedes preparation; contextual and Operations treatment actions share injury, biomass, and infirmary gates; emergency stores guarantee one 24-material preparation | pass |
| Tutorial restart/skip | Visible field-guide controls; both preserve the essential campaign goal | pass |
| Destructive save actions | **NEW OPERATION** becomes **CONFIRM NEW COLONY** and **DELETE SAVE** becomes **CONFIRM DELETE** before mutation | pass |
| Browser refresh | WebGL campaign autosave survived a page reload on 29 August 2026 | pass |
| Resize | Live WebGL city inspected at 1024×768, 1280×720, and 1440×900 with no console warning/error | pass |

## Shared settings and desktop resolution (12 December 2026)

- The default window request remains 1920x1080. Fullscreen remains an existing,
  opt-in preference; no resolution selector or new default was introduced.
- On this 1920x1080 Windows display, the work area is 1920x1032. The decorated
  window capture is 1904x1022 because the requested window cannot occupy more
  than the available work area without covering the taskbar. The fullscreen
  capture is 1920x1080. The 1280x720 compact request reports a 1280x720 client
  to the capture harness but emits a 1264x681 PNG on this host; the settings
  controls remain visible in the compact capture. These are host/capture
  measurements, not changes to the game's virtual-canvas dimensions.
- The game-drawn Accessibility modal is no longer registered as a separate
  Settings page. Title and colony/field utility Settings actions open the shared
  full-window page; common audio/display preferences and Mirexis's persisted
  Reduced motion choice are in one Apply/Cancel flow. The existing
  `audio_preferences` slot remains the source for Reduced motion, while common
  settings continue using the toolkit's settings storage.
- At fullscreen 1920x1080, all page controls and Apply/Cancel/Defaults remain
  inside the screen. At the compact capture, all rows and actions remain
  visible. Pointer bounds were reviewed against the toolkit's screen-space
  pointer hit testing; no live desktop clicks or settings changes were made.
- `docs/verification/ui_shared_settings.png` records the 1920x1080 fullscreen
  layout. Title and colony utility actions reach the shared page; the page leaves
  the current game state behind it intact. Live mission interaction was not
  performed in this pass.

## Accessibility and presentation audit

| Concern | Implemented response | Remaining observation target |
|---|---|---|
| Touch/click completion | Every required action has a labelled button, map target, speech marker, or direct tap gesture; first-hour advance goals focus BEGIN ARRIVAL and CONTINUE CAMPAIGN, briefing guidance focuses DEPLOY SQUAD or a selectable colonist row, guided attacks add a visible forecast-card ATTACK confirmation and a NEXT cue on the confirmation itself, objective guidance focuses SECURE OBJECTIVE once actionable, hostile replay guidance focuses SKIP REPLAY, the enemy-phase rail shows READY beside END PHASE, return goals focus RETURN TO COLONY, and required conversations focus CONTINUE after the correct speaker opens; skipped guidance suppresses focus cues; no keyboard-only first-hour action | Confirm in two human touch-primary sessions |
| Text scale | Reference screens now use stronger type in dialogue, debrief, briefing, Gene Lab, archive, Memorial, tactical descriptions, and focused Operations decisions; native 1024×768 captures expose remaining compact-layout limits | Measure the smallest browser canvas and reflow narrow briefing details before declaring a touch minimum |
| Contrast | Primary labels use brighter text on dark surfaces; redundant tiny drawer status and last-event lines have been removed | Observe low-quality displays and glare |
| Colour-independent meaning | Buttons and status text name state; target rings, icons, forecasts, and event prose do not rely on hue alone | Include colour-vision feedback in external sessions |
| Motion | Persistent **REDUCED MOTION** completes unit presentation immediately and suppresses hostile replay animation | Confirm the faster state changes remain comprehensible |
| Audio | Persistent 0–100% volume and mute; critical events retain text, markers, meters, and debrief state | Listen for fatigue and overlap in observed sessions |
| Overlay input safety | First-hour field guide, settings, Field Notes, Memorial Register, Facility Upgrades, Salvage Yard, tactical help, battle log, and hostile replay clear underlying release actions; reference overlays are mutually exclusive, blocking colony overlays suppress colony/tactical map gestures and drawer changes, pause movement, and preserve visible close paths; NEXT READY cancels stale tactical targeting before changing unit focus; first-hour guide actions preserve active tactical/debrief save context; new colony/deployment sessions clear replay, combat feedback, targeting, confirmation, overlays, audio cursors, and battle-history filters; save restore clears the same transient tactical/audio state | Repeat on touch-primary browsers |
| Playtest evidence | Campaign-persisted elapsed time, first-action milestones, operation durations/rounds, invalid commands, and field-guide opens are visible in the field guide | Observer still records exact input method and qualitative findings |

## Automated verification baseline

- The implementation checkpoint passed its automated reliability suite. Test
  counts and UI-label inventories are not acceptance targets. Future coverage
  follows `CODE_STANDARDS.md` §11: simple public-API tests of core calculations,
  state transitions, JSON loading, and useful regressions, owned by each crate's
  `tests/` directory, with a strong five-case target per major feature. UI and
  rendering generally use capture review and manual interaction checks.
- External asset-registry and Rust source-size gates pass.
- `publish.ps1` passes without parameters for Windows and WebGL and deploys to preview.
- The canonical set contains 111 audited 1280×720 scenes, including the settings, Field Notes, and paginated Memorial Register
  overlay and first-hour
  field guide, guided tactical lesson, second-operation tactical lesson, actionable
  ability lesson, first-return recovery handoff, promise consequence, and colony handoff;
  debrief goal/result layering, fielded-versus-reserve squad disclosure including recruited
  fielded colonists, recruited-roster list coverage, XP and automatic technique-learning
  disclosure,
  enemy-phase readiness and replay-skip transitions, forecast/first-hour layout changes,
  the wrapped escalation pressure modifier, and bounded threat-intelligence rows
  replace their affected images, plus touch-persistent roster equipment inspection.
  The three ending captures also open the Operations drawer so each path-specific identity
  card and bounded colony legacy register is visible without the obsolete colony
  plan line colliding with its lower rows in the canonical evidence.
- The 23 September 2026 UI pass added separate colony and tactical utility menus,
  placed NEXT READY and END PHASE together on the battlefield rail, and excluded
  rail taps from world commands. Normal native captures and provisional 1024×768
  native captures are inventoried; browser canvas measurements and live touch
  interaction remain open in `../todo.md`.
- A readability follow-up strengthened navigation and status typography, moved
  the hazard legend below the objective, and split drawer weapon details into
  bounded lines. Dense and selected tactical captures were reviewed at the
  reference size; colony, battlefield, and utility captures were also reviewed
  at the provisional 1024×768 native size.
- A further text review gave the built-in UI font a heavier rendering pass,
  brightened shared buttons, and enlarged title, settings, battle history, and
  Field Notes copy. The archive now shows five taller note rows per view so
  titles and speakers remain legible. The refreshed 111-scene capture set and
  three provisional 1024×768 captures passed the image audit, while formatting,
  tests, source-size checks, strict Clippy, and publishing passed on the same
  checkout. Dense roster layouts remain under review.
- The facility upgrade choices now use a full-width two-column modal with
  larger names, wrapped effects, visible costs, and full-card touch targets.
  The first-hour goal banner stays hidden while the modal is open. A dedicated
  provisional 1024×768 facility capture joins the visual evidence.
- Roster preparation now separates Training, Techniques, and Equipment into
  bounded views. Each choice opens a persistent inspection panel with its
  description, effects, current status, material or XP cost, and a separate
  commit action; equipment inspection names the item it replaces. The
  equipped and advanced choices remain inside the panel. Recruited, Ninth,
  injury, and relationship states were reviewed in reference captures, with
  training and equipment also captured at the provisional 1024×768 size.
  The refreshed evidence contains 113 unique reference captures and six
  provisional smaller-window captures; the capture audit passed.
- The same checkout passed formatting, the complete test suite and source-size
  gate, strict Clippy, and the capture audit. `publish.ps1` completed Windows and
  WebGL release builds, packaging, and local preview deployment. Project Roost
  publish tracking reported a refused connection to `127.0.0.1:80`; the
  publisher still reported completion.
- A further readability review moved research, events, faction paths, outsider
  choices, colony status, and ending records into full-size Operations views.
  Briefing guidance now sits above the mission panel, and its recovery, threat,
  and selected-loadout lines have stronger type. Dialogue, debrief, Gene Lab,
  Memorial, Field Notes, tactical objective copy, replay labels, and in-world
  building markers were enlarged or brightened. First-hour tactical guidance
  no longer covers a duplicate objective line. The canonical manifest now has
  116 scenes and 16 provisional native 1024×768 captures. Browser canvas sizing,
  live touch checks, and deeper compact-layout reflow remain in `../todo.md`.

## Honest boundary

This record does not substitute for the five required uncoached first-time playtests. It
records only deterministic, visual, and operator-run evidence. Human session results belong
in `PHASE_1_PLAYTEST_LOG.md`, including any assistance and the exact wording that caused it.
