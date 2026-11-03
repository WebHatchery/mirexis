//! Save-slot operations owned by the application state machine.

use super::{AppState, Game};
use crate::persistence::migrate_save_value;
use crate::state::{GameSession, SaveData};
use macroquad_toolkit::persistence::{
    delete_slot, load_from_slot_with_migration, save_to_slot_with_version,
};

impl Game {
    pub fn autosave_current(&mut self, success_message: &str) {
        let save = self.session.to_save_with_mission(
            &self.data.config.version,
            &self.campaign,
            &self.active_mission,
        );
        let game_name = self.data.config.game_name.clone();
        let slot = self.data.config.save_slot.clone();
        let version = self.data.config.version.clone();
        match self
            .autosave
            .force(move || save_to_slot_with_version(&game_name, &slot, &save, &version))
        {
            Ok(()) => {
                self.save_exists = true;
                self.notifications.info(success_message);
            }
            Err(err) => self.notifications.danger(format!("Autosave failed: {err}")),
        }
    }

    pub fn autosave_campaign_only(&mut self, success_message: &str) {
        let save = SaveData::campaign_only(&self.data.config.version, &self.campaign);
        let game_name = self.data.config.game_name.clone();
        let slot = self.data.config.save_slot.clone();
        let version = self.data.config.version.clone();
        match self
            .autosave
            .force(move || save_to_slot_with_version(&game_name, &slot, &save, &version))
        {
            Ok(()) => {
                self.save_exists = true;
                self.notifications.info(success_message);
            }
            Err(err) => self.notifications.danger(format!("Autosave failed: {err}")),
        }
    }

    pub fn save_game(&mut self) {
        let save = self.session.to_save_with_mission(
            &self.data.config.version,
            &self.campaign,
            &self.active_mission,
        );
        match save_to_slot_with_version(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &save,
            &self.data.config.version,
        ) {
            Ok(()) => {
                self.save_exists = true;
                self.notifications.success("Tactical state saved");
            }
            Err(err) => self.notifications.danger(format!("Save failed: {err}")),
        }
    }

    pub fn load_game(&mut self) {
        let loaded: Result<SaveData, String> = load_from_slot_with_migration(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &self.data.config.version,
            |version, value| migrate_save_value(version, value, &self.data),
        );
        match loaded {
            Ok(save) => {
                let SaveData {
                    campaign,
                    active_mission,
                    tactical,
                    ..
                } = save;
                self.campaign = campaign;
                self.active_mission = active_mission.unwrap_or_else(|| {
                    self.campaign
                        .strategy
                        .materialize_selected(&self.data, &self.campaign.colony)
                });
                if let Some(tactical) = tactical {
                    self.session = GameSession::from_tactical(tactical);
                    self.state = resume_state(&self.session);
                } else {
                    self.session = GameSession::new(
                        &self.data.config,
                        &self.active_mission,
                        &self
                            .campaign
                            .deployment_roster(&self.data, &self.active_mission),
                    );
                    self.state =
                        if crate::demo::campaign_is_complete(self.campaign.operations_completed) {
                            AppState::DemoComplete
                        } else {
                            AppState::Colony
                        };
                }
                if self.state == AppState::Colony && self.campaign.pending_field_return.is_some() {
                    self.state = AppState::FieldReturn;
                }
                self.last_outcome = restored_outcome(&self.session, &self.active_mission);
                self.reset_transient_state_after_load();
                self.tactical_camera = crate::grid_ui::WorldCamera::tactical_start(
                    self.session.tactical.selected_tile,
                );
                self.colony_camera =
                    crate::grid_ui::WorldCamera::colony_start(crate::colony::SETTLEMENT_CENTER);
                self.colony_explorer.reset();
                self.colony_operations_open = false;
                self.facility_upgrade_open = false;
                self.operations_focus = None;
                self.salvage_open = false;
                self.show_memorial = false;
                self.memorial_page = 0;
                self.notifications.success(match self.state {
                    AppState::Debrief => "Debrief restored",
                    AppState::Tactical => "Tactical state restored",
                    AppState::Colony => "Campaign restored",
                    AppState::DemoComplete => "Demo completion restored",
                    _ => "Campaign state restored",
                });
            }
            Err(err) => self.notifications.warning(format!("Load failed: {err}")),
        }
    }

    pub fn reset_transient_state_after_load(&mut self) {
        clear_first_hour_help(&mut self.campaign.first_hour);
        self.reset_tactical_transients(false);
        self.debrief_techniques.clear();
        self.new_campaign_armed = false;
        self.delete_save_armed = false;
    }

    pub fn delete_save(&mut self) {
        match delete_slot(&self.data.config.game_name, &self.data.config.save_slot) {
            Ok(()) => {
                self.save_exists = false;
                self.notifications.info("Save slot cleared");
            }
            Err(err) => self.notifications.danger(format!("Delete failed: {err}")),
        }
    }
}

pub fn clear_first_hour_help(progress: &mut crate::first_hour::FirstHourProgress) {
    progress.help_open = false;
}

pub fn resume_state(session: &GameSession) -> AppState {
    if session.battle_is_over() {
        AppState::Debrief
    } else {
        AppState::Tactical
    }
}

pub fn restored_outcome(
    session: &GameSession,
    mission: &crate::data::MissionDef,
) -> Option<crate::state::MissionOutcome> {
    (resume_state(session) == AppState::Debrief)
        .then(|| session.mission_outcome(mission))
        .flatten()
}
