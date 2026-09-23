//! Waystation conversations and route-exclusive outsider choices.

use crate::campaign::{CampaignState, OutsiderChoice};
use crate::colony::Resources;
use crate::data::GameData;
use crate::ui::UiAction;
use crate::ui_widgets::button;
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::{dark, draw_ui_text_ex, TextStyle};

pub fn draw(
    campaign: &CampaignState,
    data: &GameData,
    _assets: &AssetManager,
    _visuals: &VisualCatalog,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(beat) = campaign.outsider_arc_beat(data) else {
        return;
    };
    draw_ui_text_ex(
        "WAYSTATION CONVERSATION",
        878.0,
        526.0,
        TextStyle::new(16.0, dark::WARNING).params(),
    );
    draw_ui_text_ex(
        &beat.title,
        878.0,
        552.0,
        TextStyle::new(18.0, dark::TEXT_BRIGHT).params(),
    );
    if button(
        Rect::new(878.0, 568.0, 362.0, 48.0),
        "REVIEW RESPONSES",
        true,
        mouse,
    ) {
        actions.push(UiAction::OpenOperationsFocus(
            crate::ui_action::OperationsFocus::Outsider,
        ));
    }
}

pub fn affordable(campaign: &CampaignState, choice: &OutsiderChoice) -> bool {
    campaign.colony.resources.materials >= choice.materials_cost
        && campaign.colony.resources.food >= choice.food_cost
        && campaign.colony.resources.power >= choice.power_cost
        && campaign.colony.resources.biomass >= choice.biomass_cost
}

pub fn cost_label(resources: &Resources, choice: &OutsiderChoice) -> String {
    let mut shortfalls = Vec::new();
    if resources.materials < choice.materials_cost {
        shortfalls.push(format!("{} MAT", choice.materials_cost));
    }
    if resources.food < choice.food_cost {
        shortfalls.push(format!("{} FOOD", choice.food_cost));
    }
    if resources.power < choice.power_cost {
        shortfalls.push(format!("{} POWER", choice.power_cost));
    }
    if resources.biomass < choice.biomass_cost {
        shortfalls.push(format!("{} BIOMASS", choice.biomass_cost));
    }
    if !shortfalls.is_empty() {
        return format!("NEEDS {}", shortfalls.join(" // "));
    }

    let mut costs = Vec::new();
    if choice.materials_cost > 0 {
        costs.push(format!("{} MAT", choice.materials_cost));
    }
    if choice.food_cost > 0 {
        costs.push(format!("{} FOOD", choice.food_cost));
    }
    if choice.power_cost > 0 {
        costs.push(format!("{} POWER", choice.power_cost));
    }
    if choice.biomass_cost > 0 {
        costs.push(format!("{} BIOMASS", choice.biomass_cost));
    }
    if costs.is_empty() {
        "NO RESOURCE COST".to_owned()
    } else {
        costs.join(" // ")
    }
}
