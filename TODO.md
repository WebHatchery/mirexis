# Mirexis TODO

- [ ] **UI-01 — Define the supported viewport minimum.** Measure native, standalone browser, and embedded canvases at 1280×720, 1024×768, and touch sizes; set the accepted minimum and tap-target requirements in README.md.
- [ ] **UI-02 — Finish tactical actions.** Put objective interaction beside COMMAND, NEXT READY, and END PHASE; reduce duplicate drawer controls; touch-test preview, confirmation, cancellation, and menu actions without map input leaking through.
- [ ] **UI-03 — Validate the roster by touch.** Check Training, Techniques, and Equipment inspection and commit actions with recruited, advanced, locked, and long choices; fix any overlap or missed tap targets.
- [ ] **UI-04 — Complete Operations planning.** Make mission comparison and briefing the default decision, keep secondary management discoverable, and verify first return, three offers, shortages, research, events, and path branches.
- [ ] **UI-05 — Add tactical touch camera controls.** Show zoom and recenter-selected controls; verify framing, panning, map edges, elevation, drawer/forecast exclusion, resize, and both zoom limits.
- [ ] **UI-06 — Finish contextual guidance.** Retire completed teaching prose, keep HELP/restart/skip and required handoffs visible in dense and late-game states, and move observer metrics behind a separate disclosure.
- [ ] **UI-07 — Consolidate tactical state and feedback.** Give objective/round and selected-unit state one clear home; remove unearned placeholders and permanent event prose while preserving readable costs, readiness, and retrievable history.
- [ ] **UI-08 — Reflow compact layouts.** Rework narrow briefing and other dense comparisons before reducing text; check actual browser canvases, long labels, large values, display scaling, and roughly 44×44 CSS-pixel touch targets.
- [ ] **UI-09 — Simplify debrief consequences.** Use one recovery summary and one squad consequence area, group simultaneous technique unlocks, and verify victory, defeat, recruited-squad, injury, loss, reserve, and finale states.
- [ ] **UI-10 — Complete live UI acceptance.** Exercise touch overlay exclusion, camera recovery, construction cancellation, and dense inspectors at the declared sizes; refresh stable captures, record canvas and input details, run the UI_STYLE visual checks, and publish after changes.
- [ ] **UI-11 — Remove duplicate normal-play chrome.** Apply the title, colony,
  Operations, tactical, and debrief removals in the audit below. Recompose the
  freed area so the map, mission comparison, or consequence view grows rather
  than leaving dead space. Capture the same states at stable filenames.
- [ ] **UI-12 — Make contextual disclosure reliable.** Implement the roster,
  Gene Lab, briefing, modal, records, and utility dispositions below. Every
  deferred fact needs a labelled touch route, and every unavailable action
  needs a nearby reason when the player tries to choose it.
- [ ] **UI-13 — Audit dynamic visibility.** Check first-hour completion, no
  injury, no assault, no known hazard/wave, locked/advanced items, recruited
  colonists, pending decisions, and finished campaigns. Remove stale, empty,
  duplicate, and disabled placeholder elements in each state.
- [ ] **UI-14 — Verify the subtraction in play.** At normal and accepted minimum
  native/browser/embed sizes, check each screen's current decision, dominance,
  text/target size, map framing, touch inspection/commit/cancel, overlay input
  exclusion, return/recovery, and dense or urgent states. Record actual canvas
  sizes and touch results, update stable captures, then run the required publish
  validation after game changes.

## UI element audit — 23 September 2026

Basis: reviewed 48 representative `docs/verification/ui_*.png` captures across the
title, colony, Operations, modal decisions, roster, Gene Lab, briefing, tactical,
debrief, records, utilities, first-hour, and ending states. The 1024×768 native
captures are scaled 1280×720 scenes, not a compact reflow or a browser/touch
acceptance pass. Rendering paths in `src/title_scene_ui.rs`,
`src/colony_header_ui.rs`, `src/colony_ui/operations.rs`,
`src/first_hour_ui.rs`, `src/tactical_map_ui.rs`, and `src/ui_debrief.rs`
confirm the persistent elements below. "Remove" means remove from the normal
state; retain required facts at the action, on selection, or in a labelled
inspector. Check each change at the accepted viewport minimum and by touch.

### Title and colony world

| Element checked | Decision | Work |
| --- | --- | --- |
| Title mark, first survey team art, New/Continue, Settings | Keep | These establish identity and provide the required entry and recovery routes. |
| Title mission paragraph, faction-name strip, phase line, and second slogan | Remove or condense | Keep one short premise beside the launch action; put the operation story and phase status in the briefing and colony. Keep the demo limit only in demo builds. |
| Colony map, selected speech/building marker, contextual Talk/Build, Operations, Menu | Keep | These are the world and visible touch routes. Show Talk and Build only when each action is available; preserve a visible way to cancel Build. |
| Permanent five-resource header | Defer | Show only an urgent shortage/warning in exploration; show the relevant balance beside construction, repair, recruitment, and other spending actions. Operations must not repeat the full header. |
| First-hour goal banner and Help | Conditional | Show the current actionable step while guidance is active; dismiss completed teaching and keep a compact Help route. Hide the banner and underlying Talk control behind dialogue and other blocking modals. |
| Bottom "tap ground / drag / wheel / 100%" footer | Remove | Teach movement and camera controls once in contextual Help; keep visible touch zoom and recovery controls. The mouse-wheel instruction and zoom percentage should not consume the normal play edge. |
| Map labels, speech bubbles, danger and power markers | Keep when actionable | Show nearby or selected identities and urgent state. Avoid simultaneous duplicate labels for a selected facility or campaign consequence. |

### Operations and colony decisions

| Element checked | Decision | Work |
| --- | --- | --- |
| Mission offers, selected offer, threat/reward/food/readiness, Brief Selected Mission | Keep and promote | Make mission comparison the default Operations content, with the advance action and its constraints together. |
| Repeated Materials/Power/Food/Biomass/Alien Components rows | Remove | The colony header already shows them. Place only the resource relevant to the selected action beside its cost. |
| Field Notes, Memorial, Status, Roster, Treat, Upgrades, and other equal-weight launchers | Defer | Provide one quiet, labelled preparation/records route, then expose the relevant action or archive. Do not show a disabled Treat button when nobody is injured; retain treatment in the medical/roster context. |
| "No imminent assault" line and permanent phase-progress prose | Conditional | Show an assault warning when it changes the next mission decision. Put full faction and phase detail in Status. Remove stale first-hour goals after their stage ends, including on ending screens. |
| Pending event, recruitment, salvage, research, and path choices | Keep when pending | Give each an explicit focused choice with effects and cost. Avoid stacking multiple equally prominent launchers under the mission action. |
| Research doctrine cards and Facility Upgrade branch pairs | Keep in focused view | Keep effects, cost, timing, and Back. Remove generic instruction subtitles and duplicate cost/status labels; display one facility's pair at a time when several upgrades are ready. |
| Event/path choice portraits or cards, consequences, affordability, Back | Keep | These are the comparison. Replace repeated generic "CHOOSE CARRIER" buttons with the named outcome; show a blocking reason beside unavailable paths rather than a large inert button. |
| Open map controls visible behind a blocking decision modal | Hide | Render the underlying map as context without its active header/footers/buttons, or clearly suppress them until the modal closes. |

### Roster, Gene Lab, and briefing

| Element checked | Decision | Work |
| --- | --- | --- |
| Roster colonist list, selected portrait/name, class/level/XP/readiness, Training/Techniques/Equipment tabs, costs and commit actions | Keep | These support selection and comparison. Keep the current equipment and relevant material balance beside the action. |
| Permanent biography, founder/origin, full loadout line, and relationship explanation/empty block | Defer | Move history and relationship detail to a labelled profile/inspector; show bonds or scars in the decision area only when they affect the current preparation choice. |
| All locked advanced classes and locked equipment in the first roster view | Defer | Reveal available choices first; disclose future/locked choices with prerequisites in a separate visible view. Preserve touch inspection and the reason for each lock. |
| Gene Lab selected colonist, mutation, irreversible effects, complications, biomass cost, evolve/return | Keep | These are required for informed commitment. Check recruited and evolved colonists for correct portrait, mutation, and consequence copy. |
| Gene Lab repeated "ready" tags, Bio-scan/base-expression labels, generic permanent warning, and keyboard footer | Condense | Keep one clear irreversible warning beside the actual evolve choice; move mutation history and optional controls to inspection/Help. Keep a visible touch return route. |
| Briefing mission objective, selected squad, formation, threat, rewards, food cost, Deploy/Stand Down | Keep | These decide deployment. A selected colonist's relevant loadout and readiness must be inspectable by tap. |
| Briefing's duplicate "Mission Briefing" header, full repeated story text, empty "Hazards/Waves: none known" lines, and always-open detailed loadout | Remove or defer | Use a short mission purpose; disclose full intelligence and loadout on selection. Preserve known hazards, modifiers, eligibility, and costs near Deploy. |

### Tactical play and debrief

| Element checked | Decision | Work |
| --- | --- | --- |
| Battlefield, unit and objective markers, selected AP/vitals, round, concise objective, Command/Next Ready/End Phase, Log/Guide/Menu | Keep | These give the field one dominant area and visible touch actions. Add visible zoom and recenter-selected controls as UI-05 requires. |
| Permanent "MIREXIS" brand box, duplicated operation/objective/hostile counts, bottom mouse-wheel instruction and zoom percentage | Remove or condense | Keep one compact mission/objective home. Make the footer first-use Help content; preserve a visible Guide route and touch camera controls. |
| Command drawer's second objective block, both Close buttons, inert "Techniques // Learn in Barracks", Materials and Round Limit footer | Remove or defer | Keep one Close control, selected unit and actionable commands. Show round deadline only when urgent and technique unlocks in preparation. Do not use disabled action rows as permanent placeholders. |
| Enemy intent, action forecast, attack/target confirmation, AP cost, risk, cancel | Keep on selection | Keep prediction next to the target and block map clicks through the card. Inspect selected/expanded states at minimum size so they do not cover the target or advance controls. |
| Battle Log filters and event rows | Keep in Log | Remove the persistent "oldest/newest/review pauses commands" explanation after first use; preserve history access and a touch-visible return. |
| Debrief outcome, rewards, injuries/losses, changed squad state, Return to Colony | Keep | Show one recovery summary and one squad consequence area. Keep retrievable detail for permanent effects. |
| Debrief duplicate returned/hostile/salvage counts across prose, field record and portraits; "No squad incapacitations" filler; bottom "tap Return" footer | Remove or consolidate | Give each fact one home. Group simultaneous technique unlocks into one notice/inspectable list; keep notices inside the panel at 1024 and in finale/dense states. |

### Utilities, records, and help

| Element checked | Decision | Work |
| --- | --- | --- |
| Menu/Settings, Save, Load, volume/mute/reduced motion, Return to Game/Title | Keep in utilities | Keep these visible through a quiet menu route. Move Delete Save into save management and retain its explicit confirmation. |
| Utility subtitle "Return ... when ready" and Settings' permanent mute explanation | Remove | The controls and Help convey these facts; give the primary return action a clear label. |
| Field Notes entries/transcript and Memorial records/pagination | Keep in archives | Remove doubled archive/register headings and repeated entry counts/instruction lines; retain page position and Back. |
| First-hour Guide and Tactical Field Manual | Keep on request | Remove observer session metrics from player Help; place them behind a separate disclosure. Replace mouse-only teaching with visible touch controls and retire instructions already completed. |
| Legacy register and ending access | Keep as a requested record | Collapse generic rows with no consequence (for example zero scars/work) and repeated ending slogans; retain meaningful civic, people, bond, and engine outcomes. |
