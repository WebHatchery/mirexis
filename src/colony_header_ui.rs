//! Colony identity header: phase, urgent warnings, and the utility menu.

use crate::campaign::CampaignState;
use crate::ui::{UiAction, LOGICAL_WIDTH};
use crate::ui_widgets::readable_button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, draw_surface, SurfaceStyle, TextStyle};

pub fn utility_bounds() -> Rect {
    Rect::new(1152.0, 18.0, 96.0, 36.0)
}

pub const fn operations_bounds() -> Rect {
    Rect::new(404.0, 18.0, 132.0, 36.0)
}

/// Resource states that need attention now; balances otherwise live beside
/// the action that spends them.
pub fn urgent_warnings(campaign: &CampaignState, deployment_food_cost: i32) -> Vec<String> {
    let mut warnings = Vec::new();
    let (supply, demand) = (
        campaign.colony.power_supply(),
        campaign.colony.power_demand(),
    );
    if demand > supply {
        warnings.push(format!("POWER DEFICIT {supply}/{demand}"));
    }
    let food = campaign.colony.resources.food;
    if food < deployment_food_cost {
        warnings.push(format!("FOOD {food} · SQUAD NEEDS {deployment_food_cost}"));
    }
    warnings
}

pub fn draw(
    campaign: &CampaignState,
    deployment_food_cost: i32,
    mouse: Vec2,
    operations_open: bool,
    interaction_enabled: bool,
    actions: &mut Vec<UiAction>,
) {
    draw_surface(
        Rect::new(10.0, 10.0, LOGICAL_WIDTH - 20.0, 52.0),
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.085, 0.98))
            .with_border(1.0, Color::new(0.22, 0.62, 0.56, 0.8))
            .with_left_accent(5.0, Color::new(0.34, 0.86, 0.68, 1.0)),
    );
    text(
        "MIREXIS COLONY",
        32.0,
        44.0,
        TextStyle::new(24.0, dark::TEXT_BRIGHT).params(),
    );
    text(
        &campaign.strategy.phase_name,
        224.0,
        40.0,
        TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
    );
    text(
        &urgent_warnings(campaign, deployment_food_cost).join("   "),
        550.0,
        40.0,
        TextStyle::new(15.0, dark::NEGATIVE).params(),
    );
    // Operations open by talking to Mara or using the Command Centre; the
    // header only offers the way back out.
    if operations_open && readable_button(operations_bounds(), "CLOSE", interaction_enabled, mouse)
    {
        actions.push(UiAction::ToggleOperations);
    }
    if readable_button(utility_bounds(), "MENU", interaction_enabled, mouse) {
        actions.push(UiAction::ToggleUtilities);
    }
}

pub fn text<'a>(value: &str, x: f32, y: f32, params: TextParams<'a>) -> TextDimensions {
    draw_text_ex(value, x, y, params)
}
