//! Contextual colony emphasis for first-hour mission handoffs.

use crate::first_hour::{FirstHourProgress, FirstHourStage};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, TextStyle};

pub const COMMAND_CENTRE_ID: &str = "command_centre";
pub const BRIEFING_BUTTON: Rect = crate::colony_ui::mission_briefing_bounds();
pub const INVESTMENT_CHOICES: Rect = Rect::new(878.0, 348.0, 362.0, 212.0);

/// What the walker is engaged with, as far as first-hour emphasis cares.
#[derive(Debug, Clone, Copy, Default)]
pub struct ColonyEngagement<'a> {
    pub operations_open: bool,
    pub dialogue_target: Option<&'a str>,
    pub station_open: Option<&'a str>,
    /// Mara or the Command Centre is in TALK / USE reach.
    pub operations_in_reach: bool,
    /// The in-world TALK / USE tag currently on screen.
    pub interact_prompt: Option<Rect>,
}

pub fn draw_focus(progress: &FirstHourProgress, engagement: ColonyEngagement<'_>) {
    let Some((rect, _)) = focus_target(progress, engagement) else {
        return;
    };
    draw_focus_rect(rect);
}

pub fn draw_briefing_focus(
    campaign: &crate::campaign::CampaignState,
    data: &crate::data::GameData,
) {
    if let Some(rect) = briefing_focus_target(&campaign.first_hour, campaign, data) {
        draw_focus_rect(rect);
    }
}

pub fn draw_focus_rect(rect: Rect) {
    let color = focus_color();
    draw_rectangle_lines(
        rect.x - 4.0,
        rect.y - 4.0,
        rect.w + 8.0,
        rect.h + 8.0,
        2.0,
        color,
    );
    draw_rectangle_lines(
        rect.x - 1.0,
        rect.y - 1.0,
        rect.w + 2.0,
        rect.h + 2.0,
        1.0,
        Color::new(color.r, color.g, color.b, 0.42),
    );
    draw_text_ex(
        "NEXT",
        rect.x + 2.0,
        rect.y - 7.0,
        TextStyle::new(10.0, dark::ACCENT).params(),
    );
}

pub fn focus_target(
    progress: &FirstHourProgress,
    engagement: ColonyEngagement<'_>,
) -> Option<(Rect, &'static str)> {
    if !progress.guidance_enabled || progress.help_open {
        return None;
    }
    let ColonyEngagement {
        operations_open,
        dialogue_target,
        station_open,
        operations_in_reach,
        interact_prompt,
    } = engagement;
    if dialogue_target.is_some() && dialogue_target == progress.colony_guidance_target() {
        return Some((
            crate::colony_exploration::dialogue_continue_button_bounds(),
            "CONTINUE",
        ));
    }
    if !progress.operations_guidance() {
        return None;
    }
    if operations_open {
        return Some(if progress.stage == FirstHourStage::MakeInvestment {
            (INVESTMENT_CHOICES, "CHOOSE PREPARATION")
        } else {
            (BRIEFING_BUTTON, "BRIEF SELECTED MISSION")
        });
    }
    // Drawer closed: walk the guide through Mara or the Command Centre.
    if station_open == Some(COMMAND_CENTRE_ID) {
        Some((
            crate::colony_stations::panel::route_bounds(0),
            "MISSIONS & OPERATIONS",
        ))
    } else if dialogue_target == Some("mara_venn") {
        Some((
            crate::colony_exploration::dialogue_action_button_bounds(),
            "OPERATIONS",
        ))
    } else if operations_in_reach && dialogue_target.is_none() && station_open.is_none() {
        interact_prompt.map(|rect| (rect, "USE"))
    } else {
        None
    }
}

pub fn briefing_focus_target(
    progress: &FirstHourProgress,
    campaign: &crate::campaign::CampaignState,
    data: &crate::data::GameData,
) -> Option<Rect> {
    if !progress.guidance_enabled
        || progress.help_open
        || progress.stage != FirstHourStage::FirstBriefing
    {
        return None;
    }
    let selected_count = campaign.selected_squad_count();
    if selected_count > 0 {
        return (campaign.colony.resources.food >= campaign.deployment_food_cost(data))
            .then_some(crate::briefing_deployment_ui::deploy_button_bounds());
    }
    campaign
        .roster
        .iter()
        .enumerate()
        .find(|(_, character)| campaign.can_toggle_deployment(&character.id))
        .map(|(index, _)| {
            crate::briefing_deployment_ui::deployment_row_bounds(campaign.roster.len(), index)
        })
}

pub fn focus_color() -> Color {
    Color::new(1.0, 0.74, 0.18, 0.96)
}
