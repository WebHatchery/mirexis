//! Materialized mission threat intelligence for deployment planning.

use crate::campaign::CampaignState;
use crate::colony::{BuildingKind, SIGNAL_CARTOGRAPHY_UPGRADE};
use crate::data::{GameData, HazardKind, MissionDef, ObjectiveKind, Team};
use crate::ui_action::{BriefingDetail, UiAction};
use crate::ui_widgets::button_with_state;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, fit_text_to_box_ex, TextLayoutResult, TextStyle};

pub const INTEL_TEXT_WIDTH: f32 = 232.0;
pub const INTEL_LINE_HEIGHT: f32 = 17.0;
pub const INTEL_MIN_FONT_SIZE: f32 = 14.0;

/// Intel rows that describe the enemy rather than a known risk; disclosed on click.
pub fn is_enemy_detail(line: &str) -> bool {
    line.starts_with("ROLES //") || line.starts_with("ABILITY //")
}

pub fn draw(
    campaign: &CampaignState,
    data: &GameData,
    mission: &MissionDef,
    origin: Vec2,
    detail: Option<BriefingDetail>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let danger = crate::danger_rating::for_mission(mission, data);
    macroquad_toolkit::ui::draw_ui_text_ex(
        &format!("THREAT // {} {}", danger.label(), danger.score),
        origin.x,
        origin.y,
        TextStyle::new(16.0, Color::new(1.0, 0.67, 0.45, 1.0)).params(),
    );
    let cartography_active = campaign
        .colony
        .has_active_upgrade(BuildingKind::CommandCentre, SIGNAL_CARTOGRAPHY_UPGRADE);
    let lines = if cartography_active {
        intel_lines_with_cartography(data, mission, true)
    } else {
        intel_lines(data, mission)
    };
    let (enemy, risks): (Vec<_>, Vec<_>) = lines.iter().partition(|line| is_enemy_detail(line));
    for (index, line) in risks.iter().enumerate() {
        draw_intel_line(line, origin.x, origin.y + 24.0 + index as f32 * 17.0);
    }
    for (index, (label, option)) in [
        ("ENEMY INTEL", BriefingDetail::EnemyIntel),
        ("LOADOUT", BriefingDetail::Loadout),
    ]
    .into_iter()
    .enumerate()
    {
        if button_with_state(
            Rect::new(origin.x + index as f32 * 116.0, 410.0, 108.0, 30.0),
            label,
            true,
            detail == Some(option),
            mouse,
        ) {
            actions.push(UiAction::ToggleBriefingDetail(option));
        }
    }
    if detail == Some(BriefingDetail::EnemyIntel) {
        for (index, line) in enemy.iter().enumerate() {
            draw_intel_line(line, origin.x, 470.0 + index as f32 * 17.0);
        }
    }
}

pub fn intel_line_layout(line: &str) -> TextLayoutResult {
    fit_text_to_box_ex(
        line,
        INTEL_TEXT_WIDTH,
        INTEL_LINE_HEIGHT,
        TextStyle::new(14.0, dark::TEXT),
        INTEL_MIN_FONT_SIZE,
    )
}

pub fn draw_intel_line(line: &str, x: f32, y: f32) {
    let layout = intel_line_layout(line);
    let content = layout.lines.first().map(String::as_str).unwrap_or("");
    macroquad_toolkit::ui::draw_ui_text_ex(
        content,
        x,
        y,
        TextStyle::new(layout.font_size, dark::TEXT).params(),
    );
}

pub fn intel_lines(data: &GameData, mission: &MissionDef) -> Vec<String> {
    intel_lines_with_cartography(data, mission, true)
}

pub fn intel_lines_with_cartography(
    data: &GameData,
    mission: &MissionDef,
    cartography_active: bool,
) -> Vec<String> {
    let hostiles = data
        .roster
        .iter()
        .filter(|unit| {
            unit.team == Team::Hostile
                && if mission.hostile_unit_ids.is_empty() {
                    unit.faction.as_deref() == Some(&mission.hostile_faction)
                } else {
                    mission.hostile_unit_ids.contains(&unit.id)
                }
        })
        .collect::<Vec<_>>();
    let roles = hostiles.iter().fold(Vec::new(), |mut roles, unit| {
        let role = unit.role.to_uppercase();
        if !roles.contains(&role) {
            roles.push(role);
        }
        roles
    });
    let roles = roles.join(" · ");
    let ability = crate::enemy_abilities::ability_name(Some(&mission.hostile_faction))
        .unwrap_or("MIXED POWER RESPONSE");
    let hazards = [
        (HazardKind::FireLane, "FIRE LANE"),
        (HazardKind::SporeBloom, "SPORE BLOOM"),
        (HazardKind::StaticRift, "STATIC RIFT"),
    ]
    .into_iter()
    .filter_map(|(kind, name)| {
        let count = mission
            .hazards
            .iter()
            .filter(|hazard| hazard.kind == kind)
            .count();
        (count > 0).then(|| format!("{}x {}", count, name))
    })
    .collect::<Vec<_>>()
    .join(" · ");
    vec![
        format!(
            "{} · {} ROUNDS",
            objective_label(mission.objective_kind),
            mission.round_limit
        ),
        format!("HOSTILES // {}", hostiles.len()),
        format!("ABILITY // {}", ability),
    ]
    .into_iter()
    .chain((!roles.is_empty()).then(|| format!("ROLES // {}", roles)))
    .chain((!hazards.is_empty()).then(|| format!("HAZARDS // {}", hazards)))
    .chain(
        if cartography_active {
            crate::reinforcements::briefing_forecast(data, mission)
        } else {
            crate::reinforcements::briefing_forecast_with_detail(data, mission, false)
        }
        .map(|wave| format!("WAVES // {}", wave)),
    )
    .collect()
}

pub fn objective_label(kind: ObjectiveKind) -> &'static str {
    match kind {
        ObjectiveKind::SecureAndClear => "SECURE + CLEAR",
        ObjectiveKind::EliminateAll => "ELIMINATE",
        ObjectiveKind::Holdout => "HOLDOUT",
        ObjectiveKind::Extraction => "EXTRACTION",
        ObjectiveKind::SignalTrace => "SIGNAL TRACE",
        ObjectiveKind::DefendAsset => "DEFEND ASSET",
    }
}
