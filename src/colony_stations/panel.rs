//! Walk-up station panel: the building's state and the work it offers.

use super::{station, station_purpose, station_routes};
use crate::campaign::CampaignState;
use crate::data::GameData;
use crate::ui::UiAction;
use crate::ui_widgets::button;
use macroquad::prelude::*;
use macroquad_toolkit::ui::{draw_ui_text_ex, TextStyle};

pub const PANEL: Rect = Rect::new(66.0, 300.0, 722.0, 270.0);
const ROUTE_COLUMNS: usize = 3;
const ROUTE_WIDTH: f32 = 212.0;
const ROUTE_HEIGHT: f32 = 34.0;

pub fn route_bounds(index: usize) -> Rect {
    let column = index % ROUTE_COLUMNS;
    let row = index / ROUTE_COLUMNS;
    Rect::new(
        84.0 + column as f32 * (ROUTE_WIDTH + 10.0),
        446.0 + row as f32 * (ROUTE_HEIGHT + 8.0),
        ROUTE_WIDTH,
        ROUTE_HEIGHT,
    )
}

pub fn leave_bounds() -> Rect {
    crate::colony_exploration::dialogue_continue_button_bounds()
}

/// Draws the open station and returns whether one was shown.
pub fn draw(
    campaign: &CampaignState,
    data: &GameData,
    building_id: Option<&str>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) -> bool {
    let Some(building) = building_id.and_then(|id| station(&campaign.colony, id)) else {
        return false;
    };
    draw_rectangle(
        PANEL.x,
        PANEL.y,
        PANEL.w,
        PANEL.h,
        Color::new(0.025, 0.07, 0.075, 0.98),
    );
    draw_rectangle_lines(
        PANEL.x,
        PANEL.y,
        PANEL.w,
        PANEL.h,
        2.0,
        Color::new(0.32, 0.86, 0.72, 0.92),
    );
    let name = building.kind.name().to_uppercase();
    draw_ui_text_ex(
        &name,
        84.0,
        338.0,
        TextStyle::new(26.0, Color::new(0.76, 1.0, 0.88, 1.0)).params(),
    );
    let status = crate::colony_map_ui::interaction::building_status_text(campaign, data, building);
    // The title already names the building; keep only its state.
    let status = status
        .strip_prefix(&format!("{name} // "))
        .unwrap_or(&status);
    draw_ui_text_ex(
        status,
        84.0,
        365.0,
        TextStyle::new(15.0, Color::new(0.69, 0.91, 0.83, 1.0)).params(),
    );
    draw_ui_text_ex(
        station_purpose(building.kind),
        84.0,
        402.0,
        TextStyle::new(17.0, Color::new(0.90, 0.96, 0.93, 1.0)).params(),
    );
    for (index, route) in station_routes(campaign, data, building)
        .into_iter()
        .enumerate()
    {
        if button(route_bounds(index), &route.label, route.enabled, mouse) {
            actions.push(UiAction::LeaveColonyStation);
            actions.extend(route.actions);
        }
    }
    if button(leave_bounds(), "LEAVE", true, mouse) {
        actions.push(UiAction::LeaveColonyStation);
    }
    true
}
