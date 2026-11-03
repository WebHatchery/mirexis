//! Colony scene composition: map, overlays, and returned UI intents.

use super::{ColonyDrawContext, ColonyDrawResult};
use crate::ui::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use macroquad::prelude::*;

pub fn draw_colony(context: ColonyDrawContext<'_>) -> ColonyDrawResult {
    let ColonyDrawContext {
        campaign,
        data,
        assets,
        visuals,
        ui,
        camera,
        explorer,
        operations_open,
        suppress_map_release,
        facility_upgrade_open,
        upgrade_facility,
        operations_focus,
        salvage_open,
        settings_open,
        utilities_open,
        field_notes_open,
        memorial_open,
        memorial_page,
        selected_field_note,
    } = context;
    let mut actions = Vec::new();
    let mouse = crate::ui::pointer_position(ui);
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.025, 0.04, 0.055, 1.0),
    );
    let interaction_enabled = colony_map_input_enabled(
        campaign.first_hour.help_open,
        settings_open || utilities_open,
        field_notes_open,
        memorial_open,
        facility_upgrade_open || operations_focus.is_some(),
        salvage_open,
    );
    let interact_prompt = crate::colony_map_ui::draw(crate::colony_map_ui::ColonyMapContext {
        campaign,
        data,
        assets,
        visuals,
        ui,
        camera,
        explorer,
        mouse,
        operations_open,
        interaction_enabled,
        suppress_map_release,
        actions: &mut actions,
    });
    crate::colony_header_ui::draw(
        campaign,
        campaign.deployment_food_cost(data),
        mouse,
        operations_open,
        // A colonist dialogue is modal: header routes wait until it closes.
        interaction_enabled && !explorer.is_talking(),
        &mut actions,
    );
    // Stations open focus panels directly, so they draw without the drawer.
    if operations_open || facility_upgrade_open || salvage_open || operations_focus.is_some() {
        super::operations::draw_operations(super::operations::OperationsDrawContext {
            drawer_open: operations_open,
            campaign,
            data,
            assets,
            visuals,
            mouse,
            facility_upgrade_open,
            upgrade_facility,
            operations_focus,
            salvage_open,
            actions: &mut actions,
        });
    }
    if interaction_enabled {
        crate::first_hour_colony_ui::draw_focus(
            &campaign.first_hour,
            crate::first_hour_colony_ui::ColonyEngagement {
                operations_open,
                dialogue_target: explorer.talking_to(),
                station_open: explorer.station_open(),
                operations_in_reach: explorer.operations_in_reach(campaign, data),
                interact_prompt,
            },
        );
    }
    if field_notes_open {
        crate::field_notes_ui::draw_modal(
            &campaign.colony_story,
            selected_field_note,
            mouse,
            &mut actions,
        );
    } else if memorial_open {
        crate::memorial_ui::draw_modal(campaign, memorial_page, mouse, &mut actions);
    }
    ColonyDrawResult { actions }
}

pub fn colony_map_input_enabled(
    first_hour_help_open: bool,
    settings_open: bool,
    field_notes_open: bool,
    memorial_open: bool,
    facility_upgrade_open: bool,
    salvage_open: bool,
) -> bool {
    !first_hour_help_open
        && !settings_open
        && !field_notes_open
        && !memorial_open
        && !facility_upgrade_open
        && !salvage_open
}
