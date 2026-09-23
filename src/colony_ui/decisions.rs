//! Focused route to Contact, Escalation, and Mirexis decisions.

use super::{colony_button, draw_ui_text_ex};
use crate::campaign::CampaignState;
use crate::colony::Resources;
use crate::colony_decision_ui::DecisionKind;
use crate::data::GameData;
use crate::ui::UiAction;
use crate::ui_action::OperationsFocus;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, TextStyle};

pub fn draw_choice_panel(
    kind: DecisionKind,
    _campaign: &CampaignState,
    _data: &GameData,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let (heading, label, focus) = match kind {
        DecisionKind::Contact => (
            "FIRST CONTACT",
            "COMPARE CONTACT PROTOCOLS",
            OperationsFocus::Contact,
        ),
        DecisionKind::Escalation => (
            "CONVERGENCE RESPONSE",
            "COMPARE RESPONSES",
            OperationsFocus::Escalation,
        ),
        DecisionKind::Mirexis => (
            "MIREXIS REVEALED",
            "COMPARE COLONY PATHS",
            OperationsFocus::Mirexis,
        ),
    };
    draw_ui_text_ex(
        heading,
        878.0,
        522.0,
        TextStyle::new(16.0, dark::ACCENT).params(),
    );
    if colony_button(Rect::new(878.0, 536.0, 362.0, 48.0), label, true, mouse) {
        actions.push(UiAction::OpenOperationsFocus(focus));
    }
}

pub fn resources_can_pay(
    resources: &Resources,
    materials_cost: i32,
    biomass_cost: i32,
    power_cost: i32,
) -> bool {
    resources.materials >= materials_cost
        && resources.biomass >= biomass_cost
        && resources.power >= power_cost
}
