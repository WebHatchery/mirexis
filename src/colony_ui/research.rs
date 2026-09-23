//! Readable route to non-linear field doctrine choices.

use crate::campaign::CampaignState;
use crate::ui::UiAction;
use crate::ui_action::OperationsFocus;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, draw_ui_text_ex, TextStyle};

pub fn has_pending(campaign: &CampaignState) -> bool {
    campaign
        .strategy
        .research
        .iter()
        .any(|research| !research.completed)
}

pub fn research_launcher_bounds() -> Rect {
    Rect::new(878.0, 524.0, 362.0, 48.0)
}

pub fn draw_available(campaign: &CampaignState, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let pending = campaign
        .strategy
        .research
        .iter()
        .filter(|research| !research.completed)
        .count();
    if pending == 0 {
        return;
    }
    draw_ui_text_ex(
        "FIELD DOCTRINES",
        878.0,
        516.0,
        TextStyle::new(15.0, dark::ACCENT).params(),
    );
    if super::colony_button(
        research_launcher_bounds(),
        &format!("COMPARE {pending} AVAILABLE DOCTRINES"),
        true,
        mouse,
    ) {
        actions.push(UiAction::OpenOperationsFocus(OperationsFocus::Research));
    }
}

pub fn draw_completed_summary(
    campaign: &CampaignState,
    research_surface_visible: bool,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let completed = campaign
        .strategy
        .research
        .iter()
        .filter(|research| research.completed)
        .count();
    if research_surface_visible {
        draw_ui_text_ex(
            &format!("{completed} FIELD DOCTRINES COMPLETED"),
            878.0,
            656.0,
            TextStyle::new(15.0, dark::POSITIVE).params(),
        );
    } else {
        if completed > 0
            && super::colony_button(
                research_launcher_bounds(),
                "REVIEW FIELD DOCTRINES",
                true,
                mouse,
            )
        {
            actions.push(UiAction::OpenOperationsFocus(OperationsFocus::Research));
        }
        draw_ui_text_ex(
            &format!("{completed} FIELD DOCTRINES COMPLETED"),
            878.0,
            600.0,
            TextStyle::new(15.0, dark::POSITIVE).params(),
        );
    }
}
