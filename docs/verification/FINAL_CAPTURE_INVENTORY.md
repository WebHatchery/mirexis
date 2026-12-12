# Mirexis Final Capture Inventory

Generated: 2026-12-12
Capture root: `docs/verification`
Manifest: `scripts/capture_ui.ps1`

## Integrity summary

- 130 manifest scenes and 130 canonical root PNG files; no scene is stored in a capture subfolder.
- Canonical captures use the standard 1280 x 720 target; the shared Settings capture may instead use a 1904 x 1022 host-clamped desktop window or 1920 x 1080 fullscreen surface, and the existing tactical utilities reference may use the host-clamped desktop size. 0 supplemental native captures use a 1024 x 768 window.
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
- `ui_colony_utilities.png` and `ui_tactical_utilities.png`: save, load, and deletion sit together under Save Management above audio, title, and return; `ui_delete_save_confirm.png` shows the in-place confirm/keep choice.
- `ui_shared_settings.png`: persistent audio and readability controls show the current volume level, mute state, reduced-motion state, and return path.
- `ui_facility_upgrades.png`: one facility pair at a time; the list names each facility status and each branch names its level 2 outcome with the blocking reason under its button.
- `ui_field_notes.png`: the Operations archive keeps chronological speaker, title, transcript, navigation, and return context visible.
- `ui_memorial.png`: the Operations register keeps persistent scars, recovery records, lost objectives, and character legacies visible with an explicit return path.
- `ui_memorial_page_two.png`: the paginated Operations register keeps older long-campaign entries reachable with an explicit PREVIOUS path.
- `ui_field_return.png` and `ui_contact_event.png`: the return from a won mission gives two squad members equal cards, each with their pitch, rewards, legacy, and faction attention beside FOLLOW; the Contact trace return doubles as its aftermath.
- `ui_outsider_arc.png`: the active Waystation conversation opens a focused, equal-choice view with participants, consequences, and visible costs.
- `ui_research.png`, `ui_contact.png`, `ui_escalation_response.png`, and `ui_mirexis_path.png`: progression decisions open focused views with complete choices and explicit actions.
- `ui_operations_status.png` and `ui_colony_legacy.png`: dense colony status and ending records have dedicated readable views.
- `ui_briefing.png`: first-operation deployment guidance focuses DEPLOY SQUAD while preserving the selectable roster rows.
- `ui_first_hour_tactical.png`: guided tactical lesson marks a legal move target without blocking the battlefield inspection.
- `ui_first_hour_ability.png`: guided ability lesson focuses a currently actionable mutation, class action, or field item.
- `ui_first_hour_enemy_phase.png`: enemy-phase guidance pairs the focused END PHASE control with READY, SPENT, and INCAP counts.
- `ui_second_operation_tactical.png`: the persisted transfer lesson keeps the active preparation, ApplyLearning hostile focus, and forecast prompt visible after deployment.
- `ui_first_hour_return.png`: the first-return recovery handoff routes the player to Ilya's highlighted speech marker before preparation.
- `ui_first_hour_dialogue.png`: required first-hour conversations use enlarged names, notes, and story text beside the visible CONTINUE control.
- `ui_first_hour_promise.png`: the promise beat distinguishes a hardened outer route from a second-operation breach and focuses CONTINUE CAMPAIGN before continuation.
- `ui_first_hour_operations.png`: guided colony handoff keeps the next mission briefing visible beside the focused event route and colony plan.
- `ui_adaptation_operation.png` and `ui_escalation_operation.png`: known risks stay visible in the right briefing column; enemy roles/ability and the selected loadout open from ENEMY INTEL and LOADOUT (`ui_threat_briefing.png`, `ui_loadout_briefing.png`).
- `ui_camera_zoom_min.png`, `ui_camera_zoom_max.png`, `ui_camera_map_edge.png`, and `ui_camera_focus_unit.png`: both zoom limits, the far map corner, and Focus Unit after panning keep units, rail, and status bar clear with the selection unchanged.
- `ui_roster.png`, `ui_roster_techniques.png`, and `ui_roster_equipment.png`: preparation is split into Training, Techniques, and Equipment views with available choices first and locked ones dimmed with their prerequisite; `ui_roster_info.png` shows persistent touch inspection and a separate commit action.
- `ui_recruited_roster.png`, `ui_ninth_roster.png`, `ui_advanced_roster.png`, `ui_relationships.png`, and `ui_trauma.png`: expanded names, loadouts, and advanced choices stay within their panels; `ui_relationships.png` shows the Profile tab with biography, origin, relationships, and history.
- `ui_battle_log.png` and `ui_phase_replay.png`: attack history and hostile replay beats use readable display names, name HIT/MISS outcomes with immediate damage consequences, and the battle log distinguishes ability, recovery, status, objective, and cover events with matching counts on each filter.
- `ui_debrief.png`: one recovery summary sits above a single squad consequence area; automatic technique unlocks appear on each colonist card with the inspected colonist's permanent effect beside Return.
- `ui_finale_debrief.png`: the completed-campaign title, bounded legacy summary, operation result, and reward card remain separated and readable.
- `ui_redoubt_end.png`, `ui_commonwealth_end.png`, and `ui_threshold_end.png`: ending summaries route to a dedicated colony legacy register without crowding Operations.
- `ui_gene_lab.png` and `ui_recruited_gene_lab.png`: one lab status line in the header and a single irreversible warning above the Evolve buttons.
- `ui_combat_feedback.png`: hit, miss, critical, damage, recovery, objective, and cover callouts remain anchored to their affected field locations in separate readable plates above unit effects.
- `ui_construction.png`: placement blueprint and reserved resources remain visible at fixed building scale.

## Files

Supplemental native-window captures: . The uniform scale makes small labels and hit targets unsuitable as proof of a supported minimum.

| # | Scene | File | Bytes | SHA-256 |
|---:|---|---|---:|---|
| 1 | title | `ui_title.png` | 418870 | `34c054889ff03673e3197c9b922407c6cec0e3f8dce40568b97697ac6f325f3d` |
| 2 | title_controller | `ui_title_controller.png` | 422995 | `7917aa394765d3ab462d3809fff7cd4d76067672711b019588b52a98b383aa07` |
| 3 | title_hover | `ui_title_hover.png` | 418528 | `b232733e3836b01e71e8d2491e9125124b33fc27d74ad262cab37d0671c5d83d` |
| 4 | colony | `ui_colony.png` | 2152916 | `e50e28a79d7dfcfae77b2f555facadd6a8e9b4b7179a67cd95c687baab1c62a4` |
| 5 | colony_build | `ui_colony_build.png` | 856301 | `c2eb79afeca0b8b52572aa17642af404d4d797f902e40a383d3189772289bc51` |
| 6 | colony_station | `ui_colony_station.png` | 1842134 | `19ec85c098b53afb79eb02d21a42dba2b8428c491f514d5bded6b256d2f6ecbd` |
| 7 | first_hour_header | `ui_first_hour_header.png` | 2162770 | `a80515784adb0631ab0c5205a40eadd03cb409463a2f96e9e25a7dfd9874955b` |
| 8 | colony_utilities | `ui_colony_utilities.png` | 270514 | `d803c62204b947e77a65a4af54615c7ca4cf40d0ac104d1d555d20335c9c7987` |
| 9 | shared_settings | `ui_shared_settings.png` | 115463 | `198f21b548e7ce47575c9be844320ddcc2d2c7fc3905942559a006d1e0ca1402` |
| 10 | delete_save_confirm | `ui_delete_save_confirm.png` | 281038 | `ac637282f3b263fccd773db62f69313e6364bc906403052295500bf838fd2cb2` |
| 11 | facility_upgrades | `ui_facility_upgrades.png` | 191304 | `76093eb17d6430553746720bbc6b05fc46ab0afb47e45f0ab2abfd6272ebf9fb` |
| 12 | facility_upgrades_blocked | `ui_facility_upgrades_blocked.png` | 164819 | `e203aa644a6b1f2fafd0baa15b5a7b85f3c0e2869637d3faaebdd71ff900471c` |
| 13 | field_notes | `ui_field_notes.png` | 235899 | `da47f1cd26be99bcf4d8c1756c531702162d130ef2e9ac42b1725b1e5fdc9564` |
| 14 | memorial | `ui_memorial.png` | 233541 | `aff0f650247bd9506716ad501d46e1570e32d4886baf58fe77d9811736bbb5d1` |
| 15 | memorial_page_two | `ui_memorial_page_two.png` | 116103 | `1694bbcb23f2cf7d9aed194b238915e8d68ce5eb4489bc02db1e0aabeb204d00` |
| 16 | first_hour_dialogue | `ui_first_hour_dialogue.png` | 1392599 | `5209817e5adf5834ed25f0faa0a8d433dc5fff54c6bfec8fe31cbb361b3c3dd2` |
| 17 | contact | `ui_contact.png` | 266490 | `d37e8d091c30b781d420bf8771ed72ccd1e9452e08f5e4e3a33b1ec214ce7813` |
| 18 | contact_gear | `ui_contact_gear.png` | 257811 | `e5398488f8cb90733040da0fb40f99e8b65b1df23f4f9855da51476aab0420c1` |
| 19 | contact_event | `ui_contact_event.png` | 270068 | `fd84837675ca36466f9f08ab7fa217713b1383a1ea4346a1da36fa97268befca` |
| 20 | field_return | `ui_field_return.png` | 291179 | `b867be2404c2fdb4171c270a852628cbbec8cfa1da8fa64ff0ddab87ea7336e6` |
| 21 | ninth_recruitment | `ui_ninth_recruitment.png` | 1316433 | `985e192062b0b0d309e69e381bcebaca52e91cdb0ec57b222e59104a43daacac` |
| 22 | outsider_arc | `ui_outsider_arc.png` | 290623 | `22dd718064ae6f408b574191ef1c27390c136a308d86d616a503af71c8231566` |
| 23 | adaptation | `ui_adaptation.png` | 1314644 | `584be6dc65b0c6d4dba22cb39cba5d45fcdd213b764b854ffaa0887fdca9b99a` |
| 24 | gene_lab | `ui_gene_lab.png` | 167579 | `65b6389982debd949d1255ca9348d53441befd85a2fbc1f73642498897370004` |
| 25 | evolution | `ui_evolution.png` | 157530 | `804bd48c5f59828b3c70b107ff5e45ad6b0ce22a5dfc90270d296202f9485edd` |
| 26 | mara_evolution | `ui_mara_evolution.png` | 162835 | `67070893c46bc1ce01d72717e208904536dd83adca4f7568490590cb0daa4942` |
| 27 | ilya_evolution | `ui_ilya_evolution.png` | 196798 | `dc236a769f4eab648f8eea9950da4e871b6d667063eab071825910a9d9c90865` |
| 28 | sol_evolution | `ui_sol_evolution.png` | 191311 | `6db77dc90edcffa6a6ce71d01761379c80c3c56595116fdda72973b5c1508bb8` |
| 29 | nadi_evolution | `ui_nadi_evolution.png` | 201835 | `82384691439f11af6aca835fae12aa178a59155836f79a07c3d8357ac90504c9` |
| 30 | escalation | `ui_escalation.png` | 1317130 | `50e53c3db7b259580e5de4e3cebcab5c8406a83244284199f41871c99b5e3f7b` |
| 31 | escalation_operation | `ui_escalation_operation.png` | 194315 | `21aab4527485cdc5d3cb8df0f57883f5b2cb449c34f60030252fd699b88fe720` |
| 32 | escalation_response | `ui_escalation_response.png` | 213198 | `e96c2035f7fd9e73326685316ce95fe96fc070e013913e121dca6b7d5288ea70` |
| 33 | mirexis | `ui_mirexis.png` | 1328757 | `ba986e44aac6ff5bc2d0933f2d54cc45b9a3bcceb4137b40b4c083a98767b0b8` |
| 34 | mirexis_path | `ui_mirexis_path.png` | 195928 | `9824ed2a1a216d7a72e1e0851e7b8bfe3208a8c69fd869d9d68d1f5726b1e10d` |
| 35 | redoubt_end | `ui_redoubt_end.png` | 1336969 | `9404fd6feafb58b9623506674283da9e39bd103069604b060e0a1e4edb962556` |
| 36 | colony_legacy | `ui_colony_legacy.png` | 239187 | `0d4bc00b38df8f1681bb904335b8bf47d21e74cd5bed44aa289ef83bdd643037` |
| 37 | commonwealth_end | `ui_commonwealth_end.png` | 923774 | `bc73a389a917384779d7a665ad492c6e456e01cbac8f107ef0fd0b0087d8a3d2` |
| 38 | threshold_end | `ui_threshold_end.png` | 921293 | `2d07800148b2eaa981b96e0e1e279572dc9e52f6aaa91101c6c980e0937ec987` |
| 39 | finale_debrief | `ui_finale_debrief.png` | 217043 | `7823e5a694696889484fe893e79f3cd7af1bb8f73a89df0e828c7182cb5ee510` |
| 40 | adaptation_operation | `ui_adaptation_operation.png` | 171206 | `c69e8d61485a78186e7a82d25b27a3b87c65d2174debeff146225dae16076cea` |
| 41 | glass_nerve | `ui_glass_nerve.png` | 1172248 | `aa4f644a47382665b06ab2c17081635a65c8cde229b1f01ab0442069b620f7e0` |
| 42 | three_knives | `ui_three_knives.png` | 1180225 | `207d16c5d6891c5d32bf2c6a910f3cf8bc245545d0719a1ad53d4ed7964998b8` |
| 43 | reinforcement_warning | `ui_reinforcement_warning.png` | 1180487 | `80067fd16bf2728360ab4208a244b8eaff8605b5be3c7eb166534e0861aa9799` |
| 44 | line_formation | `ui_line_formation.png` | 1171427 | `741164ef78beeb525426ba0f8f97ce30486ca9cb55c00009282cac4201243ee9` |
| 45 | thin_shelter | `ui_thin_shelter.png` | 1172740 | `a68dd1686156d701a03a620e60a22a3f7c354d442cd098eb3492fd1e0361fad7` |
| 46 | breakwater | `ui_breakwater.png` | 1167914 | `2f6cdc8f6694bf8a759a1cf2ad358d2b4cefd0fe2e06ca365c5cfaf7b1d4353e` |
| 47 | false_heart | `ui_false_heart.png` | 1173299 | `a6083ab84e1293d7dec3196b195809f4317519b242525c925469591eb190caa5` |
| 48 | live_wire | `ui_live_wire.png` | 1177976 | `747e97b4faca6a3bb0db03984338f0078ed648009217a6d37480a8520c83e1f1` |
| 49 | last_wall | `ui_last_wall.png` | 1172478 | `de9f788c72bf39d550e3a1baa80abf0f98d336746bc0485e52e65d2f98fc76e7` |
| 50 | root_choir | `ui_root_choir.png` | 1175141 | `bccb8bff74db7db77215cb0143112536a40c6f94701cd2519304cc3c69fb6428` |
| 51 | door_of_light | `ui_door_of_light.png` | 1169985 | `54b364d0816d5fb9ff5c0c7aa0404473e7ae198fe87b9beb9a6a0d8738dfc1a4` |
| 52 | damage | `ui_damage.png` | 1831837 | `329ff4a048a17d77a89404903bb4d0f951280cd3f085627bb496b56e3f18a766` |
| 53 | repair | `ui_repair.png` | 1838957 | `d0402d4e98eebab3def672df31c2dfbd1d6aee94fdd8061477f3164fdc7b27bc` |
| 54 | power | `ui_power.png` | 1827179 | `91c0a98a42e82b023fe658dcaf4d3703f95d7e22712051023f575a4931836a8e` |
| 55 | construction | `ui_construction.png` | 1832945 | `b58ae41e701f56b84e79fef614205d90291dcdb0cb00d24ba864d93c6a506136` |
| 56 | research | `ui_research.png` | 229661 | `10d45664dc799f2ed5d8eb0685d2ee2b9654a3a9132ba66620f17a091c92eed1` |
| 57 | operations_status | `ui_operations_status.png` | 236065 | `5375e59941f29b784f0b5dc5013438727ca8127364ace559818e9d9e987227a2` |
| 58 | roster | `ui_roster.png` | 185810 | `82f507cede40654e58eef90217300b873dc6d73c898c19bfd1d62202ad431972` |
| 59 | roster_techniques | `ui_roster_techniques.png` | 155393 | `50312694549d873216eecc9844febc844929ffc8543b80948f5f348edd24675f` |
| 60 | roster_equipment | `ui_roster_equipment.png` | 229312 | `83fedcc0653b82eaa21df9f4813269d964eeb1fe71189300562f5085fa9a73b1` |
| 61 | recruited_roster | `ui_recruited_roster.png` | 212247 | `b7b9d71f91da323570ef665d3a71480867c47bde500756ea21b33706d5947a4f` |
| 62 | ninth_roster | `ui_ninth_roster.png` | 249605 | `f9a0d8b12c6b6b5663551eee4b6542239cc59b97135ef0d3d73709e2afd356e0` |
| 63 | roster_info | `ui_roster_info.png` | 159093 | `76cd5478b7daef0203372effe47c02590eb0c9ce750e0bea08a08782c09e2de5` |
| 64 | recruited_gene_lab | `ui_recruited_gene_lab.png` | 198921 | `0edb483685b1bc75f24f7855e81874ed7222f05740c41ce8ccf3f2a41f34724f` |
| 65 | advanced_roster | `ui_advanced_roster.png` | 190390 | `99c2236e62e4521718cfd8c2628f21ba50814ae50f616a3f980e9d307a0e7c54` |
| 66 | relationships | `ui_relationships.png` | 153946 | `0079159b671d63019824d8d620c92dee638560d8b9758fdefb467664cd4a69bf` |
| 67 | trauma | `ui_trauma.png` | 189518 | `5b2135076d77a3c75fd115386571da34f75e5ccc030dc1f8ae228cc447a3b510` |
| 68 | bonded_briefing | `ui_bonded_briefing.png` | 185896 | `cc89f467e7877d47eaacddea6342c335ed12e9304af4db7c634b107f6c409b65` |
| 69 | legacy | `ui_legacy.png` | 191375 | `7f206fe850f016c7587e57166b9d2c685bfd8d82ae5422907301986db4fc06ee` |
| 70 | briefing | `ui_briefing.png` | 206935 | `a69fd76b35b6bfad4f7fa760716f19bc54e9be1dc0c297b4c21c387af2bed8c2` |
| 71 | recruited_briefing | `ui_recruited_briefing.png` | 212421 | `b48622835d2e8443d5d7f36a0473de13cafa6dbb2eaeaaf86fdd9761488b0e57` |
| 72 | threat_briefing | `ui_threat_briefing.png` | 180670 | `e6fe2a5c746dfae1b39a606e6de3f64ac58fccab241ea57e4781aaeceff47fcc` |
| 73 | loadout_briefing | `ui_loadout_briefing.png` | 209866 | `68518a296f3caf249f029a394362af61def5be184fb5752154be211657ac7879` |
| 74 | pressure | `ui_pressure.png` | 248075 | `beacebe0969a41704d9d311306604206d1e7a01b08f1781337b2eb81adf34d1e` |
| 75 | gameplay | `ui_gameplay.png` | 1627286 | `4fb295c452f60bb5eebde2e0a5ca82622ca74ffd31b883ab615ce06ffcdf2e90` |
| 76 | tactical_utilities | `ui_tactical_utilities.png` | 1370358 | `2fb3bff9e6c22f9efd90550dd5b31edcd843730d6404c271b12ecb79c5c6aa65` |
| 77 | camera_zoom_min | `ui_camera_zoom_min.png` | 1351912 | `30b8b2c39aec85da2ce09e646619d6a2593f81994c5b2794bbb1239cbf508c94` |
| 78 | camera_zoom_max | `ui_camera_zoom_max.png` | 1874761 | `b54ca96d4231150544f14c97afb87fac0f02377eb320aa3a86f88ed8cc37fa37` |
| 79 | camera_map_edge | `ui_camera_map_edge.png` | 1871178 | `efe08bc01eb600f91de7fd985e2b6cb1efd6723e7e487edffe599ad687b46b5e` |
| 80 | camera_focus_unit | `ui_camera_focus_unit.png` | 1627286 | `df4eb3b7c105abb3e10422107c8a19243ec2a496e9047143ce6e9096dedc2351` |
| 81 | first_hour_tactical | `ui_first_hour_tactical.png` | 1632758 | `7b7d915f557df718511c4c3e9b3678959fdcde429bb577414eb66e1b43b2bb25` |
| 82 | first_hour_attack | `ui_first_hour_attack.png` | 1615204 | `52a2e3f1195bec5d0419a5164124fef36acb01b3c558cbd772fc20d07f832502` |
| 83 | first_hour_enemy_phase | `ui_first_hour_enemy_phase.png` | 1640633 | `7997a569f9a78220c2af69cb186926c07fad284067035f47917f9e43d517bb59` |
| 84 | first_hour_objective | `ui_first_hour_objective.png` | 1475677 | `3b63250255573d05433c84b2fe145514880aee3fd4acc382503118e8b18fc7c7` |
| 85 | first_hour_replay | `ui_first_hour_replay.png` | 1569900 | `11d480fac044385a22c8abb9ddddce638edea1283b42864c0356cafe9c01c868` |
| 86 | first_hour_ability | `ui_first_hour_ability.png` | 1141307 | `9534aa61d201e6ed4d6b9fb0452b8839b68d585b332ea71a4b2cb52dc6cf8ae6` |
| 87 | second_operation_tactical | `ui_second_operation_tactical.png` | 1622036 | `fa1459b5ad74116e260f08a7f4ba5b69d69c1f14210725349286675d793ee9d8` |
| 88 | overwatch | `ui_overwatch.png` | 1173670 | `97de061dfed2b4fede4cedcd97069413099ad53e78a9d03d2ddfb6e0d398fb49` |
| 89 | brood_ability | `ui_brood_ability.png` | 1180486 | `e3b81e22482bd90d0bab0e0b2b0d1a9fdaa2e7364b67835ec8f9db8cdfe2188c` |
| 90 | directorate_ability | `ui_directorate_ability.png` | 1188168 | `95d721d35a9d362c59b8876fdaeefff22f75d59422ac0574923f378199abd56c` |
| 91 | ascendant_ability | `ui_ascendant_ability.png` | 1184400 | `3e4bf6efe9b04bb306da3bf99c8773f433060f24bb537f7b9988ce9991d27b7e` |
| 92 | hazard | `ui_hazard.png` | 1188889 | `151cb11ec49a1d806d6334520ae282a9addfc7c9da2c3aefcaf28b60f52687b1` |
| 93 | intent | `ui_intent.png` | 1666570 | `e370d5d84dca272e616ea2826a1ec52440c6ecb079a42588e57f143ee234f188` |
| 94 | action_preview | `ui_action_preview.png` | 1151699 | `ddf44d20f3180a35710f146de245231dcf78a11485a8e1cf2e423cf6fc544fed` |
| 95 | movement_route | `ui_movement_route.png` | 1631757 | `9c3e1e34605cb4ebc2160d6dfc9890cdeac29acf8152d8352c960983f0839871` |
| 96 | cover_edges | `ui_cover_edges.png` | 1640527 | `c496aacfb06a6f30ce2324dcbd0f772e124695bbaf37ef2ca1931113679f2306` |
| 97 | invalid_command | `ui_invalid_command.png` | 1634176 | `ae9e2ea80496bbcca209d75d801f4052dcff53b5ba6507865cd8a2d31ae3b7ac` |
| 98 | valid_shot | `ui_valid_shot.png` | 1592185 | `132a1a5e50c9636f94b5160fb0b69f7f660f0821f691915b08c68163a6ae9e03` |
| 99 | threat_range | `ui_threat_range.png` | 1635899 | `5837b1670f35a665c5db60abd31372174b68c8580356fe5f6235f83f26242bf6` |
| 100 | danger_reach | `ui_danger_reach.png` | 1633130 | `2da4f770cf70a16750d97a66ad83257aa48932916421276b1c67ec7036563c4b` |
| 101 | help | `ui_help.png` | 584843 | `63953753d8f7469d43eae63dca296ceefe510dc5322300f0d48dfbef331e6e77` |
| 102 | first_hour_guide | `ui_first_hour_guide.png` | 629384 | `ffc57c1b23c17e27ab44b9a33375d1aa2a39f48d51eadaccef056b662189d84c` |
| 103 | first_hour_guide_metrics | `ui_first_hour_guide_metrics.png` | 224280 | `88c8e3f70aedea73eb2a9a8c65ead4cdc08c4b0f1d599962e7c684dd959e75a7` |
| 104 | first_hour_skipped_promise | `ui_first_hour_skipped_promise.png` | 1775475 | `6d12a056c0163860d60baf1d2a04639060780e0f75bc89c77ca979be6c884949` |
| 105 | first_hour_skipped_tactical | `ui_first_hour_skipped_tactical.png` | 1632801 | `d3472dac25238e9bb1617fc3ae31ee56db98f1c0b68cd7adaba8cbfcefc07ef8` |
| 106 | first_hour_return | `ui_first_hour_return.png` | 1775259 | `0d3bfd18d8c7b277a453fad5e473e79ea618439d702e7a207219d899abd2ea6e` |
| 107 | first_hour_promise | `ui_first_hour_promise.png` | 1776164 | `1f4d303ad6aba823c7406284c67e40d85ea4d4526aaa67a7dab07ece2c8d420c` |
| 108 | first_hour_operations | `ui_first_hour_operations.png` | 1583153 | `3190ea4800230226a452907679991d65aa0a002260a489fbf064beee65653efc` |
| 109 | battle_log | `ui_battle_log.png` | 692288 | `97c300088a209566d2e448fc55cd8ca2197ed9529aa4e399a3c2e998102cf015` |
| 110 | combat_feedback | `ui_combat_feedback.png` | 1624510 | `2ff5581724c85a3dc11d91762612d800419827525e115e6d1ff23402da37ee44` |
| 111 | phase_replay | `ui_phase_replay.png` | 1546697 | `18546ad784931a3562f28352724553e7635955d55db5079f99e908b2583d212a` |
| 112 | end_phase_guard | `ui_end_phase_guard.png` | 1640806 | `e887b9e381c2887399bce424073b86c43724eda4df58d36a8311da24737452c5` |
| 113 | readiness_markers | `ui_readiness_markers.png` | 1176013 | `88732f381543d869cf74e969ceaacf77a8eedb99891a31ac54db72534b924525` |
| 114 | vitality_markers | `ui_vitality_markers.png` | 1692394 | `ad87b08efd5a4b32784dfd9f55ebdc8a1f834072d0cf3bf3f3d6e26a6fae50e5` |
| 115 | extraction | `ui_extraction.png` | 1612529 | `747178f9a31b2df22bd14c6389df570b4efaf6e817b0a93d9679b4391872d388` |
| 116 | variant | `ui_variant.png` | 1580725 | `e66e5f218afdc9014c7a041fd3dd6c256dbfe99e910bab7450b1a9d5d3dfca03` |
| 117 | sporefield | `ui_sporefield.png` | 1180025 | `5782a4b404f1af6726f6011d3c9c7057556e6badd4bc8a491534deeb2943d37c` |
| 118 | vault | `ui_vault.png` | 1174664 | `b33e645cd42f84d17f7d99215ffccb63fdc8635d36b1a28dec685e36d62b6137` |
| 119 | black_channel | `ui_black_channel.png` | 1185757 | `e5c3712dd04688b8731e2d91579a6ab254bbd167f0f14e7e9fca430c4ad29cc1` |
| 120 | living_chorus | `ui_living_chorus.png` | 1184435 | `636ad66f746aaeb3997b711c37d9dfdfdcea72e2a9daa8caf660187ad19dbc6e` |
| 121 | open_circuit | `ui_open_circuit.png` | 1185790 | `2c588246f881f00d65fedaceca40aa5aaced92dd0ef185675bda25f54a291d06` |
| 122 | trace_active | `ui_trace_active.png` | 1150385 | `2758f0ab00ee7764c81b31771640c05c93e8501d6f4465ff2cc9be21c66708d4` |
| 123 | equipment | `ui_equipment.png` | 1062350 | `d25abbe8776610be1d6e2bcca8249be31b205ef5c755e1a13afe65623dacb21a` |
| 124 | ninth_resonance | `ui_ninth_resonance.png` | 1070876 | `346a01cd8f68513e13840f85fd76de4bac644b5bf772d675ff99b16b8129edb2` |
| 125 | weapon_profile | `ui_weapon_profile.png` | 1170826 | `ccd849a21ff0b31d105384f54353eafc219dd0769a6874696f83e7260310bb40` |
| 126 | class_target | `ui_class_target.png` | 1061371 | `d756be2233f393c6556c38f768bf129bc220554454d55e49bb7b02b03da8a235` |
| 127 | breach | `ui_breach.png` | 1931936 | `ac2cd7b000b2e7656cf86db2819470c8fed9f3d2d8afd91d8a8bd7d0df6a09b1` |
| 128 | debrief | `ui_debrief.png` | 245408 | `69ec47d55dd4964daef42df11f7fb336cc2d4389abd2c998d953f16b570b2a70` |
| 129 | trauma_debrief | `ui_trauma_debrief.png` | 223633 | `1c622f615890edb8a5ec4a343872129670cbf273be19454873d48bc6ec7ad437` |
| 130 | defeat_debrief | `ui_defeat_debrief.png` | 197586 | `14292b6365b8180ee17b8c37385396a9716dfa990dc55ab459af4c753e7e4346` |
