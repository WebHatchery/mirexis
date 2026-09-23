# Mirexis Final Capture Inventory

Generated: 2026-09-23
Capture root: `docs/verification`
Manifest: `scripts/capture_ui.ps1`

## Integrity summary

- 111 manifest scenes and 111 canonical root PNG files; no scene is stored in a capture subfolder.
- Canonical captures use the standard 1280 x 720 logical target; 4 supplemental native captures use a 1024 x 768 window.
- The harness overwrites each canonical `ui_<scene>.png` file in place.
- Tactical inspection covers default gameplay, movement routes, class targeting, valid shots, hazards, hostile intent, readable active effects, and the off-center zoom variant.
- Colony inspection covers the default settlement, construction placement, damage, repair, and power loss.
- `capture_audit.json` records automated size, duplicate, diagnostic-color, and visual-detail checks.
- The acceptance-document test fails if the manifest, screen matrix, and this inventory drift apart.
- The 1024 x 768 captures are provisional layout evidence, not an accepted minimum or touch test.

## Spatial acceptance evidence

- `ui_gameplay.png`: default tactical camera with a cropped 40 x 40 battlefield and readable elevation.
- `ui_variant.png`: off-center tactical camera with selection, objective, hazard, unit, and contextual overlays intact.
- `ui_movement_route.png` and `ui_valid_shot.png`: transformed route, target overlays, and the visible ATTACK confirmation remain aligned.
- `ui_class_target.png`: transformed unit targeting and contextual card remain aligned.
- `ui_intent.png`: inspected hostile intent names active status effects and the remaining phases beside the forecast.
- `ui_colony.png`: centered settlement with a visible first-hour coordinator route and undeveloped 20 x 20 frontier.
- `ui_colony_utilities.png` and `ui_tactical_utilities.png`: save, load, audio, title, deletion confirmation route, and return are grouped in a separate menu.
- `ui_settings.png`: persistent audio and readability controls show the current volume level, mute state, reduced-motion state, and return path.
- `ui_facility_upgrades.png` and `ui_facility_upgrades_1024.png`: level-two choices use full-card touch targets, readable descriptions, and visible costs at both review sizes.
- `ui_field_notes.png`: the Operations archive keeps chronological speaker, title, transcript, navigation, and return context visible.
- `ui_memorial.png`: the Operations register keeps persistent scars, recovery records, lost objectives, and character legacies visible with an explicit return path.
- `ui_memorial_page_two.png`: the paginated Operations register keeps older long-campaign entries reachable with an explicit PREVIOUS path.
- `ui_contact_event.png`: the active Contact aftermath event opens in the Operations drawer with its participants, carrier choices, and consequence summary visible.
- `ui_contact.png`, `ui_research.png`, `ui_adaptation.png`, `ui_escalation_response.png`, and `ui_mirexis_path.png`: progression references open the Operations drawer at the decision surface they represent, keeping dossier, every available doctrine, and path context visible.
- `ui_briefing.png`: first-operation deployment guidance focuses DEPLOY SQUAD while preserving the selectable roster rows.
- `ui_first_hour_tactical.png`: guided tactical lesson marks a legal move target without blocking the battlefield inspection.
- `ui_first_hour_ability.png`: guided ability lesson focuses a currently actionable mutation, class action, or field item.
- `ui_first_hour_enemy_phase.png`: enemy-phase guidance pairs the focused END PHASE control with READY, SPENT, and INCAP counts.
- `ui_second_operation_tactical.png`: the persisted transfer lesson keeps the active preparation, ApplyLearning hostile focus, and forecast prompt visible after deployment.
- `ui_first_hour_return.png`: the first-return recovery handoff routes the player to Ilya's highlighted speech marker before preparation.
- `ui_first_hour_dialogue.png`: required first-hour conversations focus the visible CONTINUE control after the target speaker opens.
- `ui_first_hour_promise.png`: the promise beat distinguishes a hardened outer route from a second-operation breach and focuses CONTINUE CAMPAIGN before continuation.
- `ui_first_hour_operations.png`: guided colony handoff keeps the next mission briefing distinct from the framed event decision card, with both carrier choices and the colony plan visible inside the open Operations drawer.
- `ui_adaptation_operation.png` and `ui_escalation_operation.png`: threat-intelligence rows stay inside the right briefing column, with repeated hostile roles collapsed and long labels fitted before the deployment controls.
- `ui_roster.png`, `ui_recruited_roster.png`, `ui_roster_info.png`, and `ui_advanced_roster.png`: the complete workshop equipment catalog stays inside the training panel and above the footer instruction line, with a persistent touch inspection reference.
- `ui_battle_log.png` and `ui_phase_replay.png`: attack history and hostile replay beats use readable display names, name HIT/MISS outcomes with immediate damage consequences, and the battle log distinguishes ability, recovery, status, objective, and cover events with matching counts on each filter.
- `ui_debrief.png`: the operation result keeps rewards and squad consequences visible while the notification stack names each automatic technique learned by a readable colonist name.
- `ui_finale_debrief.png`: the completed-campaign title, bounded legacy summary, operation result, and reward card remain separated and readable.
- `ui_redoubt_end.png`, `ui_commonwealth_end.png`, and `ui_threshold_end.png`: the identity ending card and bounded colony legacy register remain inside the open Operations drawer without the obsolete colony plan line colliding with the register.
- `ui_gene_lab.png` and `ui_recruited_gene_lab.png`: the mutation anatomy scan label remains visible above the separated irreversible evolution cards.
- `ui_combat_feedback.png`: hit, miss, critical, damage, recovery, objective, and cover callouts remain anchored to their affected field locations in separate readable plates above unit effects.
- `ui_construction.png`: placement blueprint and reserved resources remain visible at fixed building scale.

## Files

Supplemental native-window captures: `ui_colony_1024.png`, `ui_gameplay_1024.png`, and `ui_tactical_utilities_1024.png`. The uniform scale makes their small labels and hit targets unsuitable as proof of a supported minimum.

| # | Scene | File | Bytes | SHA-256 |
|---:|---|---|---:|---|
| 1 | title | `ui_title.png` | 469040 | `f21d236cfe6cc174e260e089f4088455f5eaa16dc63f57b31361e6209740242f` |
| 2 | title_controller | `ui_title_controller.png` | 473545 | `109a31102b77475cbc82fa67df2c32ced15029b6f643d662dfe40b3347cf19a4` |
| 3 | title_hover | `ui_title_hover.png` | 468894 | `0dd687fba973966da39b67cc88a6dc8b85b8a493a87ec712cd870f8b7b57fd1a` |
| 4 | colony | `ui_colony.png` | 886549 | `f271bcc1ad5c423206e9ffef159701056181b9af5f1d3c61bbdc5449fbaf7939` |
| 5 | colony_utilities | `ui_colony_utilities.png` | 267817 | `da382ed716aa17fb9860f39da346cfa1492af8bf0974cac6d81a381ac614b3c9` |
| 6 | facility_upgrades | `ui_facility_upgrades.png` | 297381 | `3ea6a1110a50596ed0e3b0056dca8b4da2af0791727b3fd9608575f970fa9110` |
| 7 | settings | `ui_settings.png` | 231901 | `119d10948cdf279b086637b4b0bee0294505da0dc48a2777311bd66cdaca5c57` |
| 8 | field_notes | `ui_field_notes.png` | 181585 | `a31bf887fdc8927257e9c2473074d07203adf2b05a25e7d8b2cf095c3a034edc` |
| 9 | memorial | `ui_memorial.png` | 186199 | `94697924f24425160ec65aa2bde010ad1aad3259f007633fc89b1ae7d249265a` |
| 10 | memorial_page_two | `ui_memorial_page_two.png` | 139740 | `67131af6700bd06399c14a0a667b922ad30b22faed74e7a010af2f750483ead6` |
| 11 | first_hour_dialogue | `ui_first_hour_dialogue.png` | 746747 | `0692b77996bf3682cfa75f8705e09560757d49110db966ebbfd6d090623d11c0` |
| 12 | contact | `ui_contact.png` | 977636 | `12944a34172ce79bc00a1a00722cdd9db2f29478c2478ddc1d1aa289ef29089d` |
| 13 | contact_gear | `ui_contact_gear.png` | 304048 | `168ea08c53b8b971b240774684fbcfbff49bad0b1834fa4c52d3accfb872a1c6` |
| 14 | contact_event | `ui_contact_event.png` | 975897 | `03e45569b92fd1b271a2b584d4c0fce20f67db6a7a32f6b7db1ce48fd8db3d94` |
| 15 | ninth_recruitment | `ui_ninth_recruitment.png` | 944343 | `3396aa9ce76e15c2aec10c0709797f31be96a98bdf6ebc70a020e58c4b3dc137` |
| 16 | adaptation | `ui_adaptation.png` | 936834 | `d9429fb2a2c6aa0a75e706a272a6e0101699545ab7330c89cc4a52e7444ef0a7` |
| 17 | gene_lab | `ui_gene_lab.png` | 190247 | `f2c5c47249c108491793ab40cd76c6328dcc1ab58f276e4896d5219793272116` |
| 18 | evolution | `ui_evolution.png` | 302810 | `0f2266ee067a6b52d0615dba883be5a17c36ba2c4d35b8120a3cb4f32fceb06f` |
| 19 | mara_evolution | `ui_mara_evolution.png` | 183072 | `5241012cfe78ff38f8413b42985726417b93cefd6939dce166c9afbcefd2c13b` |
| 20 | ilya_evolution | `ui_ilya_evolution.png` | 182862 | `ccaea953bd9c7b780dd32d20a973250856081e690f6dd901cc8327f15285252a` |
| 21 | sol_evolution | `ui_sol_evolution.png` | 177572 | `50d9056343f3d6fb753fd7471e8a7db84a8e44ad92cfff4afff5b1166f2d06fd` |
| 22 | nadi_evolution | `ui_nadi_evolution.png` | 188186 | `895ca1a97c02b384446b64ceb70073c34cd7074326621cfd7cdd6b3b5ff49933` |
| 23 | escalation | `ui_escalation.png` | 940633 | `95577ddb0a8122636ecc69f21bfa43434808d64e0cf4d63af78d85a7173fdf3a` |
| 24 | escalation_operation | `ui_escalation_operation.png` | 225488 | `c7923c65c903786f2256d522ea99a1495939bed2bb778a10836030e46b7d0029` |
| 25 | escalation_response | `ui_escalation_response.png` | 983155 | `5dd1b512b3ef3a067efb89fba9941247cf1d98825c2c8ca471510c2b2a113ac5` |
| 26 | mirexis | `ui_mirexis.png` | 986488 | `6f184f372d66b6aedfdb4529968ac26d20d824acc94bdf8e27848fbb77856574` |
| 27 | mirexis_path | `ui_mirexis_path.png` | 943036 | `49dd3482b64c0812d4678645cc4a809de29673f9c958e17da85c7e7f4993a078` |
| 28 | redoubt_end | `ui_redoubt_end.png` | 965783 | `c61ddc91fcac4bf53ae9f664ef7c982e9ccb5bfcc2739da535938b6f9870439e` |
| 29 | commonwealth_end | `ui_commonwealth_end.png` | 974358 | `5f5fb385f1cad4a201bb9e666786a3a35e60f645e2c94dffcf83e2269c72cf14` |
| 30 | threshold_end | `ui_threshold_end.png` | 975347 | `46f2be10eac6cdaf34e86cb6ca46ee06dc14b25192f240a463fe99610ddd0dd9` |
| 31 | finale_debrief | `ui_finale_debrief.png` | 202499 | `0f543a8c9517a1146021a14544a93fdb4018081384a958e98b86c353c212b8bb` |
| 32 | adaptation_operation | `ui_adaptation_operation.png` | 210503 | `70af75ceee848cdb09cdba79eb67120dbc965238206c753acb1c47eb981844f2` |
| 33 | glass_nerve | `ui_glass_nerve.png` | 1168689 | `6d05babdb5fcc9acbb51658c62213f3fb33c1ea6a17a788989414f62ae311889` |
| 34 | three_knives | `ui_three_knives.png` | 1176879 | `3146c9836fbf9200e4562ae76a93d47d256b71dc8a10da3e5415d9b9ed1f77a2` |
| 35 | reinforcement_warning | `ui_reinforcement_warning.png` | 1177143 | `e07eebc7ad00b38109f631f197e3c04191a10ff0031013cfa2fc4395e6fb7b25` |
| 36 | line_formation | `ui_line_formation.png` | 1168917 | `9cb4c5a2b3df9d6a99831bdab623c17cd68abc382f68d46c8fd4a3112c050f04` |
| 37 | thin_shelter | `ui_thin_shelter.png` | 1169478 | `079618722f5f25984fd7c720afd0438ab9afb5517eafc7a5e22592344670779a` |
| 38 | breakwater | `ui_breakwater.png` | 1164811 | `572aca0dbad556dde4a733bd50cee49d3af198ff11c87168dfbd97b184c9da9c` |
| 39 | false_heart | `ui_false_heart.png` | 1170004 | `3d95e38af8966190d1a95a410c1a5f331825bf195b3f58c62c62178d7a1c1a1d` |
| 40 | live_wire | `ui_live_wire.png` | 1175102 | `30e052d3f440e4aa7f690eac1495ddcdc0c35bf03715e968900e4ee59d00c3ce` |
| 41 | last_wall | `ui_last_wall.png` | 1168967 | `f8ad4e9a9d6a8c31ef9284e9019855486b5de8b8b3c01cbe03ef68250bf0b357` |
| 42 | root_choir | `ui_root_choir.png` | 1172102 | `94c10bf3e82a93d86fb13fdba454e46c8ca9a1845b83ac1d373231c728ad8b65` |
| 43 | door_of_light | `ui_door_of_light.png` | 1166842 | `21bd0cd04acdcc55d04f6899b13793f3096ca121be99d292844d372c1f4d4aaa` |
| 44 | damage | `ui_damage.png` | 892850 | `00000e0992709bf3aae09816d9588bbb0186520ea27287fd1e5b05e6306c8ab7` |
| 45 | repair | `ui_repair.png` | 899807 | `d8e08e48991f36a48da5e40ff1e9d33f01c844c5d4dd658e22bc3812dc8c18e9` |
| 46 | power | `ui_power.png` | 891111 | `5f5d51806bade22055d082e8e8822ab47049e78648e48f5e142d4cec79a39e63` |
| 47 | construction | `ui_construction.png` | 892993 | `4f829f19a0317666f9c1a98a34d57b68edc49bbc7def0596792c628f2abb8227` |
| 48 | research | `ui_research.png` | 960992 | `417b41b813a318180353f89d89a8ffe133071341ba143da8c7968c0504ff818c` |
| 49 | roster | `ui_roster.png` | 303055 | `e81442faca0767b307c252c8d4e651fbbb8277af9573190d8d654246cd7641fe` |
| 50 | recruited_roster | `ui_recruited_roster.png` | 338268 | `f48c87912e97a8ee011d979fc3d1fcc7f5e482dc27011c819e450d3b6865647b` |
| 51 | ninth_roster | `ui_ninth_roster.png` | 335888 | `6e8f90b07c55dac1aaf80ca6678fc400296ecd43d603747ebe82f3a0888e6343` |
| 52 | roster_info | `ui_roster_info.png` | 347594 | `cb5b361d0f4f5c585aa592d5d4af0a07a3676366ae2d9bd0c12bf87e8c1abfb9` |
| 53 | recruited_gene_lab | `ui_recruited_gene_lab.png` | 218821 | `835711cd8b5251ab4288278ecac5ab8464642355b7d30521bd2d72e8ed8c490c` |
| 54 | advanced_roster | `ui_advanced_roster.png` | 297480 | `0a12712a73e8c3a43eee10338940e905b0040107f9903af99dea9da7ce77a909` |
| 55 | relationships | `ui_relationships.png` | 304918 | `ac9aedb5844b72b88021e7ab3757bd011ffdeeeddec41ed7e3e11d093f137dd6` |
| 56 | trauma | `ui_trauma.png` | 307071 | `807b0992986988c366abd1ce9472f498fa708710b6b4ebff14de87a26e5ab840` |
| 57 | bonded_briefing | `ui_bonded_briefing.png` | 221507 | `a35a2fd195044dc3562d7717b0e7ee216f500312f3d40fdbf4bdcd29caf3cfe4` |
| 58 | legacy | `ui_legacy.png` | 306338 | `c911af9784bd5955c155b14cc4c83941a802db11db2348377c81237edcf06806` |
| 59 | briefing | `ui_briefing.png` | 230108 | `e3f949c160b1f9a765ab82b4bcafffc5deef1f29ed9cf18083d6ad7974ceb42c` |
| 60 | recruited_briefing | `ui_recruited_briefing.png` | 239347 | `6f83e49995bd31c77e894228a3a6d519b116d8def398e16e7453f0639eebefa6` |
| 61 | threat_briefing | `ui_threat_briefing.png` | 210394 | `1b2c3a26381a275ce1eccd15f0967e1247799273e19e5cb4ab3a2d1522167919` |
| 62 | loadout_briefing | `ui_loadout_briefing.png` | 219371 | `d997b25ac62bd8b7837fcb39cb257cce794d09f9b2bfcea82742612621cb1055` |
| 63 | pressure | `ui_pressure.png` | 224650 | `425e96afa763312df37de080ebd7774c871b923e37c64e188c2a49f97a676e12` |
| 64 | gameplay | `ui_gameplay.png` | 1637446 | `c6bf8ccfa1769e9a08cf2065d9163945081a46c057349c220b03f3a84b6fdb24` |
| 65 | tactical_utilities | `ui_tactical_utilities.png` | 699100 | `75e0bf5d459b5022a2ed3cb46c763fc91bff67239c06b196e7edc3b040434cad` |
| 66 | first_hour_tactical | `ui_first_hour_tactical.png` | 1644823 | `f7a5f38c8774e42073ad952e33daecc4422f8a7b7964dff063ef113cd4fe3118` |
| 67 | first_hour_attack | `ui_first_hour_attack.png` | 1611690 | `47b8189e190c8655e1352e656226f350e424a284a72fa9792ab6647c010a2a97` |
| 68 | first_hour_enemy_phase | `ui_first_hour_enemy_phase.png` | 1652597 | `85e4d3e9ca1fe6419e73e98c0566221fff35a5e36d22470e4c1e683a141401d9` |
| 69 | first_hour_objective | `ui_first_hour_objective.png` | 1589110 | `cbb450cb517b056785f3b59ee5aa71474543839604809d9987ad411e04f21560` |
| 70 | first_hour_replay | `ui_first_hour_replay.png` | 1567120 | `af2f9832e8f77d2cd1542fd7f97b050ac1558d1c51dab99bffcd6c41e409978d` |
| 71 | first_hour_ability | `ui_first_hour_ability.png` | 1179175 | `8c6c640a2f31a7b4f4513df164130532c962177c6ce92f72e3596b8a80e8ae5d` |
| 72 | second_operation_tactical | `ui_second_operation_tactical.png` | 1616843 | `17237a3b4167dfc169bd64e8e876d837728ec616d314fbcb125789e5167647e8` |
| 73 | overwatch | `ui_overwatch.png` | 1171193 | `3badb7a92af44f1f17b04c3433d79ea81c90932a544a8250c1ea1516b74f96b4` |
| 74 | brood_ability | `ui_brood_ability.png` | 1177473 | `308fcdb5418b848c1cabb2d343136f3db874f0fc82b2c20830f05107dc1981d4` |
| 75 | directorate_ability | `ui_directorate_ability.png` | 1184999 | `c49471cbeb50651598e5c00920c98e67dbf2dfac8f281d9995f42e1ce915c255` |
| 76 | ascendant_ability | `ui_ascendant_ability.png` | 1181487 | `83cff5b150cf32e114ab1d2369636f8f145fd1a3d63a98d189150aaf5f87147a` |
| 77 | hazard | `ui_hazard.png` | 1185888 | `4ac09034a5143c234893432914ce3823c5004af9f7f8705b1b8f167652495cd0` |
| 78 | intent | `ui_intent.png` | 1769150 | `d08381a2364dd2744e08e9c5d866be4fbbb31a340bbc7b2c8735431725a8e60e` |
| 79 | action_preview | `ui_action_preview.png` | 1151542 | `a574295308857275cd6fe3b077a29f49e9d7478eacb647c161a71a0909624a34` |
| 80 | movement_route | `ui_movement_route.png` | 1627922 | `91c549bcaf07599219067c17b31851c670283428b71060e23286031dcc1f6a95` |
| 81 | cover_edges | `ui_cover_edges.png` | 1637377 | `0e689a7f095cf6b53d4aec742b3c72abed9f4974fbf221479e4fbe02f767f571` |
| 82 | invalid_command | `ui_invalid_command.png` | 1630639 | `cc04ab2bd52c391b94ed9bb9b077fe12decdd7093bd8c2965ad68b257bfb1b0c` |
| 83 | valid_shot | `ui_valid_shot.png` | 1602566 | `9a871cb4339c5770089f9e18d53ef0977927fdf21b6478b28b811cfa5a30b9d5` |
| 84 | threat_range | `ui_threat_range.png` | 1632658 | `c5a8c5f904ee671417f769142c0fa7c50e9838148d55d91f470ffa5eb1b0e239` |
| 85 | danger_reach | `ui_danger_reach.png` | 1630000 | `8f6315b45496a50ed57f5a07b3c57ed7d541a1edb7319a026854f37928d37ede` |
| 86 | help | `ui_help.png` | 575774 | `a51adc60c5a238ca954644860851094781b39de5192439ce5764aa6ed079d138` |
| 87 | first_hour_guide | `ui_first_hour_guide.png` | 232667 | `37984ee3d3d09497d65fbccc91cfa0b56bd1c929efb1880f730856bbdf579a4b` |
| 88 | first_hour_return | `ui_first_hour_return.png` | 886613 | `63350a13ffc015ed0519f2ae135d76cf31f8266f793c51fdbebf18d947d06bf5` |
| 89 | first_hour_promise | `ui_first_hour_promise.png` | 891382 | `8336a59ced66d90ef91c5fa2011dff935adae896f05517e68590f6658573e808` |
| 90 | first_hour_operations | `ui_first_hour_operations.png` | 971611 | `8d5653d0a5e0d3760f1c11493fb20a68322774088d45fb0ba0d49361092c3b6b` |
| 91 | battle_log | `ui_battle_log.png` | 707292 | `261b2a693ae045438e70a363aa07dac0b82f3fceb941bf5a5e1b4745209c6b9b` |
| 92 | combat_feedback | `ui_combat_feedback.png` | 1636418 | `e2136f6f2867a3d5578850f13ec928dfe226fa1d36e53ac2607c39a0d0205b0c` |
| 93 | phase_replay | `ui_phase_replay.png` | 1555759 | `4ccae7f6619f71ce08eb80625c0e263a19c58f5d6e540fa554d31eaeb9081557` |
| 94 | end_phase_guard | `ui_end_phase_guard.png` | 1637432 | `4bce5fb8b59ceb251f4c10f11f3bf5642d96e730515d46057c680b85996f7ea9` |
| 95 | readiness_markers | `ui_readiness_markers.png` | 1173427 | `7cf91a30defd924622a3ddfec2feb418310d31ec9aab6847c1696ef093a176bc` |
| 96 | vitality_markers | `ui_vitality_markers.png` | 1690331 | `8e118f083c7491a8ba189d483afd1d7e0a9bc0b2df4b9f8910d907fc0f7acf0c` |
| 97 | extraction | `ui_extraction.png` | 1715877 | `36061562bf946468afa55327d903d0517ffa09b9afd660f16b9819275c5dbaff` |
| 98 | variant | `ui_variant.png` | 1578254 | `b8bc12a81e60b88a92fede668a5ff06d3fef8419b62a7736293c46c42d9146fc` |
| 99 | sporefield | `ui_sporefield.png` | 1176891 | `72fa21c2c6fdcbcf921055f16597ecd2ad7986c7a91bde71f7dcc8dba98f3fb5` |
| 100 | vault | `ui_vault.png` | 1171667 | `89ffb12491828fc882396e4b6f06318b5f850ddceb7dcebd234533e5c46d188c` |
| 101 | black_channel | `ui_black_channel.png` | 1182491 | `51afe70ade4123361ce98f62679d6f9d37599ceb83ce566da050702e1fc47b4e` |
| 102 | living_chorus | `ui_living_chorus.png` | 1180958 | `82fbdcfa7685cb31513b5386d16aaf86183945dba7d7e3864811997b62064528` |
| 103 | open_circuit | `ui_open_circuit.png` | 1182544 | `de2f645d8762b0e7e917890d04a711b9b4641500dd698fd5f90b1eaa01017ca6` |
| 104 | trace_active | `ui_trace_active.png` | 1182983 | `23b908861562d562d4050830c52cf1d9c7d364fe1a373cb0e316107ee88442df` |
| 105 | equipment | `ui_equipment.png` | 1056064 | `50c42b9c3b63204dfad549a39837810074fff12cc4503fd3dc6924fc8e061dbd` |
| 106 | ninth_resonance | `ui_ninth_resonance.png` | 1064531 | `8d5ee8cca53c04f4c720f7682f27095a6e79b6b15eb9e66c6849ed01d7e2653c` |
| 107 | weapon_profile | `ui_weapon_profile.png` | 1168222 | `a3145a968490ac48624a498d4b1738da332ea52e4ab3233de34fbcdba40bf186` |
| 108 | class_target | `ui_class_target.png` | 1057354 | `22bad63f1178a4c05eee632e2550d6c6cb9be8618c55d5a6b992e3edb15f1c4c` |
| 109 | breach | `ui_breach.png` | 1922506 | `a4edc6bbd62fdc187d5ec73cdee48d4535c35313b4ae730cc27cc3ca8631f521` |
| 110 | debrief | `ui_debrief.png` | 221727 | `8e2ac4b5c5a3ff40225b453afc667ebe5600ed4fc628d0172fd4a786520c15ee` |
| 111 | trauma_debrief | `ui_trauma_debrief.png` | 205072 | `2b5d87849f4e373dbe1e014a51b51635ddf5921860265e12aaf75f6f2624eb73` |
