# Mirexis

Mirexis is a Rust and Macroquad turn-based tactics game about a persistent frontier
colony caught between the Directorate, the Brood, and the Ascendants.

## Project status

Mirexis now has a Phase 1 first-hour candidate: an authored arrival, contextual city and
tactical teaching, two-operation progression, a meaningful preparation choice, visible
colony consequences, procedural audio, persistent settings, and recovery hardening. The
complete campaign foundation still extends through three late-game identity branches.

Phase 1 implementation and automated verification are complete, but the phase is not yet
accepted: five uncoached first-time playtests, including two touch-primary sessions, still
have to satisfy its exit criteria. See [docs/PLAYABLE_GAME_PHASE_1.md](docs/PLAYABLE_GAME_PHASE_1.md)
and [docs/PHASE_1_PLAYTEST_LOG.md](docs/PHASE_1_PLAYTEST_LOG.md).

## Screen decisions and viewport target

**Gameplay layout target: 1280x720.** Native startup requests a 1920x1080 window;
the existing Fullscreen setting is optional and stays off by default. Gameplay
uses a 1280x720 logical canvas (`src/ui.rs`) and is reviewed at that target in
native, browser, and embedded builds. The shared Settings page fills the window
and was checked at 1920x1080 and a compact viewport, but the rest of the game
does not claim compact-window support. On a 1920x1080 Windows display, window
decorations/work-area clamping produce a 1904x1022 client capture. Standard
verification captures use 1280x720; the shared Settings and existing tactical
utilities references may record the desktop dimensions noted in the audit.

| Screen | Current decision and dominant area | Advancing action and essential context | Deferred information and desktop layout |
| --- | --- | --- | --- |
| Title | Start or resume a colony; the survey team and launch choices dominate. | **NEW OPERATION** and **CONTINUE** follow one short premise; overwriting a colony still requires confirmation. | Mission story belongs in briefing; phase and faction detail belongs in play. Settings sits beside Continue. |
| Colony exploration | Where to walk and who or what to use next; a close follow camera keeps the walker centred in their neighbourhood. | Walk with WASD or a tap; tap a colonist or building to walk there and engage it. The colony fills the screen with no header or control bar: a small in-world tag (tap it or press E) names what is in reach, and urgent power and food warnings float top-left only while they apply. | Every colony operation lives at a person or place: Mara or the Command Centre open Operations, Status, Field Notes, and the Memorial; Barracks, Workshop, Infirmary, Research Annex, Commons, Relay, Salvage, Waystation, and Gene Lab offer their own work and upgrades. Build mode (Command Centre COLONY CONSTRUCTION, or B) steps back to a free overview. |
| Operations | Which mission or strategic choice to take; opened by talking to Mara Venn or using the Command Centre, mission comparison is the main area. | Select an offer and **BRIEF SELECTED MISSION**; the selected offer's rewards, rounds, food, and ready count sit under the offers. Pending events and branches get focused equal-choice views with held balances. | COLONY STATUS opens strategic detail. Walking away or CLOSE returns to the colony; preparation work lives at each building's station. |
| Roster | Which preparation to inspect and commit for one colonist; a Training, Techniques, Equipment, or Profile view is dominant. | Inspect first, then commit with XP, material cost, effects, replacement, and locks next to that action. Readiness, loadout, bonds, and scars head the page. | Available choices lead each grid and locked ones follow, dimmed with their prerequisite; biography, origin, relationships, and history live in Profile. |
| Gene Lab | Which mutation changes a selected colonist; the candidate comparison is dominant. | Inspect effects and biomass cost before Evolve; one irreversible warning sits above the Evolve buttons. | Lab status is one header line; evolved colonists show their chosen expression only. |
| Briefing | Whether to deploy this mission and squad; mission and selected squad dominate. | **DEPLOY SQUAD** sits with food against stores, formation, and known risks (threat, objective, hostiles, hazards, waves). | Enemy roles/ability and the selected loadout open from ENEMY INTEL and LOADOUT. |
| Tactical selection and targeting | Which unit, tile, or target to act on; battlefield is dominant, one status bar carries operation, round, objective, and selection. | **NEXT READY**, **END PHASE**, and the objective interaction share the action rail; forecasts sit beside the selected action. | Log, guide, and save utilities stay behind labelled access; the command drawer holds unit detail and abilities. Zoom, Focus Unit, and pan recover the squad. |
| Debrief | What happened to the returning squad and how to continue; result and squad consequences dominate. | **RETURN TO COLONY** follows one recovery summary and one squad consequence area. | Technique unlocks show on each colonist card; hovering a colonist inspects its permanent effect beside Return. |

Each normal state should have no more than three strong attention regions: its dominant
world or comparison, decision support, and the advancing action. Utilities remain quiet.

### Bar-free colony review (3 November 2026)

The colony header and bottom control strip are gone; the map is full screen. The
in-world TALK / USE tag is the only exploration control and the first-hour guide boxes
it. A MENU chip stays top-right for touch (Escape also opens it); Build mode moved to
the Command Centre and the B key. Reviewed `ui_colony`, `ui_colony_build`,
`ui_colony_station`, `ui_first_hour_header`, and `ui_first_hour_operations`.

### Walk-up colony review (3 November 2026)

The colony is played as the colonist: a close follow camera (2.1x) tracks the walker
and the header no longer opens Operations. Mara Venn and the Command Centre open the
Operations drawer; each building's station panel lists its work and upgrade route.
Reviewed `ui_colony`, `ui_colony_station`, `ui_first_hour_header`,
`ui_first_hour_operations`, and `ui_colony_build` at 1280x720; the first-hour guide
boxes USE, then MISSIONS & OPERATIONS, then BRIEF SELECTED MISSION.

### Operations review (23 September 2026)

The tutorial uses the same bounds as the visible Operations and briefing controls.
Reviewed `ui_first_hour_header`, `ui_first_hour_operations`, and the
since-retired Preparation drawer at 1280x720 in `docs/verification/`; also reviewed
Contact and the denser Escalation drawer.
The header and briefing outlines follow their controls, resources
have one home, and mission actions precede secondary management. The completed
research count stays hidden until there is a completed doctrine.

The published preview was exercised with browser pointer clicks: Operations,
Preparation & Records, Upgrades, return to Preparation, return to Operations,
and the selected mission briefing. Capture processes exited normally. This
checks visible click navigation at the supported 1280x720 desktop size.

### Colony exploration review (23 September 2026)

Exploration keeps the map dominant, with Talk only when a contact is in range.
Build mode keeps material costs and its confirmation instruction together with
an always-enabled Return to Explore control; leaving construction does not
require a nearby NPC. Dialogue hides Talk/Build controls. Blocking overlays hide
map hover/planning highlights and tutorial focus. Construction clearance appears
only while building. Campaign world art remains, with decorative phase/ending
slogans removed; visible zoom/recovery controls remain available.

Reviewed colony, Build, dialogue, and utilities captures at 1280×720 and
1024×768, plus the legacy overlay at normal size. Capture processes exited.
Build instructions no longer sit underneath the goal banner. Dialogue retains
its required Continue handoff and hides exploration actions. The compact build
labels and controls are still too small for minimum touch acceptance. Live
Chrome preview checks used pointer input on a measured 1200×675 CSS-pixel canvas:
Continue, Help/Return, and Menu/Return to Game worked. Physical touch, construction cancellation in
live play, and full overlay input exclusion remain unverified.

Completed first-hour guidance now collapses to a Help control in colony play,
including completed campaigns; Help still opens the guide and its restart/skip
controls. Operations omits the idle assault message and hides Treatment when
there are no injuries. Active assault warnings and injury treatment prerequisites
remain visible when relevant. Normal Build, Preparation, Contact, and Redoubt
ending captures were refreshed; compact Build and Preparation captures also
cover these removals. Injury-state and completed-guide touch acceptance remain
on the task list.

## What works now

- A title-to-city-to-operation-to-debrief loop with native and browser saves, including a
  visible first-hour route trace to the coordinator's speech marker.
- A first-operation tactical lesson that marks the next map target or command-rail control,
  requires the squad to enter a real cover tile and then presents a reachable opening firing
  lane and objective route, without blocking battlefield inspection. Guided attacks select a
  hostile first and expose the forecast card's visible ATTACK confirmation.
- The first-operation briefing focuses DEPLOY SQUAD when the selected squad is viable and
  recovers to the first selectable colonist row when squad selection is empty.
- The ability lesson recovers onto a colonist with a valid visible action and focuses that
  specific mutation, class, or field-item control.
- First-hour colony handoffs focus the visible Operations, briefing, equal-choice preparation,
  and required conversation CONTINUE controls so the campaign remains touch-completable between
  operations.
- A navigable 2.5D city with NPC interaction, construction, repairs, facilities,
  resources, research, recruitment, route-gated Waystation contacts, and faction pressure.
- A powered Commons with one shared meal per operation, turning squad preparation into
  persistent relationship progression with visible debrief and colony-story feedback.
- A powered Relay Mast with one risky route scan per operation: mission offers refresh,
  but the faction already watching hardest gains attention.
- A placeable powered Watchtower that becomes strong directional cover in colony-defense
  operations while remaining a physical obstacle when its grid goes dark.
- Level-2 Command Centre branches: Signal Cartography reveals a third mission route with
  clearer reinforcement intelligence, or Counterintelligence Cell reduces mission pressure.
- Level-2 Barracks branches: Simulation Hall lowers retraining and technique-trial thresholds,
  or Doctrine Yard unlocks Rally formation and training barricades in colony defence.
- Level-2 Infirmary branches: Trauma Ward shortens recovery, softens persistent scars, and adds
  a stabilization barricade, or Adaptation Clinic makes mutation complications safer and treatment cheaper.
- A level-2 Power Plant branch choice: Redundant Grid preserves damaged-plant supply, or
  Hot Core raises output while increasing the most visible faction's attention per operation.
- Level-2 Hydroponics branches: Community Kitchen improves food and Commons efficiency, or
  Culture Beds grows extra biomass for adaptation.
- Level-2 Workshop branches: Precision Bench lowers weapon and armour fabrication costs, or
  Drone Bay makes facility repairs cheaper.
- Level-2 Gene Lab branches: Stabilisation Wing suppresses evolution complications while
  online, or Evolution Chamber reduces mutation evolution biomass costs.
- Optional Research Annex: a powered physical evidence archive reduces doctrine research by
  five materials and becomes a visible colony-defence objective.
- Optional Salvage Yard: each successful operation leaves one recoverable object; sort it once
  per operation into materials, a one-use doctrine insight, or a free standard equipment prototype.
- Phase Five path choices establish one physical identity building: Redoubt Arsenal, Choir
  Garden, or Threshold Spire, each changing colony defence and preparation.
- Completed campaigns record a derived colony legacy dossier covering the chosen institution,
  people, trusted bonds, scars, mutation evolutions, engine relationship, faction pressure,
  and witnessed mercy.
- Completed campaigns prioritize a repeatable path-specific epilogue operation: clear inherited
  Directorate fire in the Redoubt, answer a new Brood chorus in the Commonwealth, or bring a
  stranded traveller home through the Threshold.
- Finale and epilogue operations carry the chosen engine relationship into combat: hardened
  Redoubt armour, Commonwealth regeneration, or Threshold movement guidance.
- Each finale has an engine-facing objective contract: defend the Redoubt Arsenal core,
  secure the Commonwealth chorus, or bind and clear the Threshold route.
- Victories in the continuing epilogue are recorded in the ending register and unlock a
  path-specific follow-up reflection from the identity contact.
- After campaign completion, each identity building offers one stewardship action per operation:
  fortify the Redoubt, answer the Commonwealth, or guide a Threshold return to reduce its linked
  faction's attention for a disclosed resource cost.
- Identity-building conversations react to damage and power failure, then remember the repair or
  restoration that brings the civic project back online.
- Before the finale, each identity building offers one preparation action per operation:
  drill the Redoubt, tune the Commonwealth, or calibrate the Threshold to reduce linked faction
  attention for a disclosed resource cost and unlock a named contact reflection.
- The identity contact returns a second, path-specific reflection after the final operation, then
  unlocks a third post-ending scene in the continuing colony.
- Contact, Adaptation, and Escalation each surface phase-specific colony field notes through
  named colonist voices and persistent acknowledgement.
- Adaptation and Escalation now carry recurring field notes through the defence, clinic,
  engineering, xenobiology, and active outsider voices.
- Each Contact protocol now carries a three-stage witness, contradiction, and aftermath thread
  through distinct colonist voices before Adaptation begins.
- Completed ending dossiers add an authored identity-contact voice that reflects the named
  survivor's readiness or recovery.
- Completed campaigns expose path-specific finale field notes for every starting colonist and
  the recruited route outsider, with Kira's navigator voice preserved in the ending register.
- Deterministic grid combat with action points, weighted movement, line of fire, cover,
  armour, hazards, statuses, objectives, enemy roles, reinforcements, and overwatch.
- Eight hybrid advanced classes with deterministic class actions, including Breacher lunge/
  breach pressure, Fortifier map-deployed bastions, Rescue Specialist extraction, and
  Chorus Warden hazard conversion.
- Persistent named colonists with classes, mutations, equipment, relationships, scars,
  origins, experience, injury, and recovery, including route-specific outsider arcs for
  Veya Orn's Directorate Exile and Sedge's Mireborn Adapted origin.
- The Waystation recruits Veya through Directorate Requisition or Sedge once Adaptation
  opens a route, and gives each outsider an origin-specific equipment action.
- An unchosen route contact remains visible as a Waystation guest, with a field note and
  a touch-safe recruitment handoff that leaves the contact outside the roster until chosen.
- Adaptation can recruit Sedge through the Waystation for biomass; their origin-specific
  MAP HAZARD action braces the courier while disrupting a hostile, and their three-beat
  arc records Brood attention, relationships, disagreements, and route legacies.
- XP-gated techniques for all seven base classes with one-slot loadouts,
  self/unit/tile targeting, deterministic effects, and save-safe phase use tracking.
- Authored and generated operations against three mechanically distinct factions.
- A complete prototype campaign-state path through Isolation, Contact, Adaptation,
  Escalation, and three Mirexis identity endings.
- Touch-visible controls for required actions, supplemented by mouse and keyboard.
- Persistent volume, mute, and reduced-motion settings with procedural event audio and ambience.
- Archived colony field notes remain available from Operations with speaker, title, and transcript context.
- The paginated Memorial Register keeps persistent scars, recovery records, lost objectives, and character legacies visible from Operations.
- Campaign-owned first-hour guidance with visible help, restart, skip, save migration, advance-control
  focus, and defeat-forward recovery.
- Deterministic capture scenes and tests for simulation, content, saves, and migrations.

## Documentation

| Document | Purpose |
|---|---|
| [MIREXIS.md](MIREXIS.md) | Creative vision and game design direction |
| [TECHNICAL_DESIGN.md](TECHNICAL_DESIGN.md) | Current architecture, ownership, and implementation contracts |
| [docs/PLAYABLE_GAME_PHASE_1.md](docs/PLAYABLE_GAME_PHASE_1.md) | Active roadmap from tech demo to playable first-hour build |
| [docs/FUTURE_CONTENT_AND_STORY.md](docs/FUTURE_CONTENT_AND_STORY.md) | Post-Phase-1 plans for story, peoples, classes, skills, buildings, and upgrades |
| [docs/PHASE_1_BEAT_SHEET.md](docs/PHASE_1_BEAT_SHEET.md) | Authored first-hour sequence, economy, speakers, and deferred systems |
| [docs/PHASE_1_HARDENING.md](docs/PHASE_1_HARDENING.md) | Automated reliability, accessibility, resize, and recovery evidence |
| [docs/PHASE_1_PLAYTEST_LOG.md](docs/PHASE_1_PLAYTEST_LOG.md) | Required human session evidence and issue triage |
| [docs/PHASE_1_ACCEPTANCE_MATRIX.md](docs/PHASE_1_ACCEPTANCE_MATRIX.md) | Requirement-by-requirement implementation evidence and remaining human gates |
| [docs/AUDIO_SOURCES.md](docs/AUDIO_SOURCES.md) | Audio palette provenance and future attribution requirements |
| [docs/UI_GRAPHICS_VISUAL_SPEC.md](docs/UI_GRAPHICS_VISUAL_SPEC.md) | Visual language and UI acceptance principles |
| [art_sources/README.md](art_sources/README.md) | Source-art and atlas preparation notes |
| [AGENTS.md](AGENTS.md) | Project workflow and validation rules |

`docs/verification/` contains generated visual-regression references and their capture
manifest. It is test evidence, not product-planning documentation.

## Build and validation

```powershell
cargo run
cargo test
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

The required end-to-end validation and packaging path is:

```powershell
.\publish.ps1
```

### Itch.io demo

The `demo` Cargo feature produces the browser storefront edition. It includes the
authored rescue and the next two campaign operations, preserves the colony interludes
and save flow between them, then ends on a dedicated demo-complete screen. The normal
build has no mission limit.

```powershell
cargo build --release --features demo --target wasm32-unknown-unknown --target-dir target-demo
.\publish-itch.ps1 -Channel html5 -DryRun
```

`publish-itch.ps1` builds the feature-gated WebGL module, packages it with the
shared, touch-safe itch launcher generated from `game_page.json`, and sends only that demo package to the
`html5-demo` itch.io channel. The standard Windows channel continues to use the full
build produced by `publish.ps1`.

### Itch.io browser console reports

Console messages mentioning `lib.min.js`, `mq_js_bundle.js`, or
`screen.orientation.lock()` come from a browser session, including a web game
launched on Windows. They are not diagnostics from the native `mirexis.exe`.

The shared itch launcher bundles runtime bridges locally, including JS utilities,
gamepads, storage, networking, and clipboard support. Optional bridges remain inert
until used. Macroquad also bundles its own optional `quad_net` plugin, so its
"not used in the rust code" informational message can still appear safely.

Mirexis and its bundled runtime do not call `screen.orientation.lock()`. An error
at `mirexis:1` about orientation belongs to the hosting page; it cannot be caught
from the game's separate iframe. The `monetization`, `xr`, and `allowfullscreen`
warnings likewise concern the host's iframe configuration. Do not suppress global
errors or replace browser APIs in the game to hide these messages.

For `ERR_BLOCKED_BY_CLIENT`, capture the blocked resource URL and retry with
extensions/content blocking disabled for the game page to determine whether a
required game asset was blocked. If play still fails, record whether this is the
browser demo or downloaded Windows executable, the last visible screen, and the
first game error with its complete stack trace. The messages above alone do not
identify a game crash.

Refresh deterministic visual references with:

```powershell
.\scripts\capture_ui.ps1
```

## Controls

All required actions have visible mouse/touch targets. Keyboard controls are optional
shortcuts.

- City: the camera follows your colonist. Tap terrain to walk, tap a colonist or
  building to walk there and talk to or use it, and use Build mode (a free overview)
  for construction. Missions start from Mara Venn or the Command Centre.
- Tactical camera: drag the field to pan, tap **-** / **+** to zoom, and tap
  **FOCUS UNIT** to return to the selected colonist without spending AP.
- Tactical missions: select a colonist, then use visible grid and command controls to
  move, attack, use techniques or equipment, complete objectives, and end the phase. During
  guided attacks, tap a hostile to inspect its forecast, then tap ATTACK in the forecast card.
- Colony and tactical screens: tap MENU for save, load, audio/readability, title, and
  delete-save controls; RETURN TO GAME closes the menu.
- `W` / `A` / `S` / `D`: city movement.
- `E`: talk to the colonist or use the building in reach.
- `B`: toggle colony Build mode (after the first hour); Escape leaves it, otherwise opens MENU.
- Arrow keys: tactical cursor.
- `Enter`: advance supported screens or end the player phase.
- `S` / `L`: save or load an in-progress battle.
- `Escape`: close the current overlay or step back.

## Data

Embedded content under `assets/data/` owns configuration, missions, tactical baselines,
characters, classes, mutations, equipment, campaign content, and the texture manifest.
`GameData::load()` validates identifiers and cross-references before play begins.
