# Mirexis Final Capture Inventory

Generated: 2026-09-23
Capture root: `docs/verification`
Manifest: `scripts/capture_ui.ps1`

## Integrity summary

- 113 manifest scenes and 113 canonical root PNG files; no scene is stored in a capture subfolder.
- Canonical captures use the standard 1280 x 720 logical target; 6 supplemental native captures use a 1024 x 768 window.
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
- `ui_roster.png`, `ui_roster_techniques.png`, and `ui_roster_equipment.png`: preparation is split into three bounded comparison views with larger cards; `ui_roster_info.png` shows persistent touch inspection and a separate commit action.
- `ui_recruited_roster.png`, `ui_ninth_roster.png`, `ui_advanced_roster.png`, `ui_relationships.png`, and `ui_trauma.png`: expanded names, loadouts, histories, and advanced choices stay within their respective panels.
- `ui_battle_log.png` and `ui_phase_replay.png`: attack history and hostile replay beats use readable display names, name HIT/MISS outcomes with immediate damage consequences, and the battle log distinguishes ability, recovery, status, objective, and cover events with matching counts on each filter.
- `ui_debrief.png`: the operation result keeps rewards and squad consequences visible while the notification stack names each automatic technique learned by a readable colonist name.
- `ui_finale_debrief.png`: the completed-campaign title, bounded legacy summary, operation result, and reward card remain separated and readable.
- `ui_redoubt_end.png`, `ui_commonwealth_end.png`, and `ui_threshold_end.png`: the identity ending card and bounded colony legacy register remain inside the open Operations drawer without the obsolete colony plan line colliding with the register.
- `ui_gene_lab.png` and `ui_recruited_gene_lab.png`: the mutation anatomy scan label remains visible above the separated irreversible evolution cards.
- `ui_combat_feedback.png`: hit, miss, critical, damage, recovery, objective, and cover callouts remain anchored to their affected field locations in separate readable plates above unit effects.
- `ui_construction.png`: placement blueprint and reserved resources remain visible at fixed building scale.

## Files

Supplemental native-window captures: `ui_colony_1024.png`, `ui_gameplay_1024.png`, `ui_tactical_utilities_1024.png`, `ui_facility_upgrades_1024.png`, `ui_roster_1024.png`, `ui_roster_equipment_1024.png`. The uniform scale makes small labels and hit targets unsuitable as proof of a supported minimum.

| # | Scene | File | Bytes | SHA-256 |
|---:|---|---|---:|---|
| 1 | title | `ui_title.png` | 469008 | `2f716ff94f3661db7edca312afe9645bb853f5e1e7edda32007b8b987dff4495` |
| 2 | title_controller | `ui_title_controller.png` | 473511 | `f7ff5a13adeb203e1df3eab329c39950a62fd2b83be6d9b11f1393f2c7cbc51d` |
| 3 | title_hover | `ui_title_hover.png` | 468859 | `26e297cee51110a8bccdd7772dc66107f538377e7bcc6b262bd95b15de7c6e95` |
| 4 | colony | `ui_colony.png` | 886572 | `1ad20875177af0b0378ecc981b5cc2466697df5958faab2afcc3442d1129ee3f` |
| 5 | colony_utilities | `ui_colony_utilities.png` | 267947 | `4843138ab8a9f36feb144d47a4b6d6947fc2ba1d7a4736b79ba6635b4f93f8db` |
| 6 | facility_upgrades | `ui_facility_upgrades.png` | 297379 | `9597578b5b3d1ea84d8613adefa455e52ae2ce0949d33aacca0d9ac869f772f1` |
| 7 | settings | `ui_settings.png` | 231885 | `6a6514292939085a69a905737c0e9725b5ae91c5472fe3d647b94add7a6c3739` |
| 8 | field_notes | `ui_field_notes.png` | 181533 | `2e12609486f2d618e2403dc815107a55373c6c2eae2577bcebce64dc333d0011` |
| 9 | memorial | `ui_memorial.png` | 186145 | `bdce8987e61e4238051cdfe7f6af89f23b23aa4b070b9e2d9d66ab925f45ee5d` |
| 10 | memorial_page_two | `ui_memorial_page_two.png` | 139681 | `21875c75f2d98358fba645ce582c6b6e3f67549ac2557068c397c360c031f9b8` |
| 11 | first_hour_dialogue | `ui_first_hour_dialogue.png` | 746738 | `7f6245ac34e617b5a09cc2e135acd40f13a88f154667e38fc1ca6f4ca86d6840` |
| 12 | contact | `ui_contact.png` | 977532 | `52a46c33bf94836e3deced12c99a5c380af0894a981bf0d90b146c49ca75ef37` |
| 13 | contact_gear | `ui_contact_gear.png` | 257823 | `42132149f9b9b9e01e4cdae21bf0f290375a57dc5c19556412c218f15fdc30fd` |
| 14 | contact_event | `ui_contact_event.png` | 975818 | `42285d5cdb342622dbed29b75414d454a96728149b35084e851602922084994c` |
| 15 | ninth_recruitment | `ui_ninth_recruitment.png` | 944171 | `b808c8e7dadf604d682548b642404a1b3000d6ad97e25d95d0d59f292aa1018e` |
| 16 | adaptation | `ui_adaptation.png` | 936780 | `f392b23046421a1b4a7efbb5f332f3494d9392fcc7e78fe77a02b1c7c6847ca5` |
| 17 | gene_lab | `ui_gene_lab.png` | 190308 | `c8714d9345767844eaf8918e31ac665d8d0969b3790764f4d36b14803d025d29` |
| 18 | evolution | `ui_evolution.png` | 212652 | `379e970f95bf183cc2e4c9c31e36c0a698dd43e5dc55bbd285b63cd62083a97f` |
| 19 | mara_evolution | `ui_mara_evolution.png` | 183147 | `b71ab75a19251b87ad63bc5762cc6bc76c44ab99121efb8f521263d720a93939` |
| 20 | ilya_evolution | `ui_ilya_evolution.png` | 182936 | `a1e1d00e847aba89d460ffc647269abe55b56fc8067c9923cc380f7c5d7c5d8d` |
| 21 | sol_evolution | `ui_sol_evolution.png` | 177646 | `e83d034b80f641b199a054ef35eda36d97dcc3f4aca7ad8db1e446be8b4ed71a` |
| 22 | nadi_evolution | `ui_nadi_evolution.png` | 188260 | `177e3c42db0b63ae683ef1bb1bbb0966ec9c6a235db060828bdf23c6dd383e40` |
| 23 | escalation | `ui_escalation.png` | 940586 | `90e05a695d278a577bf2beb99937b572d950f7aa30e6d0a6d8eba48181b0a07c` |
| 24 | escalation_operation | `ui_escalation_operation.png` | 225468 | `a3ee41d59b7679e1d8eae99a7bb451c9f5ea6166d1736fce00d3a8b973d5f364` |
| 25 | escalation_response | `ui_escalation_response.png` | 983090 | `69e09f28506cea44305a07347666d555b583c221bf690d2d79b9ddf962bd6700` |
| 26 | mirexis | `ui_mirexis.png` | 986326 | `799af264f5847d9c5bbd8f0849993e7033efae564d254409559d889860da9896` |
| 27 | mirexis_path | `ui_mirexis_path.png` | 942972 | `d17b3dad889912cea3037738655696126a45b4cdfc349c02b57ef39971339811` |
| 28 | redoubt_end | `ui_redoubt_end.png` | 965737 | `57d136624774a7c294ffb6c067f2fa1848a2fcc03ffdb5a782da85f56c30b2fe` |
| 29 | commonwealth_end | `ui_commonwealth_end.png` | 974185 | `61bb225053912d49c873eef3e058c380242364e1687f9618cd6143ff13cfd1c9` |
| 30 | threshold_end | `ui_threshold_end.png` | 975278 | `d5233e511e64ab8aa97e534f8ccde9a80f194bdd35437fb30e8ddf01f07360b8` |
| 31 | finale_debrief | `ui_finale_debrief.png` | 202484 | `4483274b1801a1916e03beaa7381c7835db15107f2d21939c218fc07d997ea4d` |
| 32 | adaptation_operation | `ui_adaptation_operation.png` | 210483 | `3e50b2d0a32708bf5814bc55b9773c307e62cdb9baca25de935f0874fb9b2c2c` |
| 33 | glass_nerve | `ui_glass_nerve.png` | 1168481 | `0cc0f3727bf3e2a00dc76fad4ffeed5bfa0c36ba5c117f585240d99ca44c08c1` |
| 34 | three_knives | `ui_three_knives.png` | 1176655 | `2fdf38405f2234dec336d122e1fdaeb0013b0c6b016ff89aba0dbeab65cb53e0` |
| 35 | reinforcement_warning | `ui_reinforcement_warning.png` | 1176919 | `5923e2292af244a26bf101a66bb3186775ba2aee4b976cff268b1f9a18d3ecb0` |
| 36 | line_formation | `ui_line_formation.png` | 1168963 | `fbac1d31e4d73c6ac82c34d767df1c4efa4eddbb1440fccd9a488fdd8c196081` |
| 37 | thin_shelter | `ui_thin_shelter.png` | 1169259 | `9a7204ee14d7855ea17a5d4ad2d824db1dcb49b5efe06238924f1609277f7f69` |
| 38 | breakwater | `ui_breakwater.png` | 1164596 | `8accf28ecd36c0689970e2f7d4b71990b193a6b99e1966b97920a664aa18d55a` |
| 39 | false_heart | `ui_false_heart.png` | 1169793 | `b2091ac5a47de2c4f0194d9762c1cbe1607d264a8ce2f0dd1ed17a634e35f65b` |
| 40 | live_wire | `ui_live_wire.png` | 1174714 | `8566e6e96af8daf3eaccbce7e05e5b4a68df49f3b4d9de87f7cbe75343684220` |
| 41 | last_wall | `ui_last_wall.png` | 1168977 | `4b243dbf05b5e84b07bc5048045a625a5ed0377dffd77f83994c95bfefdc17fb` |
| 42 | root_choir | `ui_root_choir.png` | 1172088 | `728d524c584395ab3cef5548de77cc333fda1b47a781f9e90065dc6a2e444d79` |
| 43 | door_of_light | `ui_door_of_light.png` | 1166630 | `257b27bf7de8994f358a6d9e8436bf9d34918678e2ca888a8de21e827c64d194` |
| 44 | damage | `ui_damage.png` | 892869 | `2c16708f0e9f521281456cb97d4c821d103c65c74d67875eb0f4514956199f8f` |
| 45 | repair | `ui_repair.png` | 899826 | `bd27981e5014233751a28a37942817762a947866c852e1e7cfcff4a0f126402a` |
| 46 | power | `ui_power.png` | 891129 | `670908a7890b424dd9607a57388c15b81eb55f6e946dd89bd4ed6916612486d3` |
| 47 | construction | `ui_construction.png` | 893012 | `0b19785945b4c2cac5385bd5fdbc8844e632f5fcb25c68e2c2e09b64011de409` |
| 48 | research | `ui_research.png` | 960863 | `7461ebb628c61f23a613300fb4ea4874ca89a58d1af309f0fab7c4a9b5eb376d` |
| 49 | roster | `ui_roster.png` | 216349 | `8952b6b20bae90fc27072cbe97cd22fe503e23484aad28025fd5ffdb634d7c87` |
| 50 | roster_techniques | `ui_roster_techniques.png` | 190851 | `a11dde7ffb8ca7907ab2293b611078e175e5a6abf96b7f471eee4bfb682ce25e` |
| 51 | roster_equipment | `ui_roster_equipment.png` | 256322 | `2b4a56fbc4001a48e68b81b10395785ce76a94d6dd59c1fd21feab5a3878aa11` |
| 52 | recruited_roster | `ui_recruited_roster.png` | 253269 | `5f39a2eacb990e05d8c2b8d4ec184e9e9928997eb2e46a52603456d8f4d45924` |
| 53 | ninth_roster | `ui_ninth_roster.png` | 249401 | `c775b9b96835f6e7d4088dc34b70dfae1fa2f066182be4f5404a25ed9392ce41` |
| 54 | roster_info | `ui_roster_info.png` | 171092 | `23a75c0b8925a8603ed3e4ae9e78c0ef19eca85800d4e4f9342dd4198bc987a9` |
| 55 | recruited_gene_lab | `ui_recruited_gene_lab.png` | 218788 | `b705d98cde0d7dde5d66478189a60699c6dea856cb3908447cf18dbede48e501` |
| 56 | advanced_roster | `ui_advanced_roster.png` | 222342 | `02b5390ead4e48ace853f85fa0f37a62095108b3055034259072670b7f2b1e84` |
| 57 | relationships | `ui_relationships.png` | 214536 | `b6d202e3dddde5daef177b038b8298180beebaacf85a02d35864ed7ce45fc356` |
| 58 | trauma | `ui_trauma.png` | 222276 | `a33add40be2016289ca0a047889cc354abd213c9d9184757eca5907ce5461fa8` |
| 59 | bonded_briefing | `ui_bonded_briefing.png` | 221487 | `2dd56daf9efdf4c121f44e14f20931753e1b6093387b415713dcec4d4abba531` |
| 60 | legacy | `ui_legacy.png` | 219111 | `e4e8a8aea72c9eaaa73395c555e5ea67df5abf008df8f7cfd0cf4815ee694b50` |
| 61 | briefing | `ui_briefing.png` | 230080 | `8432776a5df34bd1fea0a13b38c06e3e981abb5c96ce3024eba32b289be87b92` |
| 62 | recruited_briefing | `ui_recruited_briefing.png` | 239317 | `3b09e84ec79012c3c289ab8caaa1fd22b02a19ffc84c765ff8298cab0834ef69` |
| 63 | threat_briefing | `ui_threat_briefing.png` | 210374 | `d47246a7e707016c68f02bc9125c53d2ab17bdbd6064a5ce7a2bbd8850c79644` |
| 64 | loadout_briefing | `ui_loadout_briefing.png` | 219351 | `b1cd88e0bb94da7b9ac050356af1847fa71db271cffdb8f9d8c0544adba9db06` |
| 65 | pressure | `ui_pressure.png` | 224630 | `b2c2fa725e0dc17a2675be0b5c676d7946c589b7336dc21928917703f0fe46de` |
| 66 | gameplay | `ui_gameplay.png` | 1637490 | `d66a489e9e6337489d3fb335e06891c7b23c5d371e3f419234b960aa03dae4b0` |
| 67 | tactical_utilities | `ui_tactical_utilities.png` | 699241 | `5c6423b47399db2c425a3d6ec0903a6d546b603a02995d3489b7d337253aa690` |
| 68 | first_hour_tactical | `ui_first_hour_tactical.png` | 1644648 | `fcb113fe3dfd1ab6eefdfed0f6cf763a4fabf5f59f832cb0d005f7662b37d722` |
| 69 | first_hour_attack | `ui_first_hour_attack.png` | 1611646 | `bfc150a99c061115efb3392a5d8f614c51d15706665b5a954e11037142345519` |
| 70 | first_hour_enemy_phase | `ui_first_hour_enemy_phase.png` | 1652636 | `a2f5d5d0e11890157981e20ed1ad00ea0b84abe7e172daae15e658af322e9a22` |
| 71 | first_hour_objective | `ui_first_hour_objective.png` | 1588985 | `7e1ec7cd321a4a3c72471bb9e0b8bb5e74d553965696b2d0cf938925a0998513` |
| 72 | first_hour_replay | `ui_first_hour_replay.png` | 1567005 | `8d17f35d1fb7fe68c5b9fdb4e014e0c68eebf5ea0d88248dc080bb0c2a888c63` |
| 73 | first_hour_ability | `ui_first_hour_ability.png` | 1178960 | `83623882264d543e7e9e35b54c05e52f865d34f215961b887fa59b3d9762b606` |
| 74 | second_operation_tactical | `ui_second_operation_tactical.png` | 1616799 | `792f0929dda4747d65cc5b655327218ff9d1ba5a1e465e6f805102415f423532` |
| 75 | overwatch | `ui_overwatch.png` | 1171243 | `84dfc8cf77276c43bb6b91bfca207436db1c377e4af7e526774da4deca49d415` |
| 76 | brood_ability | `ui_brood_ability.png` | 1177513 | `5ec659b8523cd26e2f95f6f42ce931e172c0521b8e5025d7f6d5afd71a23d126` |
| 77 | directorate_ability | `ui_directorate_ability.png` | 1185048 | `50fd1a8ca828f27e4a475e4456c8a065d7e42f5ffe49cc2087bec0a612ae119c` |
| 78 | ascendant_ability | `ui_ascendant_ability.png` | 1181525 | `2364dfbbe6e2c23158ae8120e1a345644e62ac375f6b48a097a8089e9e1e0f23` |
| 79 | hazard | `ui_hazard.png` | 1185869 | `b80dbea0c90b57650cb6686aee5d3e2ef4e1abe6f254f14a000d82a98203ef93` |
| 80 | intent | `ui_intent.png` | 1769125 | `f024578fe1520ebe3a4bb83b7e48bdac26ebacc5c177846384e86675e500f7a9` |
| 81 | action_preview | `ui_action_preview.png` | 1151632 | `ff155ba6309feb2ad0eab7353e5b011576b13a497a91fe901718377fcfcbe860` |
| 82 | movement_route | `ui_movement_route.png` | 1627966 | `3dea731f09d7d742617e2d325797436bdabaf3f7cc22f491dd3bbc2132b5891b` |
| 83 | cover_edges | `ui_cover_edges.png` | 1637421 | `8c9b6b303a4fdd7d356d9623b93318df35079b6fda7ede1ddb2839da3101fe9c` |
| 84 | invalid_command | `ui_invalid_command.png` | 1630686 | `b200dc6c3d5c44672b975937c99b105a928bcdcb621e6d4b7235e6baddc29252` |
| 85 | valid_shot | `ui_valid_shot.png` | 1602622 | `d8d22c87efac1ee464fc19b093728e4ddfa6cd004c8f92de7e4bd275899b96d5` |
| 86 | threat_range | `ui_threat_range.png` | 1632715 | `81d1462066b2ac645a9dda54b66adf031ae19e61747cdfd68b69876135524b82` |
| 87 | danger_reach | `ui_danger_reach.png` | 1630044 | `44c1b20c9c13144dc06a6c978d39b9a658a20b78c11ccdc495b6334c7deb63c9` |
| 88 | help | `ui_help.png` | 575771 | `b05e8c9ec800af0281e918fb85bc6dc47835bb76f9d969b1e5e94e0efb7a04f3` |
| 89 | first_hour_guide | `ui_first_hour_guide.png` | 232681 | `35d7393c6dfda2806b10766f003eb46086036bce33d4c622d21592315962fe72` |
| 90 | first_hour_return | `ui_first_hour_return.png` | 886636 | `0018268cf7cca30f234e935a8c244c7a92a9ec1b12cbeb84856487c9e6ff3700` |
| 91 | first_hour_promise | `ui_first_hour_promise.png` | 891385 | `4ae85a39f59d57e06b7fb6f91db71e34410e1fb995db3d8e8312b15df70a19a1` |
| 92 | first_hour_operations | `ui_first_hour_operations.png` | 971455 | `25dc6c0001d5af4b066c47578f52493e0e6ef5834ab363c7cd273e072e97d4ae` |
| 93 | battle_log | `ui_battle_log.png` | 708002 | `ef8cbf372692e11728f04abc1cb409301f2b5c1630278a76c85c3515f6fc1dc9` |
| 94 | combat_feedback | `ui_combat_feedback.png` | 1636464 | `1c4c288cfc0d0a4b7985246a005fd8f5ff0c885d4ae4fd0798d2e5ce35006913` |
| 95 | phase_replay | `ui_phase_replay.png` | 1555794 | `cfd40b6b1d2c908921c82adf4df4eee006c1fa29e3ed28c8925fa9ea9fa74a99` |
| 96 | end_phase_guard | `ui_end_phase_guard.png` | 1637476 | `536d14bdf32e9200b25de1f37d6ee83f4230fe6804def26e260f62aeb778128c` |
| 97 | readiness_markers | `ui_readiness_markers.png` | 1173420 | `35c0ff5014cf72d41f0390ff3ed90acfd07915bf947bd05ea40f5b7d24830cca` |
| 98 | vitality_markers | `ui_vitality_markers.png` | 1690333 | `c3f46cbffeb3207553b783cdb3a01ddb4aa5da3b8e99ceab2e2186589584b73b` |
| 99 | extraction | `ui_extraction.png` | 1715851 | `267f562e116a7c1fadd361b21a89c2928e57d987f9b50a35f159274fa1685fe7` |
| 100 | variant | `ui_variant.png` | 1578069 | `7da1c976354e37013898b12d941b28800394840dc7284b43f5abb656429b94c5` |
| 101 | sporefield | `ui_sporefield.png` | 1176875 | `e55973dd048bb44eba5d97f6163fa5118fc825f14d63bc618d4557e9ad6328e4` |
| 102 | vault | `ui_vault.png` | 1171449 | `6fcd694716b6b91299bf8649a91bbfd5ee1c44483f0cd6b1722bdcbec1cb4418` |
| 103 | black_channel | `ui_black_channel.png` | 1182480 | `62a12850f37b5a93bfe8a2b3f86dd9f8b2d79ae471ca13d446e0b0519f50a2d4` |
| 104 | living_chorus | `ui_living_chorus.png` | 1180979 | `2d7d63e650379140ee8125a3683ff6dd0e984f593ca66958ef800e0ecb101af1` |
| 105 | open_circuit | `ui_open_circuit.png` | 1182529 | `f1370a4d9975b9a621d62a7816270076008a9469f926b1ef0d14337b0b34e60f` |
| 106 | trace_active | `ui_trace_active.png` | 1183138 | `b03655971367bdd6d57d1314b79bee2ec6a4d1f353c5ef41101e67129601fbc7` |
| 107 | equipment | `ui_equipment.png` | 1056050 | `aea0728e0faf07a7a3e32b21ba8b3fe617f688f02a5d184fd808c3600d027990` |
| 108 | ninth_resonance | `ui_ninth_resonance.png` | 1064523 | `d1e59e39ed189ed047dfef00590435a7586d3ae56404d62b8dc3ea0218e81edc` |
| 109 | weapon_profile | `ui_weapon_profile.png` | 1168014 | `89f7053ce61143c0fda88810d9a958ad8731bcfe29a7fa279d82d3e945757dc3` |
| 110 | class_target | `ui_class_target.png` | 1057361 | `d9a7825710c52c58fea9021dc76af6c8d6caf33cef6061200202dec3d8a2ce20` |
| 111 | breach | `ui_breach.png` | 1929069 | `ecf219498f98acc0d8d5777985c26688f5ebee39942fccec40e4dc420b47ce2a` |
| 112 | debrief | `ui_debrief.png` | 221704 | `a65112118223fe430dcb6d3046eaf6c5f30f3115fb2be5b64ecb36d9139fec99` |
| 113 | trauma_debrief | `ui_trauma_debrief.png` | 205049 | `01bea0f0fa376e9e69750cffea9b3475c681a2e923f137dff511386cb2f5cded` |
