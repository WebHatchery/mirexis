//! Deterministic victory and casualty debrief showcase scenes.

use super::{AppState, Game};
use crate::{data::Team, state::ObjectiveState};

impl Game {
    pub fn capture_debrief(&mut self) {
        self.reset_capture_session(AppState::Tactical);
        self.session.tactical.objective_state = ObjectiveState::Victory;
        for unit in &mut self.session.tactical.units {
            if unit.team == Team::Hostile {
                unit.incapacitated = true;
                unit.health = 0;
            }
        }
        let deployed_ids = self.session.deployed_colonist_ids();
        for character in &mut self.campaign.roster {
            if deployed_ids.iter().any(|id| id == &character.id) {
                character.experience = 20;
            }
        }
        self.debrief_techniques = crate::skill_training::learn_after_operation(
            &mut self.campaign,
            &deployed_ids,
            &self.data,
        );
        self.last_outcome = self.session.mission_outcome(&self.active_mission);
        let speakers = crate::field_return::definition(
            &self.data,
            crate::field_return::AUTHORED_RESCUE_MISSION,
        )
        .and_then(|definition| {
            crate::field_return::pick_speakers(
                definition,
                &self.campaign.roster,
                &deployed_ids,
                &[],
            )
        });
        if let Some([first, second]) = speakers {
            self.queue_capture_field_return(
                crate::field_return::AUTHORED_RESCUE_MISSION,
                [first.as_str(), second.as_str()],
            );
        }
        self.campaign.first_hour.stage = crate::first_hour::FirstHourStage::FirstReturn;
        self.state = AppState::Debrief;
    }

    /// A failed operation: the objective is lost and Kira is carried out.
    pub fn capture_defeat_debrief(&mut self) {
        self.reset_capture_session(AppState::Tactical);
        self.session.tactical.objective_state = ObjectiveState::Failed;
        for unit in &mut self.session.tactical.units {
            if unit.id == "kira_voss" {
                unit.incapacitated = true;
                unit.health = 0;
            }
        }
        self.last_outcome = self.session.mission_outcome(&self.active_mission);
        if let Some(outcome) = &self.last_outcome {
            self.campaign.apply_injury_consequences(outcome, &self.data);
        }
        self.campaign.first_hour.stage = crate::first_hour::FirstHourStage::Complete;
        self.state = AppState::Debrief;
    }

    pub fn capture_trauma_debrief(&mut self) {
        self.reset_capture_session(AppState::Tactical);
        self.session.tactical.objective_state = ObjectiveState::Victory;
        for unit in &mut self.session.tactical.units {
            if unit.team == Team::Hostile || unit.id == "kira_voss" {
                unit.incapacitated = true;
                unit.health = 0;
            }
        }
        self.last_outcome = self.session.mission_outcome(&self.active_mission);
        if let Some(outcome) = &self.last_outcome {
            self.campaign.apply_injury_consequences(outcome, &self.data);
        }
        self.campaign.first_hour.stage = crate::first_hour::FirstHourStage::FirstReturn;
        self.state = AppState::Debrief;
    }
}
