//! Campaign navigation, deployment, and screen transition actions.

use super::*;

pub(super) fn apply_navigation_action(game: &mut Game, action: UiAction) -> bool {
    match action {
        UiAction::DeployMission => {
            match game.campaign.prepare_deployment(&game.data) {
                Ok(food_cost) => {
                    game.campaign
                        .first_hour
                        .deployed(game.campaign.operations_completed);
                    game.normalize_deployment_formation();
                    let mut roster = game
                        .campaign
                        .deployment_roster(&game.data, &game.active_mission);
                    crate::formation::apply(
                        &mut roster,
                        &game.active_mission,
                        &game.data.config,
                        game.deployment_formation,
                    );
                    game.session = game.create_first_hour_session(&roster);
                    game.reset_tactical_transients(true);
                    game.tactical_camera =
                        WorldCamera::tactical_start(game.session.tactical.selected_tile);
                    game.state = AppState::Tactical;
                    game.autosave_current("Deployment autosaved");
                    game.notifications.success(format!(
                        "{} deployed · {} food committed",
                        game.active_mission.name, food_cost
                    ));
                }
                Err(err) => game.notifications.warning(err),
            }
            true
        }
        UiAction::CycleFormation => {
            game.cycle_deployment_formation();
            true
        }
        UiAction::ToggleDeployment(character_id) => {
            let _ = game.campaign.select_character(&character_id);
            match game.campaign.toggle_deployment(&character_id) {
                Ok(selected) => {
                    game.notifications.info(if selected {
                        "Colonist assigned to the deployment squad"
                    } else {
                        "Colonist moved to reserve"
                    });
                    game.autosave_campaign_only("Squad selection autosaved");
                }
                Err(err) => game.notifications.warning(err),
            }
            true
        }
        UiAction::Continue => {
            game.load_game();
            true
        }
        UiAction::ReturnToTitle => {
            game.reset_tactical_transients(false);
            game.show_utilities = false;
            game.facility_upgrade_open = false;
            game.operations_focus = None;
            game.salvage_open = false;
            game.show_memorial = false;
            game.memorial_page = 0;
            game.roster_inspection = None;
            game.state = AppState::Title;
            true
        }
        UiAction::ReturnToColony => {
            if game.state == AppState::Debrief && game.campaign.pending_field_return.is_some() {
                game.field_return_focus = 0;
                game.state = AppState::FieldReturn;
                return true;
            }
            return_to_colony(game);
            true
        }
        UiAction::ToggleOperations => {
            game.colony_operations_open = !game.colony_operations_open;
            game.operations_focus = None;
            true
        }
        UiAction::OpenOperations => {
            game.colony_operations_open = true;
            game.operations_focus = None;
            game.colony_explorer.close_dialogue();
            true
        }
        UiAction::OpenOperationsFocus(focus) => {
            game.operations_focus = Some(focus);
            true
        }
        UiAction::CloseOperationsFocus => {
            game.operations_focus = None;
            true
        }
        UiAction::OpenRoster => {
            game.state = AppState::Roster;
            game.roster_view = crate::ui_action::RosterView::Training;
            game.roster_inspection = None;
            true
        }
        _ => false,
    }
}

/// Leaves the mission screens for the colony, or the demo ending.
pub(super) fn return_to_colony(game: &mut Game) {
    game.reset_tactical_transients(false);
    game.facility_upgrade_open = false;
    game.operations_focus = None;
    game.salvage_open = false;
    game.show_memorial = false;
    game.memorial_page = 0;
    game.roster_inspection = None;
    game.state = if crate::demo::campaign_is_complete(game.campaign.operations_completed) {
        AppState::DemoComplete
    } else {
        AppState::Colony
    };
    game.ensure_first_hour_recovery_reserve();
    game.campaign.first_hour.returned_to_colony();
    game.autosave_campaign_only("Colony entry autosaved");
}
