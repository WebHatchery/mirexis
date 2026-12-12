<#
.SYNOPSIS
    Single-window background screenshot harness for Mirexis.

.DESCRIPTION
    Thin wrapper around the shared macroquad-toolkit capture script. Builds the
    debug exe once and drives every scene through the manifest capture hook
    (MIREXIS_CAPTURE_*) provided by macroquad_toolkit::capture in src/main.rs.

.EXAMPLE
    ./scripts/capture_ui.ps1
    ./scripts/capture_ui.ps1 -Frames 60 -SkipBuild
#>
param(
    [string[]]$Scenes = @("title", "title_controller", "title_hover", "colony", "colony_build", "colony_station", "first_hour_header", "colony_utilities", "shared_settings", "delete_save_confirm", "facility_upgrades", "facility_upgrades_blocked", "field_notes", "memorial", "memorial_page_two", "first_hour_dialogue", "contact", "contact_gear", "contact_event", "field_return", "ninth_recruitment", "outsider_arc", "adaptation", "gene_lab", "evolution", "mara_evolution", "ilya_evolution", "sol_evolution", "nadi_evolution", "escalation", "escalation_operation", "escalation_response", "mirexis", "mirexis_path", "redoubt_end", "colony_legacy", "commonwealth_end", "threshold_end", "finale_debrief", "adaptation_operation", "glass_nerve", "three_knives", "reinforcement_warning", "line_formation", "thin_shelter", "breakwater", "false_heart", "live_wire", "last_wall", "root_choir", "door_of_light", "damage", "repair", "power", "construction", "research", "operations_status", "roster", "roster_techniques", "roster_equipment", "recruited_roster", "ninth_roster", "roster_info", "recruited_gene_lab", "advanced_roster", "relationships", "trauma", "bonded_briefing", "legacy", "briefing", "recruited_briefing", "threat_briefing", "loadout_briefing", "pressure", "gameplay", "tactical_utilities", "camera_zoom_min", "camera_zoom_max", "camera_map_edge", "camera_focus_unit", "first_hour_tactical", "first_hour_attack", "first_hour_enemy_phase", "first_hour_objective", "first_hour_replay", "first_hour_ability", "second_operation_tactical", "overwatch", "brood_ability", "directorate_ability", "ascendant_ability", "hazard", "intent", "action_preview", "movement_route", "cover_edges", "invalid_command", "valid_shot", "threat_range", "danger_reach", "help", "first_hour_guide", "first_hour_guide_metrics", "first_hour_skipped_promise", "first_hour_skipped_tactical", "first_hour_return", "first_hour_promise", "first_hour_operations", "battle_log", "combat_feedback", "phase_replay", "end_phase_guard", "readiness_markers", "vitality_markers", "extraction", "variant", "sporefield", "vault", "black_channel", "living_chorus", "open_circuit", "trace_active", "equipment", "ninth_resonance", "weapon_profile", "class_target", "breach", "debrief", "trauma_debrief", "defeat_debrief"),
    [int]$Frames = 150,
    [int]$WindowWidth = 0,
    [int]$WindowHeight = 0,
    [switch]$Fullscreen,
    [string]$OutputDir = "docs\verification",
    [int]$TimeoutSeconds = 900,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$shared = Join-Path (Split-Path -Parent $gameDir) "macroquad-toolkit\scripts\capture_ui.ps1"

& $shared -GameDir $gameDir -Prefix "MIREXIS" -Scenes $Scenes -Frames $Frames -WindowWidth $WindowWidth -WindowHeight $WindowHeight -Fullscreen:$Fullscreen -OutputDir $OutputDir -TimeoutSeconds $TimeoutSeconds -SkipBuild:$SkipBuild
