//! Visible touch controls for colony interaction and construction mode.

use super::ColonyView;
use crate::campaign::CampaignState;
use crate::colony::BuildingKind;
use crate::colony_exploration::InteractionTarget;
use crate::data::GameData;
use crate::ui::UiAction;
use crate::ui_widgets::button;
use macroquad::prelude::*;
use macroquad_toolkit::ui::{draw_ui_text_ex, measure_ui_text, TextStyle};

pub const fn interact_button_bounds() -> Rect {
    Rect::new(210.0, 654.0, 112.0, 42.0)
}

pub fn build_button_label(
    kind: BuildingKind,
    selected: bool,
    materials: i32,
    already_built: bool,
    project_queued: bool,
) -> String {
    let status = if already_built {
        "ALREADY BUILT".to_owned()
    } else if project_queued {
        "PROJECT QUEUED".to_owned()
    } else if materials < kind.material_cost() {
        format!("NEED {} MAT", kind.material_cost())
    } else {
        format!("{} MAT", kind.material_cost())
    };
    format!(
        "{}{} // {status}",
        if selected { "> " } else { "" },
        kind.name().to_uppercase()
    )
}

pub fn draw_build_controls(campaign: &CampaignState, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let mut kinds = vec![BuildingKind::Barricade, BuildingKind::PowerPlant];
    kinds.push(BuildingKind::Commons);
    kinds.push(BuildingKind::RelayMast);
    kinds.push(BuildingKind::Watchtower);
    kinds.push(BuildingKind::ResearchAnnex);
    kinds.push(BuildingKind::SalvageYard);
    if campaign.strategy.contact_complete
        && !campaign
            .colony
            .buildings
            .iter()
            .any(|building| building.kind == BuildingKind::GeneLab)
        && !campaign
            .colony
            .construction_queue
            .iter()
            .any(|project| project.kind == BuildingKind::GeneLab)
    {
        kinds.push(BuildingKind::GeneLab);
    }
    if campaign.waystation_unlocked()
        && !campaign
            .colony
            .buildings
            .iter()
            .any(|building| building.kind == BuildingKind::Waystation)
        && !campaign
            .colony
            .construction_queue
            .iter()
            .any(|project| project.kind == BuildingKind::Waystation)
    {
        kinds.push(BuildingKind::Waystation);
    }
    for (index, kind) in kinds.into_iter().enumerate() {
        let selected = campaign.colony.planned_construction == kind;
        let unique = matches!(
            kind,
            BuildingKind::GeneLab
                | BuildingKind::ResearchAnnex
                | BuildingKind::SalvageYard
                | BuildingKind::Waystation
                | BuildingKind::Commons
                | BuildingKind::RelayMast
                | BuildingKind::Watchtower
        );
        let already_built = unique
            && campaign
                .colony
                .buildings
                .iter()
                .any(|building| building.kind == kind);
        let project_queued = unique
            && campaign
                .colony
                .construction_queue
                .iter()
                .any(|project| project.kind == kind);
        let column = index % 5;
        let row = index / 5;
        if button(
            Rect::new(
                20.0 + column as f32 * 162.0,
                606.0 + row as f32 * 48.0,
                158.0,
                42.0,
            ),
            &build_button_label(
                kind,
                selected,
                campaign.colony.resources.materials,
                already_built,
                project_queued,
            ),
            campaign.construction_available(kind),
            mouse,
        ) {
            actions.push(UiAction::SelectConstruction(kind));
        }
    }
}

/// Verb and name for what TALK / USE would engage.
pub fn interaction_label(
    campaign: &CampaignState,
    data: &GameData,
    target: &InteractionTarget,
) -> Option<(&'static str, String)> {
    match target {
        InteractionTarget::Npc(id) => crate::colony_exploration::npc(campaign, data, id)
            .map(|npc| ("TALK", npc.character.name)),
        InteractionTarget::Station(id) => crate::colony_stations::station(&campaign.colony, id)
            .map(|building| ("USE", building.kind.name().to_owned())),
    }
}

fn interaction_anchor(campaign: &CampaignState, target: &InteractionTarget) -> Option<Vec2> {
    match target {
        InteractionTarget::Npc(id) => crate::colony_exploration::npc_position(campaign, id),
        InteractionTarget::Station(id) => crate::colony_stations::station(&campaign.colony, id)
            .map(|building| crate::colony_exploration::grid_vec(building.position)),
    }
}

/// A small in-world tag over whoever or whatever is in reach.
pub fn draw_interaction_prompt(
    campaign: &CampaignState,
    data: &GameData,
    target: &InteractionTarget,
    view: ColonyView,
) {
    let (Some((verb, name)), Some(anchor)) = (
        interaction_label(campaign, data, target),
        interaction_anchor(campaign, target),
    ) else {
        return;
    };
    let lift = match target {
        InteractionTarget::Npc(_) => 46.0,
        InteractionTarget::Station(_) => 52.0,
    } * view.zoom;
    let point = view.world_center(anchor) - vec2(0.0, lift);
    let text = format!("E  {verb} {}", name.to_uppercase());
    let style = TextStyle::new(15.0, Color::new(0.98, 0.86, 0.46, 1.0));
    let width = measure_ui_text(&text, None, 15, 1.0).width + 20.0;
    let rect = Rect::new(point.x - width / 2.0, point.y - 26.0, width, 24.0);
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.02, 0.07, 0.07, 0.92),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        Color::new(0.95, 0.78, 0.30, 0.86),
    );
    draw_ui_text_ex(&text, rect.x + 10.0, rect.y + 17.0, style.params());
}

pub fn draw_exploration_controls(
    campaign: &CampaignState,
    build_mode: bool,
    target: Option<&InteractionTarget>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    if build_mode {
        if button(
            Rect::new(668.0, 654.0, 158.0, 42.0),
            "RETURN TO EXPLORE",
            true,
            mouse,
        ) {
            actions.push(UiAction::SetColonyBuildMode(false));
        }
        return;
    }
    if let Some(target) = target {
        let verb = match target {
            InteractionTarget::Npc(_) => "TALK",
            InteractionTarget::Station(_) => "USE",
        };
        if button(interact_button_bounds(), verb, true, mouse) {
            actions.push(UiAction::InteractColony);
        }
    }
    if campaign.first_hour.stage == crate::first_hour::FirstHourStage::Complete
        && button(
            Rect::new(332.0, 654.0, 150.0, 42.0),
            "BUILD MODE",
            true,
            mouse,
        )
    {
        actions.push(UiAction::SetColonyBuildMode(true));
    }
}
