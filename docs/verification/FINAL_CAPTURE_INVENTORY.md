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
| 1 | title | `ui_title.png` | 441382 | `73809eb66e1b98b672d153d0f58389cc94a03a40bc1d5e594bb350d94c5b241c` |
| 2 | title_controller | `ui_title_controller.png` | 443843 | `157f42abc431917d32605da100c0f246b401f18c2df1aff34bbb40fb0d540848` |
| 3 | title_hover | `ui_title_hover.png` | 441360 | `bb170f8e7c94033f52d5cbaa5c5eaa3d402fe66bae06a846d08d8ed813c6cc60` |
| 4 | colony | `ui_colony.png` | 885123 | `8788f798c5f24e8b9d95bba1d7b99518a75e6d67d2631cca148343e3dd2b8645` |
| 5 | colony_utilities | `ui_colony_utilities.png` | 275453 | `1e7314f13658ddf18dd295700ddeea7ce54854953ef21328501e71772e4e058b` |
| 6 | facility_upgrades | `ui_facility_upgrades.png` | 693909 | `4182f51bb5f310d1ba7be1ccbf467a2b69ce5d975db0de365eafa9e003925812` |
| 7 | settings | `ui_settings.png` | 237114 | `5be2f0517b3922acfed0074a27c89f417baa68ff18b03854c2421f73ee586975` |
| 8 | field_notes | `ui_field_notes.png` | 130762 | `a421e67df82e0fa604d5debf9ab2fa557f01ffeb51d914083adf0d0db5272340` |
| 9 | memorial | `ui_memorial.png` | 174627 | `d2d78902ed5c8ca223f38cc91620951e13c266d78cdad54cb5f92369cb501a5c` |
| 10 | memorial_page_two | `ui_memorial_page_two.png` | 128174 | `8bd2512997673fb6b7511197df92871566f068358cda4c34ea059da9effb5681` |
| 11 | first_hour_dialogue | `ui_first_hour_dialogue.png` | 742268 | `e88d72951692e170cca7bf5357dfed4d565e7e31d036216ccb4c45708afae29c` |
| 12 | contact | `ui_contact.png` | 942495 | `9f12789bb542db704b4c225449e67876f9ce913750df35996cf517df82ae7ae3` |
| 13 | contact_gear | `ui_contact_gear.png` | 258977 | `693832186c54de0197d2bf7666569e3eba2478e8fa65ce75efd55e4412e0e9b4` |
| 14 | contact_event | `ui_contact_event.png` | 929039 | `8e6bd02bb3beacdda7f50cb4049fe9d2db0f1262b8b20263ad3fd6815d11992d` |
| 15 | ninth_recruitment | `ui_ninth_recruitment.png` | 908885 | `73499d1bf663bfcf5f87acb554b7d0ad0b2371e5db2fbbd384638ac45c5e1593` |
| 16 | adaptation | `ui_adaptation.png` | 903981 | `d61b6a5c9a8c8239f573af50475fcfc1effbd7e7600555ac9feeac7224688a81` |
| 17 | gene_lab | `ui_gene_lab.png` | 182135 | `383b60cb4148f07415865dfc64677371d4a4ccbaffe740eef890fb5c0b735385` |
| 18 | evolution | `ui_evolution.png` | 254658 | `1d87318ff82b1dc0ae1eaa6d8366e176150cfba9ae323e3ca8d7da2173bc9f8c` |
| 19 | mara_evolution | `ui_mara_evolution.png` | 180425 | `36aeac0e75ed9e988f7fd2b65dadff0d74efbf66b0ad347f2068f4516c580c1b` |
| 20 | ilya_evolution | `ui_ilya_evolution.png` | 180215 | `c7e600f48fabf0363275cd6a41eaa9af3ee22a42c1a10339eb97d6d8d58dab9d` |
| 21 | sol_evolution | `ui_sol_evolution.png` | 174924 | `d62ee19981a701bb8be3ccea1a7c08f55304fa193e8e14ad22977563030d0eb1` |
| 22 | nadi_evolution | `ui_nadi_evolution.png` | 185539 | `e4985cef48b0ee9eeb3a2a7a6b9419dee5dbe797b60b7912fa10c6fa75aa5eaa` |
| 23 | escalation | `ui_escalation.png` | 907343 | `977fe444219932e422183c667573d7e764422069811ffca3ed6df0ffe7c678b7` |
| 24 | escalation_operation | `ui_escalation_operation.png` | 204968 | `33652dd25d86b235b3f01e557477024c1a4df862d215a9aabcf0ab9a3fbc6396` |
| 25 | escalation_response | `ui_escalation_response.png` | 949279 | `d59a4707101040ffe9b7c6618c5ff9d12538fe09ad8eae14bdd31b850a567dbc` |
| 26 | mirexis | `ui_mirexis.png` | 949767 | `e5a8cfcc8ebe71814f85f4d06a4845736b83802ad59207093666954f3fd5a552` |
| 27 | mirexis_path | `ui_mirexis_path.png` | 909982 | `883805ae8f4a3b15eeb43dae622c36dce764080ad95d91f8a739cccf3020cce5` |
| 28 | redoubt_end | `ui_redoubt_end.png` | 930945 | `36d3ec155710c022fc3a832163ac9b71a621db50d97e0eb7f1871f95d3296838` |
| 29 | commonwealth_end | `ui_commonwealth_end.png` | 939271 | `4f4f330efd2d3b93ca3258bd3e00c891f5ee15f0f15a2f9c3b394399961804fd` |
| 30 | threshold_end | `ui_threshold_end.png` | 938673 | `85b98410e871f48ce1d61cd6ecc18ad2b8384e58dae86ad3c20eb8c94bf89b17` |
| 31 | finale_debrief | `ui_finale_debrief.png` | 197645 | `b402a19906425a1f4b7c7afa28a02e8fd5fe46f4cd03c8a6cd085332e4306f6c` |
| 32 | adaptation_operation | `ui_adaptation_operation.png` | 190539 | `e8369678f7e4e36d17c92bf751af4df25bbe91c249eb270bed75c978ed7f6a06` |
| 33 | glass_nerve | `ui_glass_nerve.png` | 1157792 | `724a9bfc3a3ab4a7838106f0a7bcf8f8eeaac1970221b0159879064fa058fe98` |
| 34 | three_knives | `ui_three_knives.png` | 1165388 | `bd43de5bdfed7850e56ab132a440d30b1e5ce6fdc61af1ab5e84dd02f2ecedce` |
| 35 | reinforcement_warning | `ui_reinforcement_warning.png` | 1165652 | `6d62310d0ee8b25a8e65256b92e16ad4fd450c99ec715c0c1018a5ea5d966701` |
| 36 | line_formation | `ui_line_formation.png` | 1157362 | `6965111e64e38e6d742fda05a245e3164304001649a7da7c583f40d9b0de552a` |
| 37 | thin_shelter | `ui_thin_shelter.png` | 1158367 | `de4efb3b1dc1e6fb1dbfda454d0782b88f80fbe2ba3c8d787a2ba570f0eb1cc9` |
| 38 | breakwater | `ui_breakwater.png` | 1153780 | `aea6ecd01d3df4f68973bb1a2952abb83c75279968d90318bbb1814f8d599ad3` |
| 39 | false_heart | `ui_false_heart.png` | 1158954 | `263ba64bcf3491a2fcd1c433404d9a9f378d017b85458e81af2f487ea40a0fb0` |
| 40 | live_wire | `ui_live_wire.png` | 1163704 | `2fbb0ac0458647469e30a2158ee486f1e0de910bb277a87bb8cf130ece747823` |
| 41 | last_wall | `ui_last_wall.png` | 1158254 | `c3222ab66a32e7ffcf124d72a11fa8065e99c7b3326110aad3c78321bd88c5dd` |
| 42 | root_choir | `ui_root_choir.png` | 1161394 | `974b001edc6981e75e6244cd437d8c21d23de3cc894bcc9fcea3e9d79784d262` |
| 43 | door_of_light | `ui_door_of_light.png` | 1155280 | `23a61910e0dcf39164311bb524f6e24efaf3bbd4abb83550df52281c1561ffd5` |
| 44 | damage | `ui_damage.png` | 889734 | `f0d48185ba91ab100abb934f3957b8346436cb76e7b814f23a24a0f1ad42af90` |
| 45 | repair | `ui_repair.png` | 896632 | `6c5fd99addfbc8ead805cdbc3ae1cfc6b327f7d3094b102e5f3bf26843247411` |
| 46 | power | `ui_power.png` | 887994 | `3fe7a119607217e8c4dfa9c1c564e96d0974e12a9d397f6a4b262487db542f44` |
| 47 | construction | `ui_construction.png` | 889877 | `2a4214fc100f94099c37d94434b5ce600756909cf9692083affa8d1a810a644f` |
| 48 | research | `ui_research.png` | 921086 | `fd38db10057758bcecf9b10c4bc8c05ce4d9747120f0660d627f02a4b754aa99` |
| 49 | roster | `ui_roster.png` | 258000 | `b4bba9e8888d3cb1f43c4b2ed9259e44242db4f4d6bbe1a2ec2e4a494d21bf87` |
| 50 | recruited_roster | `ui_recruited_roster.png` | 290788 | `eb362b869f614591ee340e942aa7e6c25a5378777c03a5b8a42e75b4664b8b87` |
| 51 | ninth_roster | `ui_ninth_roster.png` | 289169 | `35c966a8366b3d90a75cc9225c7896340566d2e6f1ac8c1912b015e59ba59ee4` |
| 52 | roster_info | `ui_roster_info.png` | 300189 | `12e63a55f009f85ab4f93128fecb3d8524aa421521b8aa919040284fee31a760` |
| 53 | recruited_gene_lab | `ui_recruited_gene_lab.png` | 210335 | `6eec5f3e8571fb258ba8d792ef3992dbf271d82e85f2b1b5c7a65a32664ed81d` |
| 54 | advanced_roster | `ui_advanced_roster.png` | 257844 | `b48861b11b0b7528f56862a9240fcad4a1e3b678a398df940de893d2f9bdbb87` |
| 55 | relationships | `ui_relationships.png` | 259987 | `8c017f5a68dc03ada3a254f175402ad40d9d282edfe50813a8af8aac1404feb8` |
| 56 | trauma | `ui_trauma.png` | 262017 | `bc7cc5f2606c04c84ac76ea9c0ca7c7104c9359cd94d184a72b4cf24eecd4d58` |
| 57 | bonded_briefing | `ui_bonded_briefing.png` | 200342 | `a188b0e6553c3bc1d591fbb4d7c114bda5593bd30035bdecb8c53138623b11c3` |
| 58 | legacy | `ui_legacy.png` | 258659 | `f5b783ee6e13aa65045c05ffcaedc7671794e98b32c16e8d14d78e1178694fb1` |
| 59 | briefing | `ui_briefing.png` | 209500 | `408c3f34c7dfd460c8a84c4a8ba81364260912cb78b63e339b9f60aed0d35637` |
| 60 | recruited_briefing | `ui_recruited_briefing.png` | 211760 | `1f0bbea70d734d410dc02741c50cfc85f822e7c9a5659670a7a2cc14c2bb6a32` |
| 61 | threat_briefing | `ui_threat_briefing.png` | 190416 | `8aedefc618c92e04bd7bbae8f02284ed3ea7df9345c7e3649b608f3de94552a0` |
| 62 | loadout_briefing | `ui_loadout_briefing.png` | 199328 | `0f89fd076bee25619ab1643a72f6789ac072acfa9f66db2654e97e10e5eb5840` |
| 63 | pressure | `ui_pressure.png` | 204604 | `98fbdd6e1cbaa76adc84fb0c474bf1c8d00d39db42996e56f28e37ae5eaba51c` |
| 64 | gameplay | `ui_gameplay.png` | 1637016 | `126a92a0c0497c833034d21ff0b85970e9e27faffb9b1c80ed76a09d92874b59` |
| 65 | tactical_utilities | `ui_tactical_utilities.png` | 698812 | `493293c830f4797f4eef3d8f69ac6a4852d5729b073d36a32337d72f8c37a28b` |
| 66 | first_hour_tactical | `ui_first_hour_tactical.png` | 1643843 | `b59b6e518e84f1c3fe97d90c2380be7b5d9b6e8b25f695f432a5e6e44e78dc09` |
| 67 | first_hour_attack | `ui_first_hour_attack.png` | 1608952 | `3c2629e412134c274fbe493f11ceb2e4593c9e2501675706276b0a4729827215` |
| 68 | first_hour_enemy_phase | `ui_first_hour_enemy_phase.png` | 1651475 | `898d74bfec6b355a3ab728e847c315fa2e2962dff5bf1331836c636afd792df8` |
| 69 | first_hour_objective | `ui_first_hour_objective.png` | 1574596 | `4f700ad3614d2332f3ae074ac2f14e724a78756c6c2e2d2dda57ea8fc61ac969` |
| 70 | first_hour_replay | `ui_first_hour_replay.png` | 1564436 | `754b3c0023052f722ff1a2c37aab937df97524dd0ec4ff05f3afd9768c13d46c` |
| 71 | first_hour_ability | `ui_first_hour_ability.png` | 1166700 | `18c6f9b6b9233114a32cce9cc1b6cf62d77fb0421d5c1264441843e3d579f0d5` |
| 72 | second_operation_tactical | `ui_second_operation_tactical.png` | 1614103 | `d89094979a479113335a1d11364b9196148cff0ee0071f5b158d84294a97d84d` |
| 73 | overwatch | `ui_overwatch.png` | 1160612 | `d289343022c23ee43b1fff866514e3bb54d412a137cb2b1d2861860745471cb7` |
| 74 | brood_ability | `ui_brood_ability.png` | 1165327 | `6f4acf90191f0dc881ffb72695dc6a9ed004ba38663beef716276d1803423b3b` |
| 75 | directorate_ability | `ui_directorate_ability.png` | 1173524 | `01b2bae6c46ce7d1d0b2c4c97948981fd021bbc73514972a77f0af105338de78` |
| 76 | ascendant_ability | `ui_ascendant_ability.png` | 1169013 | `723145eb0dbf4212d118144f142717ef213cf35881d4511521fc9ecd6e81963e` |
| 77 | hazard | `ui_hazard.png` | 1174968 | `229214797df741927ebd514d6e6c6bbf8eed11d59c8ca810770037b886103de0` |
| 78 | intent | `ui_intent.png` | 1757826 | `e8177b8dc3680edf5d5517d270d283067c915dd556491884168074e1d19901d9` |
| 79 | action_preview | `ui_action_preview.png` | 1138006 | `6b08c6555051dfe6de8fbaf1e20613c1d3631c20991bb656bef85ac155df4807` |
| 80 | movement_route | `ui_movement_route.png` | 1627758 | `8e88f23a8259aa78fba8d5dbdec0c611ba5f2a3caa7d9db5e79ef775516bbdc1` |
| 81 | cover_edges | `ui_cover_edges.png` | 1636947 | `cb5f11b2a07265d2604cd128f02f9262e4ab2b30b2c67eb98a0437a1cbf6ba26` |
| 82 | invalid_command | `ui_invalid_command.png` | 1630477 | `bcac42b5b0da09888ac28cd6dff921a95c3ef5d39af8676dc4a3c83aed408abd` |
| 83 | valid_shot | `ui_valid_shot.png` | 1600612 | `5052571dab5d208d5dd0e25e5e95fa1b949197b932b341c81c21013a3c01d0a6` |
| 84 | threat_range | `ui_threat_range.png` | 1632495 | `b0c62edc6c5483d096ba4a44107c4eacafb853b1620b5058a233d73764d07efc` |
| 85 | danger_reach | `ui_danger_reach.png` | 1629838 | `43261f426c8a1f8f6e5bdf999f265daf7f384d9158a3de993eb40037a9e520bb` |
| 86 | help | `ui_help.png` | 573165 | `191dc56809a5a6e38f3a4ee5ae93a01a2c4414d578e9dc5e177d11bcf880ad45` |
| 87 | first_hour_guide | `ui_first_hour_guide.png` | 227465 | `ab11e5ca8e2ba5367063f4be271540794ee7f4e58c68045c14cd38e6f7bbbc1e` |
| 88 | first_hour_return | `ui_first_hour_return.png` | 885187 | `91ef421e13b610d23848400ea8f80b97766512e94ae754b72524f84d107fb19c` |
| 89 | first_hour_promise | `ui_first_hour_promise.png` | 887424 | `946e28c0d76809d57915e61b324534495153e55b8285bfa8e16504086e7775fe` |
| 90 | first_hour_operations | `ui_first_hour_operations.png` | 929785 | `326415cce120e7e27b958a1ab0974aee6e0ff2c31718a5f93630067d388cdc43` |
| 91 | battle_log | `ui_battle_log.png` | 691378 | `a3edd720a13e4dfbc73700806063e4d3687eb2604f43e4256280d706107d3806` |
| 92 | combat_feedback | `ui_combat_feedback.png` | 1635988 | `e9d9a9cae997f33a450f3767201dc4afea46a77220a6c18d9d3186d0f1193c75` |
| 93 | phase_replay | `ui_phase_replay.png` | 1553996 | `159479cf3f6fa4b10d21f2919cfd21e3c1ea89c979db111c7d79582e2ed55473` |
| 94 | end_phase_guard | `ui_end_phase_guard.png` | 1637002 | `7e8ac9e398817847f1e638a3ca049bf4c4453f78104b245c178d08649c6c43f2` |
| 95 | readiness_markers | `ui_readiness_markers.png` | 1162974 | `ccadc30524351106c99a67198167a0c07f0dd2ac5675b1261c3a3342d1badce6` |
| 96 | vitality_markers | `ui_vitality_markers.png` | 1678564 | `554df77357b536d87390be67da490a69467d4a20ce9eea62eb63fba8346a2ae8` |
| 97 | extraction | `ui_extraction.png` | 1702524 | `d1ff95ceb8b957a8d76cab7fc9dac847566cb400aeed56b4b09eb5f1403ffdaf` |
| 98 | variant | `ui_variant.png` | 1564931 | `3ef5e15077efebdac4ceaeb1ad54be1898b518e626a7f6d367eaa78b745979b3` |
| 99 | sporefield | `ui_sporefield.png` | 1165971 | `ec38c0ec8c9356467a4c22fb2e0561caef26a8e2289a6ca117137926f774f5e0` |
| 100 | vault | `ui_vault.png` | 1159627 | `8cf41adc036d53d280845c63511a539d2443a2079c0c7c1b6be4be634a25870e` |
| 101 | black_channel | `ui_black_channel.png` | 1171417 | `f7ef0914c37732f099599140e5211834ff1ccb6953e542d171fe3b3d3ee5c33b` |
| 102 | living_chorus | `ui_living_chorus.png` | 1169810 | `71e33126dc6f971ad8a010a845422556ffc2f04c23c613bb816a1fc900c04986` |
| 103 | open_circuit | `ui_open_circuit.png` | 1170699 | `2199be8d4df0fbdbb9e1fd5d77e852ba84602247f1e33f9ad76e18209a06211c` |
| 104 | trace_active | `ui_trace_active.png` | 1172648 | `d030ed39209a8b11ad060095bb5d035f4b93508dff5f1e1c2b137c45d07d255e` |
| 105 | equipment | `ui_equipment.png` | 1042731 | `161d6c07bec15f49b01c70a917b00ad6cb5be460416867a69c6bc5cc40034251` |
| 106 | ninth_resonance | `ui_ninth_resonance.png` | 1050443 | `554964ead423aacccdcb4dbf366b85a3f82bd146a602635859aca578ad0e73a2` |
| 107 | weapon_profile | `ui_weapon_profile.png` | 1156665 | `c1d5c9c9d9997c27b4238df19d0047e90d9c3e9a42140e32fc006ed7ea35fbe6` |
| 108 | class_target | `ui_class_target.png` | 1043580 | `b458ef20591276c20d6445a314f4af806321fc5f552fcbcec6a7d28d706f1c52` |
| 109 | breach | `ui_breach.png` | 1922210 | `7ca2547bd5c95b1ebbf93b11d7da2e0c78ad9fbaf71183e3e2e227427a6e167f` |
| 110 | debrief | `ui_debrief.png` | 218275 | `c95526afa213d39b9505d45cad84cb774a826908cdb90e0cc9a9e13da10007f4` |
| 111 | trauma_debrief | `ui_trauma_debrief.png` | 201683 | `604954c2d0e8d328bd41c55132acbc81a6d0ca39a8f3755c40d686fa992254bd` |
