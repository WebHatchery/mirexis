//! Colony overlay chrome: urgent warnings and the quiet utility/close chips.
//!
//! There is no header bar: the colony fills the screen, warnings float only
//! while they apply, and the remaining controls are small corner chips.

use crate::campaign::CampaignState;
use crate::ui::{UiAction, LOGICAL_WIDTH};
use crate::ui_widgets::readable_button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, TextStyle};

pub fn utility_bounds() -> Rect {
    Rect::new(LOGICAL_WIDTH - 84.0, 12.0, 72.0, 32.0)
}

/// Close chip inside the Colony Operations drawer header.
pub const fn operations_bounds() -> Rect {
    Rect::new(1196.0, 80.0, 68.0, 30.0)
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
    let warnings = urgent_warnings(campaign, deployment_food_cost);
    if !warnings.is_empty() {
        let line = warnings.join("   ");
        let width = measure_text(&line, None, 15, 1.0).width + 20.0;
        draw_rectangle(12.0, 12.0, width, 26.0, Color::new(0.06, 0.02, 0.02, 0.82));
        text(
            &line,
            22.0,
            30.0,
            TextStyle::new(15.0, dark::NEGATIVE).params(),
        );
    }
    // Operations open by talking to Mara or using the Command Centre; the
    // drawer only offers the way back out.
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
