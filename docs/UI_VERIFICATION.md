# UI verification â€” 23 September 2026

## Title simplification

The title uses one short premise, the survey team, New Operation/Continue, and a
separate Settings route. Mission briefing, faction names, phase status, and the
second slogan no longer repeat on the launch screen. Launch and Settings targets
are 56 logical pixels high (44.8 pixels at 0.8 scale).

Native captures: `ui_title.png`, `ui_title_controller.png`, and `ui_title_hover.png`
at 1280Ã—720; `ui_title_1024.png` at 1024Ã—768 with a 1024Ã—576 letterboxed play area.
The premise and launch controls do not overlap or clip at either size. The survey
team remains the dominant illustration; launch choices sit directly after the
premise. Secondary portrait labels remain small at the compact target, which is
not yet an accepted minimum for the whole game.

Live native mouse checks at 1280Ã—720: Settings opens from its relocated button,
Return restores the title, and New Operation shows Confirm New Colony when a save
exists. The confirmation was not accepted; the existing save was preserved.
Capture processes and the interactive game were verified to exit.

Browser, embedded, physical touch, and compact live-input checks remain outstanding;
these captures are not evidence of their acceptance. Formatting, all-target and
all-feature Clippy, the source-size gate, and the parameterless preview publisher
were used for this change. No gameplay rule changed.

The first preview publish succeeded. A subsequent publish after aligning the premise
font with the warmed atlas built both targets but failed copying the shared runtime
to the WSL preview path (macroquad-gamepads-0.1.js). The final parameterless publish after the camera change succeeded, including
Windows/WebGL packaging and preview deployment.


## Tactical touch camera controls

The field has 56-pixel-high minus/plus buttons and Focus Unit beneath the guidance
area. Focus Unit follows the actual selected colonist rather than an inspected
tile, preserving zoom. The camera uses the existing toolkit-backed transform,
zoom limits, and world bounds. Guide now names the visible controls; the permanent
mouse-wheel/percentage footer is removed.

`ui_gameplay.png`, `ui_first_hour_tactical.png`, and `ui_action_preview.png` cover
normal play, guidance, and the open command drawer/attack forecast at 1280×720.
`ui_gameplay_1024.png` covers the 1024×768 target (1024×576 letterboxed play area).
The controls fit below guidance and outside drawer/forecast bounds at both sizes;
the battlefield remains dominant. The existing small action rail labels and dense
drawer still need the compact-layout work recorded in TODO.md.

Live native mouse checks at 1280×720 resumed the existing tactical save and exercised
plus, Focus Unit, and minus. Each changed the camera while preserving the selected
Ilya Reed, AP, and round. An automated drag attempt did not establish reliable
panning evidence; drag and touch acceptance remain open. No new operation was
started and no save was explicitly written. The interactive and capture processes
exited after review.

Validation was batched: formatting and all-target/all-feature Clippy passed;
38 existing camera, tactical-map, and source-size tests passed. The overlay
regression now includes camera-control exclusion, separation from drawer and
forecast cards, and the scaled control height. Existing broader regression suites
were preserved rather than reduced to an arbitrary case count. The final
parameterless publisher built Windows and WebGL and deployed the preview.

Browser/embed, physical touch, compact live input, repeated boundary drags,
forecast/drawer gesture transitions, resize, and dense late-game acceptance remain
outstanding. Native screenshots and pure geometry tests do not certify these.
