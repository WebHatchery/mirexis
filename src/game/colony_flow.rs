//! Strategic colony actions that need application-level persistence feedback.

use super::{AppState, Game};
use crate::grid_ui::WorldCamera;

const FOLLOW_EASE_RATE: f32 = 9.0;

pub fn follow_camera(explorer: &crate::colony_exploration::ColonyExplorer) -> WorldCamera {
    WorldCamera::colony_follow(
        crate::colony_map_ui::view::follow_target(explorer.position()),
        crate::colony_exploration::FOLLOW_ZOOM,
    )
}

impl Game {
    pub fn apply_colony_action(&mut self, action: &crate::ui::UiAction) -> bool {
        match action {
            crate::ui::UiAction::ConfirmColonyPlot(position) => {
                let Some(construction) = crate::colony_map_ui::interaction::plot_action(
                    &self.campaign,
                    &self.data,
                    *position,
                ) else {
                    self.colony_camera.clear_pending_colony_plot();
                    return true;
                };
                if self.colony_camera.confirm_colony_plot(*position) {
                    self.apply_action(construction);
                }
                true
            }
            crate::ui::UiAction::WalkColony(encoded) => {
                let destination = crate::colony_map_ui::decode_world_position(*encoded);
                self.colony_explorer
                    .request_walk(destination, &self.campaign.colony);
                true
            }
            crate::ui::UiAction::ApproachColonist(character_id) => {
                if let Some(position) =
                    crate::colony_exploration::npc_position(&self.campaign, character_id)
                {
                    self.colony_explorer.request_approach(
                        character_id,
                        position,
                        &self.campaign.colony,
                    );
                }
                true
            }
            crate::ui::UiAction::ApproachStation(building_id) => {
                self.colony_explorer
                    .request_station_approach(building_id, &self.campaign.colony);
                true
            }
            crate::ui::UiAction::LeaveColonyStation => {
                self.colony_explorer.close_dialogue();
                true
            }
            crate::ui::UiAction::InteractColony => {
                self.colony_explorer.interact(&self.campaign, &self.data);
                true
            }
            crate::ui::UiAction::SetColonyBuildMode(enabled) => {
                self.colony_explorer.set_build_mode(*enabled);
                self.colony_camera.clear_pending_colony_plot();
                if *enabled {
                    // Construction steps back to a plot-planning overview
                    // around the walker; exploring eases back in.
                    self.colony_camera.zoom = crate::colony_exploration::BUILD_OVERVIEW_ZOOM;
                }
                true
            }
            _ => false,
        }
    }

    /// Keeps the close third-person camera on the walker; construction keeps
    /// its own free overview camera.
    pub fn update_colony_camera_follow(&mut self, dt: f32) {
        if self.state != AppState::Colony || self.colony_explorer.build_mode() {
            return;
        }
        let target = crate::colony_map_ui::view::follow_target(self.colony_explorer.position());
        let blend = 1.0 - (-dt * FOLLOW_EASE_RATE).exp();
        self.colony_camera
            .ease_toward(target, crate::colony_exploration::FOLLOW_ZOOM, blend);
    }

    pub fn snap_colony_camera(&mut self) {
        self.colony_camera = follow_camera(&self.colony_explorer);
    }

    pub fn colony_explorer_can_update(&self) -> bool {
        colony_explorer_can_update(
            self.state,
            self.campaign.first_hour.help_open,
            self.show_settings,
            self.show_field_notes,
            self.show_memorial,
            self.facility_upgrade_open || self.operations_focus.is_some(),
            self.salvage_open,
        )
    }

    pub fn clear_colony_explorer_motion(&mut self) {
        self.colony_explorer
            .set_keyboard_direction(macroquad::prelude::Vec2::ZERO);
        self.colony_explorer
            .set_touch_direction(macroquad::prelude::Vec2::ZERO);
    }

    pub fn handle_commons_meal(&mut self) {
        match self.campaign.host_commons_meal() {
            Ok(summary) => {
                self.notifications.success(summary);
                self.autosave_campaign_only("Commons meal autosaved");
            }
            Err(err) => self.notifications.warning(err),
        }
    }

    pub fn handle_relay_scan(&mut self) {
        match self.campaign.run_relay_scan(&self.data) {
            Ok(summary) => {
                self.notifications.warning(summary);
                self.autosave_campaign_only("Relay scan autosaved");
            }
            Err(err) => self.notifications.warning(err),
        }
    }

    pub fn handle_identity_stewardship(&mut self) {
        match self.campaign.run_identity_stewardship() {
            Ok(summary) => {
                self.notifications.success(summary);
                self.autosave_campaign_only("Identity stewardship autosaved");
            }
            Err(err) => self.notifications.warning(err),
        }
    }

    pub fn handle_identity_preparation(&mut self) {
        match self.campaign.prepare_identity_building() {
            Ok(summary) => {
                self.notifications.success(summary);
                self.autosave_campaign_only("Identity preparation autosaved");
            }
            Err(err) => self.notifications.warning(err),
        }
    }
}

pub fn colony_explorer_can_update(
    state: AppState,
    first_hour_help_open: bool,
    settings_open: bool,
    field_notes_open: bool,
    memorial_open: bool,
    facility_upgrade_open: bool,
    salvage_open: bool,
) -> bool {
    state == AppState::Colony
        && !first_hour_help_open
        && !settings_open
        && !field_notes_open
        && !memorial_open
        && !facility_upgrade_open
        && !salvage_open
}
