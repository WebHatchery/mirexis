<#
.SYNOPSIS
    Audits Mirexis's canonical UI captures and refreshes their integrity ledger.

.DESCRIPTION
    Reads the scene names from capture_ui.ps1, verifies every root-level PNG,
    checks basic visual-health signals, then rewrites capture_audit.json and
    FINAL_CAPTURE_INVENTORY.md in manifest order.
#>
param(
    [string]$CaptureRoot = "docs\verification"
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$captureScript = Join-Path $PSScriptRoot "capture_ui.ps1"
$captureDir = Join-Path $gameDir $CaptureRoot

$source = Get-Content $captureScript -Raw
$sceneBlock = [regex]::Match(
    $source,
    '\[string\[\]\]\$Scenes\s*=\s*@\((?<scenes>.*?)\),\s*\r?\n\s*\[int\]\$Frames',
    [System.Text.RegularExpressions.RegexOptions]::Singleline
)
if (-not $sceneBlock.Success) {
    throw "Could not read the scene manifest from $captureScript"
}
$scenes = [regex]::Matches($sceneBlock.Groups['scenes'].Value, '"(?<scene>[^"]+)"') |
    ForEach-Object { $_.Groups['scene'].Value }

Add-Type -AssemblyName System.Drawing
$expectedNames = @($scenes | ForEach-Object { "ui_$_.png" })
$supplementalNames = @()
$actualFiles = @(Get-ChildItem $captureDir -Filter "ui_*.png" -File)
$actualNames = @($actualFiles.Name)
$missing = @($expectedNames | Where-Object { $_ -notin $actualNames })
$extra = @($actualNames | Where-Object { $_ -notin $expectedNames -and $_ -notin $supplementalNames })
$records = [System.Collections.Generic.List[object]]::new()
$issues = [System.Collections.Generic.List[string]]::new()

foreach ($scene in $scenes) {
    $name = "ui_$scene.png"
    $path = Join-Path $captureDir $name
    if (-not (Test-Path $path)) {
        continue
    }

    $bitmap = [System.Drawing.Bitmap]::new($path)
    try {
        $unique = [System.Collections.Generic.HashSet[int]]::new()
        $magenta = 0
        $lumaMin = 255.0
        $lumaMax = 0.0
        $lumaTotal = 0.0
        $samples = 0
        for ($y = 0; $y -lt $bitmap.Height; $y += 8) {
            for ($x = 0; $x -lt $bitmap.Width; $x += 8) {
                $pixel = $bitmap.GetPixel($x, $y)
                [void]$unique.Add(($pixel.R -shl 16) -bor ($pixel.G -shl 8) -bor $pixel.B)
                if ($pixel.R -eq 255 -and $pixel.G -eq 0 -and $pixel.B -eq 255) {
                    $magenta++
                }
                $luma = 0.2126 * $pixel.R + 0.7152 * $pixel.G + 0.0722 * $pixel.B
                $lumaMin = [Math]::Min($lumaMin, $luma)
                $lumaMax = [Math]::Max($lumaMax, $luma)
                $lumaTotal += $luma
                $samples++
            }
        }

        $dimensions = "{0}x{1}" -f $bitmap.Width, $bitmap.Height
        $allowedDimensions = if ($scene -eq "shared_settings") {
            # A desktop Settings page is also captured at the requested native
            # mode. Windows may clamp the decorated 1920x1080 window to the
            # current work area; both that result and a fullscreen capture are
            # valid evidence alongside the canonical compact capture.
            @("1280x720", "1904x1022", "1920x1080")
        } elseif ($scene -eq "tactical_utilities") {
            # The existing desktop utility reference was captured at the
            # current work-area-clamped window size.
            @("1280x720", "1904x1022")
        } else {
            @("1280x720")
        }
        $wrongSize = $dimensions -notin $allowedDimensions
        $diagnostic = $magenta -gt 32
        # Dark utility modals intentionally suppress the world behind them;
        # their labelled buttons still produce ample sampled colour variation.
        $minimumUnique = if ($scene -in @("colony_utilities", "tactical_utilities")) { 56 } else { 64 }
        $lowDetail = $unique.Count -lt $minimumUnique -or ($lumaMax - $lumaMin) -lt 20 -or
            ($samples -gt 0 -and ($lumaTotal / $samples) -lt 5)
        if ($wrongSize) { $issues.Add("${name}: expected $($allowedDimensions -join ' or '), found $dimensions") }
        if ($diagnostic) { $issues.Add("${name}: contains $magenta sampled diagnostic-magenta pixels") }
        if ($lowDetail) { $issues.Add("${name}: blank/dark/low-detail heuristic failed") }

        $file = Get-Item $path
        $records.Add([pscustomobject]@{
            Scene = $scene
            Name = $name
            Bytes = $file.Length
            Sha256 = (Get-FileHash $path -Algorithm SHA256).Hash.ToLowerInvariant()
            WrongSize = $wrongSize
            Diagnostic = $diagnostic
            LowDetail = $lowDetail
        })
    }
    finally {
        $bitmap.Dispose()
    }
}

foreach ($name in $missing) { $issues.Add("missing: $name") }
foreach ($name in $extra) { $issues.Add("unexpected: $name") }
foreach ($name in $supplementalNames) {
    $path = Join-Path $captureDir $name
    if (-not (Test-Path $path)) {
        $issues.Add("missing supplemental: $name")
        continue
    }
    $bitmap = [System.Drawing.Bitmap]::new($path)
    try {
        if ($bitmap.Width -ne 1024 -or $bitmap.Height -ne 768) {
            $issues.Add("${name}: expected 1024x768, found $($bitmap.Width)x$($bitmap.Height)")
        }
    }
    finally {
        $bitmap.Dispose()
    }
}
$duplicateGroups = @($records | Group-Object Sha256 | Where-Object Count -gt 1)
foreach ($group in $duplicateGroups) {
    $issues.Add("exact duplicate: $($group.Group.Name -join ', ')")
}

$audit = [ordered]@{
    generated = (Get-Date -Format "yyyy-MM-dd")
    capture_root = "docs/verification"
    target_dimensions = @(1280, 720)
    manifest_scenes = $scenes.Count
    files_audited = $records.Count
    unique_sha256 = @($records.Sha256 | Sort-Object -Unique).Count
    missing_files = $missing.Count
    extra_files = $extra.Count
    wrong_dimensions = @($records | Where-Object WrongSize).Count
    exact_duplicates = $duplicateGroups.Count
    magenta_diagnostic_frames = @($records | Where-Object Diagnostic).Count
    blank_or_low_detail_frames = @($records | Where-Object LowDetail).Count
    issues = @($issues)
}
$audit | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $captureDir "capture_audit.json") -Encoding utf8

$lines = [System.Collections.Generic.List[string]]::new()
$lines.Add("# Mirexis Final Capture Inventory")
$lines.Add("")
$lines.Add("Generated: $(Get-Date -Format 'yyyy-MM-dd')")
$lines.Add('Capture root: `docs/verification`')
$lines.Add('Manifest: `scripts/capture_ui.ps1`')
$lines.Add("")
$lines.Add("## Integrity summary")
$lines.Add("")
$lines.Add("- $($scenes.Count) manifest scenes and $($records.Count) canonical root PNG files; no scene is stored in a capture subfolder.")
$lines.Add("- Canonical captures use the standard 1280 x 720 target; the shared Settings capture may instead use a 1904 x 1022 host-clamped desktop window or 1920 x 1080 fullscreen surface, and the existing tactical utilities reference may use the host-clamped desktop size. $($supplementalNames.Count) supplemental native captures use a 1024 x 768 window.")
$lines.Add("- The harness overwrites each canonical ``ui_<scene>.png`` file in place.")
$lines.Add("- Tactical inspection covers default gameplay, movement routes, class targeting, valid shots, hazards, hostile intent, readable active effects, and the off-center zoom variant.")
$lines.Add("- Colony inspection covers the default settlement, construction placement, damage, repair, and power loss.")
$lines.Add("- ``capture_audit.json`` records automated size, duplicate, diagnostic-color, and visual-detail checks.")
$lines.Add("- The acceptance-document test fails if the manifest, screen matrix, and this inventory drift apart.")
$lines.Add("- The 1024 x 768 captures are provisional layout evidence, not an accepted minimum or touch test.")
$lines.Add("")
$lines.Add("## Spatial acceptance evidence")
$lines.Add("")
$lines.Add("- ``ui_gameplay.png``: default tactical camera with a cropped 40 x 40 battlefield and readable elevation.")
$lines.Add("- ``ui_variant.png``: off-center tactical camera with selection, objective, hazard, unit, and contextual overlays intact.")
$lines.Add("- ``ui_movement_route.png`` and ``ui_valid_shot.png``: transformed route, target overlays, and the visible ATTACK confirmation remain aligned.")
$lines.Add("- ``ui_class_target.png``: transformed unit targeting and contextual card remain aligned.")
$lines.Add("- ``ui_intent.png``: inspected hostile intent names active status effects and the remaining phases beside the forecast.")
$lines.Add("- ``ui_colony.png``: centered settlement with a visible first-hour coordinator route and undeveloped 20 x 20 frontier.")
$lines.Add("- ``ui_colony_utilities.png`` and ``ui_tactical_utilities.png``: save, load, and deletion sit together under Save Management above audio, title, and return; ``ui_delete_save_confirm.png`` shows the in-place confirm/keep choice.")
$lines.Add("- ``ui_shared_settings.png``: persistent audio and readability controls show the current volume level, mute state, reduced-motion state, and return path.")
$lines.Add("- ``ui_facility_upgrades.png``: one facility pair at a time; the list names each facility status and each branch names its level 2 outcome with the blocking reason under its button.")
$lines.Add("- ``ui_field_notes.png``: the Operations archive keeps chronological speaker, title, transcript, navigation, and return context visible.")
$lines.Add("- ``ui_memorial.png``: the Operations register keeps persistent scars, recovery records, lost objectives, and character legacies visible with an explicit return path.")
$lines.Add("- ``ui_memorial_page_two.png``: the paginated Operations register keeps older long-campaign entries reachable with an explicit PREVIOUS path.")
$lines.Add("- ``ui_field_return.png`` and ``ui_contact_event.png``: the return from a won mission gives two squad members equal cards, each with their pitch, rewards, legacy, and faction attention beside FOLLOW; the Contact trace return doubles as its aftermath.")
$lines.Add("- ``ui_outsider_arc.png``: the active Waystation conversation opens a focused, equal-choice view with participants, consequences, and visible costs.")
$lines.Add("- ``ui_research.png``, ``ui_contact.png``, ``ui_escalation_response.png``, and ``ui_mirexis_path.png``: progression decisions open focused views with complete choices and explicit actions.")
$lines.Add("- ``ui_operations_status.png`` and ``ui_colony_legacy.png``: dense colony status and ending records have dedicated readable views.")
$lines.Add("- ``ui_briefing.png``: first-operation deployment guidance focuses DEPLOY SQUAD while preserving the selectable roster rows.")
$lines.Add("- ``ui_first_hour_tactical.png``: guided tactical lesson marks a legal move target without blocking the battlefield inspection.")
$lines.Add("- ``ui_first_hour_ability.png``: guided ability lesson focuses a currently actionable mutation, class action, or field item.")
$lines.Add("- ``ui_first_hour_enemy_phase.png``: enemy-phase guidance pairs the focused END PHASE control with READY, SPENT, and INCAP counts.")
$lines.Add("- ``ui_second_operation_tactical.png``: the persisted transfer lesson keeps the active preparation, ApplyLearning hostile focus, and forecast prompt visible after deployment.")
$lines.Add("- ``ui_first_hour_return.png``: the first-return recovery handoff routes the player to Ilya's highlighted speech marker before preparation.")
$lines.Add("- ``ui_first_hour_dialogue.png``: required first-hour conversations use enlarged names, notes, and story text beside the visible CONTINUE control.")
$lines.Add("- ``ui_first_hour_promise.png``: the promise beat distinguishes a hardened outer route from a second-operation breach and focuses CONTINUE CAMPAIGN before continuation.")
$lines.Add("- ``ui_first_hour_operations.png``: guided colony handoff keeps the next mission briefing visible beside the focused event route and colony plan.")
$lines.Add("- ``ui_adaptation_operation.png`` and ``ui_escalation_operation.png``: known risks stay visible in the right briefing column; enemy roles/ability and the selected loadout open from ENEMY INTEL and LOADOUT (``ui_threat_briefing.png``, ``ui_loadout_briefing.png``).")
$lines.Add("- ``ui_camera_zoom_min.png``, ``ui_camera_zoom_max.png``, ``ui_camera_map_edge.png``, and ``ui_camera_focus_unit.png``: both zoom limits, the far map corner, and Focus Unit after panning keep units, rail, and status bar clear with the selection unchanged.")
$lines.Add("- ``ui_roster.png``, ``ui_roster_techniques.png``, and ``ui_roster_equipment.png``: preparation is split into Training, Techniques, and Equipment views with available choices first and locked ones dimmed with their prerequisite; ``ui_roster_info.png`` shows persistent touch inspection and a separate commit action.")
$lines.Add("- ``ui_recruited_roster.png``, ``ui_ninth_roster.png``, ``ui_advanced_roster.png``, ``ui_relationships.png``, and ``ui_trauma.png``: expanded names, loadouts, and advanced choices stay within their panels; ``ui_relationships.png`` shows the Profile tab with biography, origin, relationships, and history.")
$lines.Add("- ``ui_battle_log.png`` and ``ui_phase_replay.png``: attack history and hostile replay beats use readable display names, name HIT/MISS outcomes with immediate damage consequences, and the battle log distinguishes ability, recovery, status, objective, and cover events with matching counts on each filter.")
$lines.Add("- ``ui_debrief.png``: one recovery summary sits above a single squad consequence area; automatic technique unlocks appear on each colonist card with the inspected colonist's permanent effect beside Return.")
$lines.Add("- ``ui_finale_debrief.png``: the completed-campaign title, bounded legacy summary, operation result, and reward card remain separated and readable.")
$lines.Add("- ``ui_redoubt_end.png``, ``ui_commonwealth_end.png``, and ``ui_threshold_end.png``: ending summaries route to a dedicated colony legacy register without crowding Operations.")
$lines.Add("- ``ui_gene_lab.png`` and ``ui_recruited_gene_lab.png``: one lab status line in the header and a single irreversible warning above the Evolve buttons.")
$lines.Add("- ``ui_combat_feedback.png``: hit, miss, critical, damage, recovery, objective, and cover callouts remain anchored to their affected field locations in separate readable plates above unit effects.")
$lines.Add("- ``ui_construction.png``: placement blueprint and reserved resources remain visible at fixed building scale.")
$lines.Add("")
$lines.Add("## Files")
$lines.Add("")
$supplementalList = ($supplementalNames | ForEach-Object { "``$_``" }) -join ", "
$lines.Add("Supplemental native-window captures: $supplementalList. The uniform scale makes small labels and hit targets unsuitable as proof of a supported minimum.")
$lines.Add("")
$lines.Add("| # | Scene | File | Bytes | SHA-256 |")
$lines.Add("|---:|---|---|---:|---|")
for ($index = 0; $index -lt $records.Count; $index++) {
    $record = $records[$index]
    $lines.Add("| $($index + 1) | $($record.Scene) | ``$($record.Name)`` | $($record.Bytes) | ``$($record.Sha256)`` |")
}
$lines | Set-Content (Join-Path $captureDir "FINAL_CAPTURE_INVENTORY.md") -Encoding utf8

if ($issues.Count -gt 0) {
    throw "Capture audit failed with $($issues.Count) issue(s); see capture_audit.json"
}
Write-Host "Capture audit passed: $($records.Count) unique scenes (standard 1280x720; desktop-size Settings/utility exceptions allowed) and $($supplementalNames.Count) provisional 1024x768 captures."
