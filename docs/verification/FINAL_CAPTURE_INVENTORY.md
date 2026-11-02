# Mirexis Final Capture Inventory

Generated: 2026-09-23
Capture root: `docs/verification`
Manifest: `scripts/capture_ui.ps1`

## Integrity summary

- 116 manifest scenes and 116 canonical root PNG files; no scene is stored in a capture subfolder.
- Canonical captures use the standard 1280 x 720 logical target; 16 supplemental native captures use a 1024 x 768 window.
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
- `ui_settings.png`: persistent audio and readability controls show the current volume level, mute state, reduced-motion state, and return path.
- `ui_facility_upgrades.png` and `ui_facility_upgrades_1024.png`: level-two choices use full-card touch targets, readable descriptions, and visible costs at both review sizes.
- `ui_field_notes.png`: the Operations archive keeps chronological speaker, title, transcript, navigation, and return context visible.
- `ui_memorial.png`: the Operations register keeps persistent scars, recovery records, lost objectives, and character legacies visible with an explicit return path.
- `ui_memorial_page_two.png`: the paginated Operations register keeps older long-campaign entries reachable with an explicit PREVIOUS path.
- `ui_contact_event.png` and `ui_outsider_arc.png`: active conversations open focused, equal-choice views with participants, consequences, and visible costs.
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
- `ui_debrief.png`: the operation result uses stronger report text for rewards and squad consequences; the notification stack names each automatic technique learned.
- `ui_finale_debrief.png`: the completed-campaign title, bounded legacy summary, operation result, and reward card remain separated and readable.
- `ui_redoubt_end.png`, `ui_commonwealth_end.png`, and `ui_threshold_end.png`: ending summaries route to a dedicated colony legacy register without crowding Operations.
- `ui_gene_lab.png` and `ui_recruited_gene_lab.png`: one lab status line in the header and a single irreversible warning above the Evolve buttons.
- `ui_combat_feedback.png`: hit, miss, critical, damage, recovery, objective, and cover callouts remain anchored to their affected field locations in separate readable plates above unit effects.
- `ui_construction.png`: placement blueprint and reserved resources remain visible at fixed building scale.

## Files

Supplemental native-window captures: `ui_colony_1024.png`, `ui_gameplay_1024.png`, `ui_tactical_utilities_1024.png`, `ui_facility_upgrades_1024.png`, `ui_roster_1024.png`, `ui_roster_equipment_1024.png`, `ui_research_1024.png`, `ui_contact_event_1024.png`, `ui_outsider_arc_1024.png`, `ui_colony_legacy_1024.png`, `ui_briefing_1024.png`, `ui_first_hour_dialogue_1024.png`, `ui_debrief_1024.png`, `ui_gene_lab_1024.png`, `ui_memorial_1024.png`, `ui_field_notes_1024.png`. The uniform scale makes small labels and hit targets unsuitable as proof of a supported minimum.

| # | Scene | File | Bytes | SHA-256 |
|---:|---|---|---:|---|
| 1 | title | `ui_title.png` | 469614 | `f33c18e170c4113d9bfadd6dd1687b194b636c4d2b360fd60dd6703f8a84b9b3` |
| 2 | title_controller | `ui_title_controller.png` | 474130 | `5e83a3ffc3193e6423658923ce797bc6c80a359d9862879bbea7366d049333d2` |
| 3 | title_hover | `ui_title_hover.png` | 469295 | `eff1c4aee720c114ca5f7b932620bbc66e5900f217e4f0be019208ea5ad68c08` |
| 4 | colony | `ui_colony.png` | 886854 | `9cbc87a18eaf3708ea5cbafab45d5b9af0441fc6514f215777f2b749476f7900` |
| 5 | colony_utilities | `ui_colony_utilities.png` | 267807 | `099b0e82006e39f4a1bf841da25464d06081a1a9dde5f3618cdb8c8847baebdc` |
| 6 | facility_upgrades | `ui_facility_upgrades.png` | 297493 | `2b4a509c744db1f7833a67b73a10b6d8f3795c10e00a7af16dd4e1df0b6ef915` |
| 7 | settings | `ui_settings.png` | 231984 | `7cd62d7b3db59cc237fdd89bf326969d9f858730f78cc8dc01ff5a0dfecb325a` |
| 8 | field_notes | `ui_field_notes.png` | 184580 | `1dab6a36779c371547239b6a26d652b3b2c60a929c329ec49fa1db7861be6036` |
| 9 | memorial | `ui_memorial.png` | 196970 | `535ea8cedc545bced12fd8dfe2766ce7ee955661adde73c59fc74fa8d4b4635b` |
| 10 | memorial_page_two | `ui_memorial_page_two.png` | 138286 | `6549c5feb3eda95253e77fe2bdb77af0117a55d89c39c095e3c3f1bcbac92009` |
| 11 | first_hour_dialogue | `ui_first_hour_dialogue.png` | 628681 | `a26374d4050749fc5d4bd3450001e355f9ab603838cc518beff2973ad9b00817` |
| 12 | contact | `ui_contact.png` | 186567 | `cd8c5354f36d5b83eb21d463023c8eb35199d69f4a5a4d4c62ce6efec52a5efe` |
| 13 | contact_gear | `ui_contact_gear.png` | 257811 | `e5398488f8cb90733040da0fb40f99e8b65b1df23f4f9855da51476aab0420c1` |
| 14 | contact_event | `ui_contact_event.png` | 173473 | `ebfbda8b0130678921e2e8c4f15331f55a7aa7594975cbb927b8454e5c2d83ad` |
| 15 | ninth_recruitment | `ui_ninth_recruitment.png` | 927539 | `3d1585ef55c7ecaac9f7864714fe1d6ef77aa0fe6915212dbd2851c2175f350f` |
| 16 | outsider_arc | `ui_outsider_arc.png` | 212628 | `22f09ae700e044f64623c4d30a845267f24bacd1d3f17b1eaf6f64cc10f1066b` |
| 17 | adaptation | `ui_adaptation.png` | 924147 | `2e5d8e2002711f6d61593c46e860bed0e364fb289aea24f8df5b598c17e40a0e` |
| 18 | gene_lab | `ui_gene_lab.png` | 202937 | `bc0c520d8a468f1541a292fc565ebdc59b8995d7586274d5b2e2523d8cfe88bc` |
| 19 | evolution | `ui_evolution.png` | 253154 | `ca64ee0b0f46a9af3376b31f7bf1cd38bfb1d836d2e285e1ef104e57277e634b` |
| 20 | mara_evolution | `ui_mara_evolution.png` | 196715 | `0c6899da92e6effbab366a751c0593b7861eb4af8d50f1d4b5a0015c76bf037d` |
| 21 | ilya_evolution | `ui_ilya_evolution.png` | 196798 | `dc236a769f4eab648f8eea9950da4e871b6d667063eab071825910a9d9c90865` |
| 22 | sol_evolution | `ui_sol_evolution.png` | 191311 | `6db77dc90edcffa6a6ce71d01761379c80c3c56595116fdda72973b5c1508bb8` |
| 23 | nadi_evolution | `ui_nadi_evolution.png` | 201835 | `82384691439f11af6aca835fae12aa178a59155836f79a07c3d8357ac90504c9` |
| 24 | escalation | `ui_escalation.png` | 928333 | `db1dccec6ce9990a5308bfed32b038011f024b7514a9da826e7396bbbee9a224` |
| 25 | escalation_operation | `ui_escalation_operation.png` | 250199 | `d83fe5987b0fbeccbc769b52dc5eb1a62a25937300c1b13f1954e50e6b451ec9` |
| 26 | escalation_response | `ui_escalation_response.png` | 213198 | `e96c2035f7fd9e73326685316ce95fe96fc070e013913e121dca6b7d5288ea70` |
| 27 | mirexis | `ui_mirexis.png` | 949030 | `0999be2db8dc8d1adc56880525f015212f18d4fda6e2b5e584646790bf093d08` |
| 28 | mirexis_path | `ui_mirexis_path.png` | 192988 | `0c7be531d4f8512a8c45e4d75420233ec39a52cb66dd834f0e9ff4b98085f881` |
| 29 | redoubt_end | `ui_redoubt_end.png` | 948956 | `da5a0517d7ebd8a34ca3df2cbe323ee53ee4a7287539ff2e11e5bbedc324cc46` |
| 30 | colony_legacy | `ui_colony_legacy.png` | 170312 | `a55076a86f9f8b84810c43c6ab415030713a60b3165278f7dba1e91ccb8a5afd` |
| 31 | commonwealth_end | `ui_commonwealth_end.png` | 957592 | `261627089745514d8cec6912e139ef898b113ec2f4530bfeba6a03e10b38bd4d` |
| 32 | threshold_end | `ui_threshold_end.png` | 958415 | `8a2c1439956a49fd1cdd8b87bf919d649e98a307e795a615d3588384d0081f58` |
| 33 | finale_debrief | `ui_finale_debrief.png` | 242655 | `f7d180df248997ee66be6817c67382580fd274aef1af2ce776fef492e3f5acfb` |
| 34 | adaptation_operation | `ui_adaptation_operation.png` | 226849 | `94906556908c8074f7ec509ad08bd90c930ecd1d1e04a31f12a17fe0fad50a3b` |
| 35 | glass_nerve | `ui_glass_nerve.png` | 1172248 | `aa4f644a47382665b06ab2c17081635a65c8cde229b1f01ab0442069b620f7e0` |
| 36 | three_knives | `ui_three_knives.png` | 1180225 | `207d16c5d6891c5d32bf2c6a910f3cf8bc245545d0719a1ad53d4ed7964998b8` |
| 37 | reinforcement_warning | `ui_reinforcement_warning.png` | 1180487 | `80067fd16bf2728360ab4208a244b8eaff8605b5be3c7eb166534e0861aa9799` |
| 38 | line_formation | `ui_line_formation.png` | 1171427 | `741164ef78beeb525426ba0f8f97ce30486ca9cb55c00009282cac4201243ee9` |
| 39 | thin_shelter | `ui_thin_shelter.png` | 1172740 | `a68dd1686156d701a03a620e60a22a3f7c354d442cd098eb3492fd1e0361fad7` |
| 40 | breakwater | `ui_breakwater.png` | 1167914 | `2f6cdc8f6694bf8a759a1cf2ad358d2b4cefd0fe2e06ca365c5cfaf7b1d4353e` |
| 41 | false_heart | `ui_false_heart.png` | 1173299 | `a6083ab84e1293d7dec3196b195809f4317519b242525c925469591eb190caa5` |
| 42 | live_wire | `ui_live_wire.png` | 1177976 | `747e97b4faca6a3bb0db03984338f0078ed648009217a6d37480a8520c83e1f1` |
| 43 | last_wall | `ui_last_wall.png` | 1172478 | `de9f788c72bf39d550e3a1baa80abf0f98d336746bc0485e52e65d2f98fc76e7` |
| 44 | root_choir | `ui_root_choir.png` | 1175141 | `bccb8bff74db7db77215cb0143112536a40c6f94701cd2519304cc3c69fb6428` |
| 45 | door_of_light | `ui_door_of_light.png` | 1169985 | `54b364d0816d5fb9ff5c0c7aa0404473e7ae198fe87b9beb9a6a0d8738dfc1a4` |
| 46 | damage | `ui_damage.png` | 893205 | `60a1dbd0725ba0607bd4ae5c78190cf1ff40d31545336935615ab8ef2b274a0e` |
| 47 | repair | `ui_repair.png` | 900197 | `daa6309102968eee5641332a74dc004bd9756269457779024901977596cb5090` |
| 48 | power | `ui_power.png` | 891455 | `6d769ed1bceb8e47944d0917a335789310c6a17f3acefeb2f3791b6f5fdc98c4` |
| 49 | construction | `ui_construction.png` | 891280 | `046a80f1056a34299426f6807be6f8fde7140dd750d4c18183ccd930dac47395` |
| 50 | research | `ui_research.png` | 160536 | `32717d7d71402f297463db8cdd6df1515b9e3164d87baee3d2d54384a584f4b6` |
| 51 | operations_status | `ui_operations_status.png` | 161485 | `0d0457199706e7339a99d8cf6798b320297c0cf970c8df2a2173a357a1bb008a` |
| 52 | roster | `ui_roster.png` | 216498 | `f13834ad8606014af40f65641c915538b0b6521814397a90b338f4ef2cfef68e` |
| 53 | roster_techniques | `ui_roster_techniques.png` | 191041 | `bf56c8fd776c8c40a69f558ecb9a2908cf4dc7d7b6392186ea6d8747bf26cb82` |
| 54 | roster_equipment | `ui_roster_equipment.png` | 256462 | `8e44476fc789a613d30d1d0746d55d02630047eaeae6f615ebacbf744923001b` |
| 55 | recruited_roster | `ui_recruited_roster.png` | 253486 | `be7afb090918ce735521e481b669561f89d3a5e1c43e90331d741296832418c0` |
| 56 | ninth_roster | `ui_ninth_roster.png` | 249605 | `f9a0d8b12c6b6b5663551eee4b6542239cc59b97135ef0d3d73709e2afd356e0` |
| 57 | roster_info | `ui_roster_info.png` | 171384 | `9fe1de3c99e925a651e7d6c5baae8aaa3fc8bb7a8e11a60d54172ad52eb8c469` |
| 58 | recruited_gene_lab | `ui_recruited_gene_lab.png` | 234628 | `d9d2847a0c4c449fc5c3ca0861800ae9e3559d0b9eeabd6953fdac36b86d3708` |
| 59 | advanced_roster | `ui_advanced_roster.png` | 222499 | `35733248f9e3be838a020fcbd3e33186e671c2af9e8ec4805c4e14b08e15dd86` |
| 60 | relationships | `ui_relationships.png` | 214684 | `39baea7822b9744e28509389eb32831c3064d93902ff9637af79dba3904c32a7` |
| 61 | trauma | `ui_trauma.png` | 222429 | `053c7c19e293131711aa3b2d847683c7885888e8ce70cc3dc67bd90ac59dbcfe` |
| 62 | bonded_briefing | `ui_bonded_briefing.png` | 242648 | `3c8740d05e75b29d0a786d26cba1becd19c07ab5bfc2c6403d4398d85e4d24c6` |
| 63 | legacy | `ui_legacy.png` | 219161 | `a49b59616ece59f8f75b1656e8e8ca182104fc39b94de326e5cc4728998051f5` |
| 64 | briefing | `ui_briefing.png` | 253591 | `77b7524878a36ac9d8e39350b4144568cdbbc394ffe478d2faa45b3d8845901f` |
| 65 | recruited_briefing | `ui_recruited_briefing.png` | 260739 | `a50698361db79c96e37389e0620926846bf7f2557b0a8b5566b03a820e251531` |
| 66 | threat_briefing | `ui_threat_briefing.png` | 225696 | `84b041d23081bf82968ae56d9e43b308cebb5eb071d71c5f7a5d40acf30883dc` |
| 67 | loadout_briefing | `ui_loadout_briefing.png` | 240815 | `f6533e55ccbbbd58e831c161caa00a38ac22fad4b4973bd5931fc012c691b588` |
| 68 | pressure | `ui_pressure.png` | 248075 | `beacebe0969a41704d9d311306604206d1e7a01b08f1781337b2eb81adf34d1e` |
| 69 | gameplay | `ui_gameplay.png` | 1640819 | `5df94791a195a45b17a8cdf81eae0e82a922c674da5af7037f2b3bd513e9f4bd` |
| 70 | tactical_utilities | `ui_tactical_utilities.png` | 700925 | `addfac34182425abb0a912ce55be80b9a846c8b16925a81835d2cd47de383fb6` |
| 71 | first_hour_tactical | `ui_first_hour_tactical.png` | 1646331 | `9a96ae5445f6cd021b2eb359474ac28d765a6eab6574be6e7a5503baed59af4a` |
| 72 | first_hour_attack | `ui_first_hour_attack.png` | 1615204 | `52a2e3f1195bec5d0419a5164124fef36acb01b3c558cbd772fc20d07f832502` |
| 73 | first_hour_enemy_phase | `ui_first_hour_enemy_phase.png` | 1653888 | `471accba44cdb93b6574c2ffacdfa511f11f080b193f4eaa1d3481c755af614d` |
| 74 | first_hour_objective | `ui_first_hour_objective.png` | 1597534 | `0353e8f9fbf9fa7b3495122ff1e3c8f18303b129b6f5147f72836d0db8599694` |
| 75 | first_hour_replay | `ui_first_hour_replay.png` | 1569900 | `11d480fac044385a22c8abb9ddddce638edea1283b42864c0356cafe9c01c868` |
| 76 | first_hour_ability | `ui_first_hour_ability.png` | 1180335 | `684a6cdb356d6df5fb7851a6c95684dc2bf194dbfcd91953ebc96fa170c2ae7a` |
| 77 | second_operation_tactical | `ui_second_operation_tactical.png` | 1622036 | `fa1459b5ad74116e260f08a7f4ba5b69d69c1f14210725349286675d793ee9d8` |
| 78 | overwatch | `ui_overwatch.png` | 1173670 | `97de061dfed2b4fede4cedcd97069413099ad53e78a9d03d2ddfb6e0d398fb49` |
| 79 | brood_ability | `ui_brood_ability.png` | 1180486 | `e3b81e22482bd90d0bab0e0b2b0d1a9fdaa2e7364b67835ec8f9db8cdfe2188c` |
| 80 | directorate_ability | `ui_directorate_ability.png` | 1188168 | `95d721d35a9d362c59b8876fdaeefff22f75d59422ac0574923f378199abd56c` |
| 81 | ascendant_ability | `ui_ascendant_ability.png` | 1184400 | `3e4bf6efe9b04bb306da3bf99c8773f433060f24bb537f7b9988ce9991d27b7e` |
| 82 | hazard | `ui_hazard.png` | 1188889 | `151cb11ec49a1d806d6334520ae282a9addfc7c9da2c3aefcaf28b60f52687b1` |
| 83 | intent | `ui_intent.png` | 1772530 | `a77d8d79ce7bf53bf1605dfc5f250d36b8461e48a7a5a20195e66c109d60c68a` |
| 84 | action_preview | `ui_action_preview.png` | 1156998 | `f549b5df43f18a8a79619e965185a7970510d4fffd00c37ca6d3c6f2eedb7aeb` |
| 85 | movement_route | `ui_movement_route.png` | 1631757 | `9c3e1e34605cb4ebc2160d6dfc9890cdeac29acf8152d8352c960983f0839871` |
| 86 | cover_edges | `ui_cover_edges.png` | 1640527 | `c496aacfb06a6f30ce2324dcbd0f772e124695bbaf37ef2ca1931113679f2306` |
| 87 | invalid_command | `ui_invalid_command.png` | 1634176 | `ae9e2ea80496bbcca209d75d801f4052dcff53b5ba6507865cd8a2d31ae3b7ac` |
| 88 | valid_shot | `ui_valid_shot.png` | 1607366 | `9c2217a8fac79f02da8e4f98d94eacb77fa2c0817487d880e629523c17de545a` |
| 89 | threat_range | `ui_threat_range.png` | 1635899 | `5837b1670f35a665c5db60abd31372174b68c8580356fe5f6235f83f26242bf6` |
| 90 | danger_reach | `ui_danger_reach.png` | 1633130 | `2da4f770cf70a16750d97a66ad83257aa48932916421276b1c67ec7036563c4b` |
| 91 | help | `ui_help.png` | 584843 | `63953753d8f7469d43eae63dca296ceefe510dc5322300f0d48dfbef331e6e77` |
| 92 | first_hour_guide | `ui_first_hour_guide.png` | 238355 | `c73babdbe0bb3d6f0b42756bd6b46d195c828ce63b2c79057b9e382e612b862f` |
| 93 | first_hour_return | `ui_first_hour_return.png` | 886462 | `cf36e580099c0868245193d67f73cd9620e253dd0e0451ef7fc4bc558cae6f93` |
| 94 | first_hour_promise | `ui_first_hour_promise.png` | 890277 | `def7c6df152bff743c5e02b5a0e636aed297f574a99042fce6be3342d24ae100` |
| 95 | first_hour_operations | `ui_first_hour_operations.png` | 929084 | `9e196342d32ff7359925da263243084a8adf133f3907371a4c2c2a135fe06d02` |
| 96 | battle_log | `ui_battle_log.png` | 709782 | `7ac5df148bfb5b04642efadcfa418339304a2129732593f96171def52d28d315` |
| 97 | combat_feedback | `ui_combat_feedback.png` | 1639975 | `8da10aa4a3fde9f710356f339aa057e139b524c0d3749cc2ab079e8f4c05361e` |
| 98 | phase_replay | `ui_phase_replay.png` | 1560820 | `5d5b06b84d36e26375f9f41b4d42e10516d26b52c709de431e7e81d5da53e11b` |
| 99 | end_phase_guard | `ui_end_phase_guard.png` | 1640806 | `e887b9e381c2887399bce424073b86c43724eda4df58d36a8311da24737452c5` |
| 100 | readiness_markers | `ui_readiness_markers.png` | 1176013 | `88732f381543d869cf74e969ceaacf77a8eedb99891a31ac54db72534b924525` |
| 101 | vitality_markers | `ui_vitality_markers.png` | 1692394 | `ad87b08efd5a4b32784dfd9f55ebdc8a1f834072d0cf3bf3f3d6e26a6fae50e5` |
| 102 | extraction | `ui_extraction.png` | 1719311 | `f8fcc0cc1df2c04c63401f5b80dbe45d430028ac3b6769efa071ae9e2da727b5` |
| 103 | variant | `ui_variant.png` | 1580725 | `e66e5f218afdc9014c7a041fd3dd6c256dbfe99e910bab7450b1a9d5d3dfca03` |
| 104 | sporefield | `ui_sporefield.png` | 1180025 | `5782a4b404f1af6726f6011d3c9c7057556e6badd4bc8a491534deeb2943d37c` |
| 105 | vault | `ui_vault.png` | 1174664 | `b33e645cd42f84d17f7d99215ffccb63fdc8635d36b1a28dec685e36d62b6137` |
| 106 | black_channel | `ui_black_channel.png` | 1185757 | `e5c3712dd04688b8731e2d91579a6ab254bbd167f0f14e7e9fca430c4ad29cc1` |
| 107 | living_chorus | `ui_living_chorus.png` | 1184435 | `636ad66f746aaeb3997b711c37d9dfdfdcea72e2a9daa8caf660187ad19dbc6e` |
| 108 | open_circuit | `ui_open_circuit.png` | 1185790 | `2c588246f881f00d65fedaceca40aa5aaced92dd0ef185675bda25f54a291d06` |
| 109 | trace_active | `ui_trace_active.png` | 1186777 | `be8f55ad61b3f510e87556c71dbd6a9f137094bbc1099642f27d38a4067b93b8` |
| 110 | equipment | `ui_equipment.png` | 1062350 | `d25abbe8776610be1d6e2bcca8249be31b205ef5c755e1a13afe65623dacb21a` |
| 111 | ninth_resonance | `ui_ninth_resonance.png` | 1070876 | `346a01cd8f68513e13840f85fd76de4bac644b5bf772d675ff99b16b8129edb2` |
| 112 | weapon_profile | `ui_weapon_profile.png` | 1170826 | `ccd849a21ff0b31d105384f54353eafc219dd0769a6874696f83e7260310bb40` |
| 113 | class_target | `ui_class_target.png` | 1061371 | `d756be2233f393c6556c38f768bf129bc220554454d55e49bb7b02b03da8a235` |
| 114 | breach | `ui_breach.png` | 1931936 | `ac2cd7b000b2e7656cf86db2819470c8fed9f3d2d8afd91d8a8bd7d0df6a09b1` |
| 115 | debrief | `ui_debrief.png` | 265541 | `37a6939c55e6dc90ae320e96cca40ff4f25952dee5f7cb6e1ee5f4be05aa4f8b` |
| 116 | trauma_debrief | `ui_trauma_debrief.png` | 251041 | `0c6285789e515160dcf520c30cb696fcc41091a4b6574e45583be52c7e96d2f6` |
