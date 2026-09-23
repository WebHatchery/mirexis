# Mirexis Final Capture Inventory

Generated: 2026-09-23
Capture root: `docs/verification`
Manifest: `scripts/capture_ui.ps1`

## Integrity summary

- 111 manifest scenes and 111 canonical root PNG files; no scene is stored in a capture subfolder.
- Canonical captures use the standard 1280 x 720 logical target; three supplemental native captures use a 1024 x 768 window.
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
| 1 | title | `ui_title.png` | 469017 | `0161a2d22c9b9c60176916bb2d24352ea2ef642d7670a6e39e0cbc6cc0ddcc85` |
| 2 | title_controller | `ui_title_controller.png` | 473519 | `cc73a552454accd36863d196bce6e23c8a4d5d1fea33f8b9424c7f7727d89ec4` |
| 3 | title_hover | `ui_title_hover.png` | 468867 | `fee20c3522c4873313cc57571a52e2c925d906ead2a5bf56432c5e379097507b` |
| 4 | colony | `ui_colony.png` | 886541 | `ce4f678dccce57ad5566c7067d4e595b131b0dab8ea65e7eb8e1e597b873b57f` |
| 5 | colony_utilities | `ui_colony_utilities.png` | 275789 | `8501f4a298a832a2e11b204f01ba39d38fed61bf6f3de67f1b4ebfacec9cf4a0` |
| 6 | facility_upgrades | `ui_facility_upgrades.png` | 709158 | `599a20c036d11826ac712eff63b439f017a2f952537a6b78e9f951f434527c46` |
| 7 | settings | `ui_settings.png` | 238862 | `3d06d696f6590eeccf0e479ddaefe39000d48a668d625bf82eb5a3a8564d34f5` |
| 8 | field_notes | `ui_field_notes.png` | 181439 | `52b2fc688b56e6d4b6f7e5591b2545abee7f7ee9f46b68a8fff73c6290d54222` |
| 9 | memorial | `ui_memorial.png` | 186010 | `19b4a2a5346c4c5e4bdd57e99abd84e7a6f625501e26e73a39337e389c9cdb9b` |
| 10 | memorial_page_two | `ui_memorial_page_two.png` | 139586 | `822e080d8a13e6a76a1e8912c62ad659fc51d6e7895a67b240889aa05fe3e2c3` |
| 11 | first_hour_dialogue | `ui_first_hour_dialogue.png` | 746707 | `06adddddfae1288f08cc7d7f589fe8095c3f3fabc839e4a610735550d082096e` |
| 12 | contact | `ui_contact.png` | 978215 | `c39ef84f99de02b781e10dfa03dc745a7f12cec8d072c2f3fd2805b5f7d6742a` |
| 13 | contact_gear | `ui_contact_gear.png` | 303672 | `fd7f0716aec1ab666a8c004dcfaf762473107824175d6907cd227f10c2358750` |
| 14 | contact_event | `ui_contact_event.png` | 976497 | `3413d8ee5d4751ef1a5bc0878fd152ba9e24b3ed8ea041136aa5a7b6648a2f27` |
| 15 | ninth_recruitment | `ui_ninth_recruitment.png` | 944880 | `385c69f586f741b627b623adb869323eea2eab520605c58e06b077c745d5644f` |
| 16 | adaptation | `ui_adaptation.png` | 937462 | `4c9580dae54c5b64039e135818e677fc8c8f0732b772de5f452e30300b25b53a` |
| 17 | gene_lab | `ui_gene_lab.png` | 190219 | `4ead62c51dc464f27a96740fb46151d66dc30e36022cacbcfeedf44dc80e1f40` |
| 18 | evolution | `ui_evolution.png` | 302508 | `7442dad325656b32fc1e7c942bbe9f0d98982f667b4ec876ce8ef167976d90e2` |
| 19 | mara_evolution | `ui_mara_evolution.png` | 183057 | `8dd9ef4c1edfcaa77f27374d372bdbf28ee030c01966bd586c3f006d44c87b8a` |
| 20 | ilya_evolution | `ui_ilya_evolution.png` | 182847 | `148e8ebb349dcec1b0658f1624245b9e8f3e5e7b69e79cb54207e0f26708b01e` |
| 21 | sol_evolution | `ui_sol_evolution.png` | 177557 | `2eba0e3eafbdc45656b00f835e3379ea1e52eebd1347b15785f19e49f3a8e863` |
| 22 | nadi_evolution | `ui_nadi_evolution.png` | 188171 | `b6914b8f1d08f3fd910134f0274adf4259049ffc5b581e5dc9804f813683aef8` |
| 23 | escalation | `ui_escalation.png` | 941260 | `7a85b6bfe9a5f52d4ccd72093132d3bfcc7d8e4cfc3d24bf596d3e4f8dd05fd4` |
| 24 | escalation_operation | `ui_escalation_operation.png` | 225467 | `74531df0c00a38ad7a3fac091dae23545436859769898a7c73732d2a7160781d` |
| 25 | escalation_response | `ui_escalation_response.png` | 983744 | `61a707bfa3700a69cec2094f458d38911cd987d17c6b15caf1cbd957f118b357` |
| 26 | mirexis | `ui_mirexis.png` | 987028 | `3ef46055b3d306a808964ca06f918a64a6ab5fd1e026d6f0bd7d192426696765` |
| 27 | mirexis_path | `ui_mirexis_path.png` | 943697 | `d543dc384b855ae982a399baa11a488a8c40f3dda54f7baacfb6a1fa1e9f0de8` |
| 28 | redoubt_end | `ui_redoubt_end.png` | 966429 | `c657ae139ca049918a8dbf92118f5746fd97ba004d831e038d583cd981e31496` |
| 29 | commonwealth_end | `ui_commonwealth_end.png` | 974882 | `4d9ab042b57210824f04f1b885abcd7c200248d6f2b1ece578eb5c623a6b9e3e` |
| 30 | threshold_end | `ui_threshold_end.png` | 975718 | `84f778e142382dea4cc3576ab591aa14afc453e2744e33be93ce0c39b8af10ec` |
| 31 | finale_debrief | `ui_finale_debrief.png` | 202484 | `4483274b1801a1916e03beaa7381c7835db15107f2d21939c218fc07d997ea4d` |
| 32 | adaptation_operation | `ui_adaptation_operation.png` | 210483 | `020d4651f5b3bd8f368b638e90f15f0f76f70cd6d60ccde5c8f057567f1fa254` |
| 33 | glass_nerve | `ui_glass_nerve.png` | 1168623 | `e672056a530a4cbf1673463fdd13db81977de81a224119d6434f0b10e43ff963` |
| 34 | three_knives | `ui_three_knives.png` | 1176796 | `bb2a8dd3e43ec7100acb63ed9754a6744300e32fd39398772295e2b4ccbc0b06` |
| 35 | reinforcement_warning | `ui_reinforcement_warning.png` | 1177060 | `e7f80e261652ed593d3b54709591b39998c16a4ca83ec0e0eb4150e3cd5db44c` |
| 36 | line_formation | `ui_line_formation.png` | 1168850 | `6304f27b38629f6e4cf7ab7325fbc6c2036726499538fc1d2be78f16b59b2064` |
| 37 | thin_shelter | `ui_thin_shelter.png` | 1169400 | `1dc629fdb5fdbd64d6cc7976b49dca2205d5eddcd84a88185f9ce80c1bef55ab` |
| 38 | breakwater | `ui_breakwater.png` | 1164737 | `f48dac4159d269efe811996ca4b7fbf9b3247b58a839c9452dfcf751a198ed58` |
| 39 | false_heart | `ui_false_heart.png` | 1169934 | `36b87ce8845c9786935d2c865b9d9de4d1b9be5d877a0123be5e544543ac11c9` |
| 40 | live_wire | `ui_live_wire.png` | 1174855 | `7fe2db21dd231c9219c98e54badf2b54873a3b8d7384051691476eea4230a1b1` |
| 41 | last_wall | `ui_last_wall.png` | 1169118 | `f018044c96306ae4d49d93fb0ab6118b160c535b17eed5cc1532a36145b0791c` |
| 42 | root_choir | `ui_root_choir.png` | 1172033 | `b64232e7f1ea7bfa726a3a3803831be1c1004da57919aa4f9cbca30291d632c7` |
| 43 | door_of_light | `ui_door_of_light.png` | 1166773 | `08f391c4fa4fcbc5ee4439b97bb7d6ed67e122c83ffb789bca2dbf6b4701f1aa` |
| 44 | damage | `ui_damage.png` | 892838 | `4d90af550571a7fff2fd7619e1a4bd276aaca58b7915bf181dfdddd978cc2439` |
| 45 | repair | `ui_repair.png` | 899795 | `7621ca5aa73248be7abbd8445ede3ed7bc1d75176c676450cfe765ecc9492174` |
| 46 | power | `ui_power.png` | 891098 | `778c40f04503b4d53f4950d7b631b6f94b5785f4a8d5af5c9a181f4dce1b72a5` |
| 47 | construction | `ui_construction.png` | 892981 | `80c0e317983c5392257f95c50cb00a5384f8d7207600a7af87416a31246eb53d` |
| 48 | research | `ui_research.png` | 961549 | `fe5910e511fbad4724b94ac3455dd84e49c98ab74f2859232853c0a6295d2e61` |
| 49 | roster | `ui_roster.png` | 302680 | `9296628c3757d11bf8316de09f0cb4e414e7ce497e294a211dee5bbb0f743574` |
| 50 | recruited_roster | `ui_recruited_roster.png` | 337918 | `6f69747d325a8500c9ba5052679e809de2f34dd7f285cb4e5527502d775f4d13` |
| 51 | ninth_roster | `ui_ninth_roster.png` | 335514 | `ff0060732b0e1d4f3e62a75ef55dcfe7f630b210ee2b22554ad9f84771d194f2` |
| 52 | roster_info | `ui_roster_info.png` | 347244 | `464f6da04190827c16c39a4509eb23229cdda56c2c92c758917c129ba0440e11` |
| 53 | recruited_gene_lab | `ui_recruited_gene_lab.png` | 218563 | `8c09b6e1ee73b15a0f3f501dfa75eb81f2a85ba639eb5e29f3735708f8683e18` |
| 54 | advanced_roster | `ui_advanced_roster.png` | 297176 | `bf8533b7591f3cfc3dcd35346e584691471213a2bab83cca618af5029891ec19` |
| 55 | relationships | `ui_relationships.png` | 304543 | `be56a820ae2267b20b8a75a3c8a9ba2711f5c2a73a60fce3698e112bbc3f490d` |
| 56 | trauma | `ui_trauma.png` | 306696 | `ebed35ea9a3ccc2065cf0b80439c617c9c7d962b3df437e345ffa1aa99bdc2ed` |
| 57 | bonded_briefing | `ui_bonded_briefing.png` | 221487 | `9f28f4a25d3cff1a060ef2e49cbd96151ca1cc849376523a794c8b54b3832429` |
| 58 | legacy | `ui_legacy.png` | 305960 | `13d053e17c8baec8e2c6f360743ffebf0582ef42f940787b2b5f14c1d533c557` |
| 59 | briefing | `ui_briefing.png` | 230080 | `43a701b915455c820cfbec789671ff1514e71bc465522b93c3fe609e86cab033` |
| 60 | recruited_briefing | `ui_recruited_briefing.png` | 239144 | `f0cb9e4ca6571abcda4a82bde834500bb5a3ba555d71aa72160a2b8711c616f3` |
| 61 | threat_briefing | `ui_threat_briefing.png` | 210373 | `f30749105dfafb43efbcdfd6f25b75ef1929c748c71589ab30a61a2051cc04d8` |
| 62 | loadout_briefing | `ui_loadout_briefing.png` | 219350 | `cd6fc197558daae853461fbe86c853b452599537d8dacf97a5cef44817476b80` |
| 63 | pressure | `ui_pressure.png` | 224630 | `8bd851bba097422f93d6e482ff1c6ded1321272e195211a52f52fecaf59d3756` |
| 64 | gameplay | `ui_gameplay.png` | 1637446 | `c6bf8ccfa1769e9a08cf2065d9163945081a46c057349c220b03f3a84b6fdb24` |
| 65 | tactical_utilities | `ui_tactical_utilities.png` | 699100 | `75e0bf5d459b5022a2ed3cb46c763fc91bff67239c06b196e7edc3b040434cad` |
| 66 | first_hour_tactical | `ui_first_hour_tactical.png` | 1644816 | `a504c39fc9014506d1907836e153bbf5893398fb5fcdd5e101126b2010bde630` |
| 67 | first_hour_attack | `ui_first_hour_attack.png` | 1611683 | `b9da1e47d519c0567d4d7ed21e92fe0dd7355eed572dfc4b3ac5b49e110d48a3` |
| 68 | first_hour_enemy_phase | `ui_first_hour_enemy_phase.png` | 1652589 | `c4c2e34ee2e7069c250818a603a95e9e6cf0f49d85dd0fdf6b498b33631f1f76` |
| 69 | first_hour_objective | `ui_first_hour_objective.png` | 1588919 | `ffc3d3b640165da56cf02dd3b28524eb3b8aa49c1fa124d4681d0cc019be73a1` |
| 70 | first_hour_replay | `ui_first_hour_replay.png` | 1566948 | `c7b208b82db76d131c09ed045088a59af42878edee2ee381f255102f0cfe725d` |
| 71 | first_hour_ability | `ui_first_hour_ability.png` | 1179101 | `7ff787f89ffba16d34bd37babc6ca561f86812392d6253569f0d2c47372c3c9f` |
| 72 | second_operation_tactical | `ui_second_operation_tactical.png` | 1616835 | `8bcc45049b8392ccc1d2fb8e59262fd3ba7599ea98e63e6d90f332a1cbaa9c44` |
| 73 | overwatch | `ui_overwatch.png` | 1171128 | `8791f0f4c2f70cf778310b7642989d86ca87882db4377dfb0016318a110abde4` |
| 74 | brood_ability | `ui_brood_ability.png` | 1177395 | `77bc8a8e818251e9569e4808b6a9eacde48f9a60f344f1aac44132290ec7ad70` |
| 75 | directorate_ability | `ui_directorate_ability.png` | 1184928 | `28e5e67edff277f93278f6fbba37f8055273b040ac5377928eda745c2add2bf1` |
| 76 | ascendant_ability | `ui_ascendant_ability.png` | 1181406 | `026e5248d493bd6bba43da1544cf8e0743195d30fe05e4933a56da6cf35a241e` |
| 77 | hazard | `ui_hazard.png` | 1185817 | `72f154bfe815763f350726b2f2f576a4f4bb07b901e5645c790f3b75594b4740` |
| 78 | intent | `ui_intent.png` | 1768897 | `f391ad838003b44f0cbc088db671fde55c51e1d1dadedd6efdebfe4cf0a02c84` |
| 79 | action_preview | `ui_action_preview.png` | 1151463 | `9bafacb69536b99657faadff0c36f077285c6ec7373f75f993a4d88fd572cc7e` |
| 80 | movement_route | `ui_movement_route.png` | 1627922 | `91c549bcaf07599219067c17b31851c670283428b71060e23286031dcc1f6a95` |
| 81 | cover_edges | `ui_cover_edges.png` | 1637377 | `58a6a98415cc9d7c6690e7f38930b26627475780ebc3785bb8519591d2d63039` |
| 82 | invalid_command | `ui_invalid_command.png` | 1630639 | `cc04ab2bd52c391b94ed9bb9b077fe12decdd7093bd8c2965ad68b257bfb1b0c` |
| 83 | valid_shot | `ui_valid_shot.png` | 1602566 | `bd2653c3db06257e1b14f668d106ca1946b848655703e90ea078efdcd52ff348` |
| 84 | threat_range | `ui_threat_range.png` | 1632658 | `c5a8c5f904ee671417f769142c0fa7c50e9838148d55d91f470ffa5eb1b0e239` |
| 85 | danger_reach | `ui_danger_reach.png` | 1630000 | `8f6315b45496a50ed57f5a07b3c57ed7d541a1edb7319a026854f37928d37ede` |
| 86 | help | `ui_help.png` | 575759 | `31cd639267597f574a65309ca8bada4b0cb68d716f77780349a1629ec383e959` |
| 87 | first_hour_guide | `ui_first_hour_guide.png` | 232609 | `2b7aaf3ef31840174371df49edf74d6f9ad28acdd3c0c9282362f7ffa326177b` |
| 88 | first_hour_return | `ui_first_hour_return.png` | 886605 | `a2173104f1d721be3636f4fc8588d451863e83df958e3a06ec271bcfd0e47d7d` |
| 89 | first_hour_promise | `ui_first_hour_promise.png` | 891362 | `9497c4dacf0fd4fbacdbe6e1c51ef4f98a121809c08dc391a57bfd13679c4eb4` |
| 90 | first_hour_operations | `ui_first_hour_operations.png` | 972147 | `bedabca995f5c5d9a8fb8c5774c2b1727ab57ba7faee0cc153f83c4672b4acd7` |
| 91 | battle_log | `ui_battle_log.png` | 707300 | `82b85744edde502815c97c92c3412ebeaefc22adee5d228905b998aa484fdf60` |
| 92 | combat_feedback | `ui_combat_feedback.png` | 1636418 | `eac4070028ea1ef63043eb3a81cd235e9ac688a3c62f26961636feddea024323` |
| 93 | phase_replay | `ui_phase_replay.png` | 1555738 | `e0e1f709d279148a9d178afd9df69e25ed3f7cbdcb402d3a371dae7d3d26096b` |
| 94 | end_phase_guard | `ui_end_phase_guard.png` | 1637432 | `6fbcc9fbcc9ba7255189d9edc765eb2d177dc945633f6abc02db3db666d768e9` |
| 95 | readiness_markers | `ui_readiness_markers.png` | 1173354 | `f2737a4215c48287188131a246bef9e3e1340db8815fbe78a10fcb8c2d715c45` |
| 96 | vitality_markers | `ui_vitality_markers.png` | 1690267 | `3b3e5ec3d2f31a56389e80226be7afacc501706ec6390f1ae25c85a4bce40432` |
| 97 | extraction | `ui_extraction.png` | 1715790 | `edebe8380080f6c7b422f31a178ee360c7de237742c19b1f829747736e8dc234` |
| 98 | variant | `ui_variant.png` | 1578277 | `92962e9fb6ba6ae5e614d9b66f31d02a2dcd2ef30d669eb0b448ac6dd20fa15a` |
| 99 | sporefield | `ui_sporefield.png` | 1176820 | `ca02862505cd7fc74aef6cfaba8a19c24e973582071cc054fbb45eedba821089` |
| 100 | vault | `ui_vault.png` | 1171590 | `e835d387e8d5bb4759d7b20527cec4ea99e39aad597a5f066a730017246822d5` |
| 101 | black_channel | `ui_black_channel.png` | 1182424 | `5e9101acd4969afdeed7ccc89e2297f34f478066c8dbb5d34b2fd20c7a18e0d6` |
| 102 | living_chorus | `ui_living_chorus.png` | 1181120 | `1f84a057e6ef87e59e8321f2563003d1398dbf0daa1685d174ad800e6c4f31ef` |
| 103 | open_circuit | `ui_open_circuit.png` | 1182476 | `7ae3c089eb4f4b6b1b3a644a4d9cf92c99e4faed746b76e4808947c16a09194a` |
| 104 | trace_active | `ui_trace_active.png` | 1182911 | `2b7af1be01ef0c4a7be49e708d91588899070e8dc1b692ebdb07852697ba2138` |
| 105 | equipment | `ui_equipment.png` | 1056001 | `c442100a4d8a3c4f9739d677880cc487436fe782681c4ae4607af9a4a780327a` |
| 106 | ninth_resonance | `ui_ninth_resonance.png` | 1064443 | `27d7bd6f19bde60e81dfeb83dfafe321b279893ea7048e043a9fb0f5c5568ec8` |
| 107 | weapon_profile | `ui_weapon_profile.png` | 1168155 | `9fa2c88f5180812de279b7e6883fe6a0ea32caaa31636fa4303e21362fa9ca02` |
| 108 | class_target | `ui_class_target.png` | 1057295 | `75ec75644fc6b221dcfcc313045c4e2cd3efd61912c1c310704e468513219932` |
| 109 | breach | `ui_breach.png` | 1922505 | `2f273fa22fe462b5ef30642fcadd91494dfdb842bbcd56308662cd1860ff8f42` |
| 110 | debrief | `ui_debrief.png` | 221704 | `a65112118223fe430dcb6d3046eaf6c5f30f3115fb2be5b64ecb36d9139fec99` |
| 111 | trauma_debrief | `ui_trauma_debrief.png` | 205049 | `01bea0f0fa376e9e69750cffea9b3475c681a2e923f137dff511386cb2f5cded` |
