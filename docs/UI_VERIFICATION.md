# UI verification — 23 September 2026

## Title simplification

The title uses one short premise, the survey team, New Operation/Continue, and a
separate Settings route. Mission briefing, faction names, phase status, and the
second slogan no longer repeat on the launch screen. Launch and Settings targets
are 56 logical pixels high (44.8 pixels at 0.8 scale).

Native captures: `ui_title.png`, `ui_title_controller.png`, and `ui_title_hover.png`
at 1280×720; `ui_title_1024.png` at 1024×768 with a 1024×576 letterboxed play area.
The premise and launch controls do not overlap or clip at either size. The survey
team remains the dominant illustration; launch choices sit directly after the
premise. Secondary portrait labels remain small at the compact target, which is
not yet an accepted minimum for the whole game.

Live native mouse checks at 1280×720: Settings opens from its relocated button,
Return restores the title, and New Operation shows Confirm New Colony when a save
exists. The confirmation was not accepted; the existing save was preserved.
Capture processes and the interactive game were verified to exit.

Browser, embedded, physical touch, and compact live-input checks remain outstanding;
these captures are not evidence of their acceptance. Formatting, all-target and
all-feature Clippy, the source-size gate, and the parameterless preview publisher
were used for this change. No gameplay rule changed.

The first preview publish succeeded. A subsequent publish after aligning the premise
font with the warmed atlas built both targets but failed copying the shared runtime
to the WSL preview path (macroquad-gamepads-0.1.js). Deployment needs a retry.
