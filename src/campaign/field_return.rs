//! Campaign mutations for the squad's return-from-mission choice.

use super::*;
use crate::field_return::{self, FieldReturnRecord, PendingFieldReturn};

impl CampaignState {
    /// Queues the mission's return choice after a victory; failed operations
    /// withdraw under fire and leave nothing to decide.
    pub(super) fn queue_field_return(
        &mut self,
        outcome: &MissionOutcome,
        mission: &MissionInstance,
        deployed_ids: &[String],
        data: &GameData,
    ) {
        self.pending_field_return = None;
        if outcome.result != ObjectiveState::Victory {
            return;
        }
        let Some(definition) = field_return::definition(data, &mission.template_id) else {
            return;
        };
        let incapacitated = outcome
            .colonists_incapacitated
            .iter()
            .map(|entry| entry.id.clone())
            .collect::<Vec<_>>();
        let Some(speaker_ids) =
            field_return::pick_speakers(definition, &self.roster, deployed_ids, &incapacitated)
        else {
            return;
        };
        self.pending_field_return = Some(PendingFieldReturn {
            mission_id: mission.template_id.clone(),
            mission_name: mission.name.clone(),
            faction_id: mission.faction_id.clone(),
            speaker_ids,
        });
    }

    pub fn resolve_field_return(
        &mut self,
        choice_index: usize,
        data: &GameData,
    ) -> Result<String, String> {
        let pending = self
            .pending_field_return
            .clone()
            .ok_or_else(|| "No field return is waiting".to_owned())?;
        let choice = field_return::definition(data, &pending.mission_id)
            .and_then(|definition| definition.choices.get(choice_index))
            .ok_or_else(|| format!("Unknown field return choice {choice_index}"))?;
        let speaker_id = pending.speaker_ids[choice_index.min(1)].clone();
        let resources = &mut self.colony.resources;
        resources.materials += choice.materials;
        resources.biomass += choice.biomass;
        resources.power += choice.power;
        resources.food += choice.food;
        resources.alien_components += choice.alien_components;
        if let Some(faction) = self
            .strategy
            .factions
            .iter_mut()
            .find(|faction| faction.id == pending.faction_id)
        {
            faction.attention = (faction.attention + choice.attention).clamp(0, 100);
        }
        if choice.legacy_amount != 0 {
            let id = field_return::legacy_id(&pending.mission_id, &choice.id);
            if let Some(character) = self
                .roster
                .iter_mut()
                .find(|character| character.id == speaker_id)
            {
                if !character
                    .event_legacies
                    .iter()
                    .any(|legacy| legacy.id == id)
                {
                    character.event_legacies.push(CharacterLegacy {
                        id,
                        name: choice.legacy_name.clone(),
                        stat: choice.legacy_stat.clone(),
                        amount: choice.legacy_amount,
                    });
                }
            }
        }
        if pending.speaker_ids[0] != pending.speaker_ids[1] {
            self.strengthen_event_participants(&pending.speaker_ids);
        }
        self.field_return_log.push(FieldReturnRecord {
            mission_id: pending.mission_id,
            choice_id: choice.id.clone(),
            speaker_id,
            attention_change: choice.attention,
            operation: self.operations_completed,
        });
        self.pending_field_return = None;
        self.refresh_contact_completion(data);
        Ok(choice.label.clone())
    }

    pub fn field_return_resolved(&self, mission_id: &str) -> bool {
        self.field_return_log
            .iter()
            .any(|record| record.mission_id == mission_id)
    }
}
