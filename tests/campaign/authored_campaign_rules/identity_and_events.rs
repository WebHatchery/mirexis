//! Character identity, injury, squad, and event regressions.

use super::*;

#[test]
fn squad_selection_enforces_reserves_and_a_three_colonist_limit() {
    let data = GameData::load().unwrap();
    let mut campaign = CampaignState::new(&data);
    assert_eq!(campaign.selected_squad_count(), SQUAD_LIMIT);
    assert_eq!(
        campaign
            .deployment_roster(&data, &data.mission)
            .iter()
            .filter(|unit| unit.team == Team::Colony)
            .count(),
        SQUAD_LIMIT
    );
    assert!(!campaign.can_toggle_deployment("sol_cairn"));
    assert!(campaign.can_toggle_deployment("kira_voss"));
    assert!(campaign.toggle_deployment("sol_cairn").is_err());
    assert!(!campaign.toggle_deployment("kira_voss").unwrap());
    assert!(campaign.can_toggle_deployment("sol_cairn"));
    campaign.roster[0].availability = Availability::Recovering;
    assert!(!campaign.can_toggle_deployment("kira_voss"));
    campaign.roster[0].availability = Availability::Ready;
    assert!(campaign.toggle_deployment("sol_cairn").unwrap());
    assert!(!campaign.can_toggle_deployment("kira_voss"));
    assert_eq!(campaign.selected_squad_count(), SQUAD_LIMIT);
    assert!(campaign
        .deployment_roster(&data, &data.mission)
        .iter()
        .any(|unit| unit.id == "sol_cairn"));
    assert!(!campaign
        .deployment_roster(&data, &data.mission)
        .iter()
        .any(|unit| unit.id == "kira_voss"));
}

#[test]
fn operation_xp_follows_the_deployed_squad() {
    let data = GameData::load().unwrap();
    let mut campaign = CampaignState::new(&data);
    let deployed_id = campaign
        .roster
        .iter()
        .find(|character| character.deployment_selected)
        .unwrap()
        .id
        .clone();
    let reserve_id = campaign
        .roster
        .iter()
        .find(|character| !character.deployment_selected)
        .unwrap()
        .id
        .clone();
    let mission = campaign.strategy.selected_mission().unwrap().clone();
    let outcome = MissionOutcome {
        result: ObjectiveState::Victory,
        colonists_deployed: SQUAD_LIMIT,
        colonists_incapacitated: Vec::new(),
        hostiles_neutralised: 2,
        materials_awarded: 7,
        biomass_awarded: 0,
        power_awarded: 0,
    };

    campaign.apply_mission_outcome(&outcome, &mission, &data);

    assert_eq!(
        campaign
            .roster
            .iter()
            .find(|character| character.id == deployed_id)
            .unwrap()
            .experience,
        VICTORY_OPERATION_XP
    );
    assert_eq!(
        campaign
            .roster
            .iter()
            .find(|character| character.id == reserve_id)
            .unwrap()
            .experience,
        0
    );
}

#[test]
fn injury_blocks_deployment_until_operations_recover_it() {
    let data = GameData::load().unwrap();
    let mut campaign = CampaignState::new(&data);
    let outcome = MissionOutcome {
        result: ObjectiveState::Failed,
        colonists_deployed: 4,
        colonists_incapacitated: vec![consequence("ilya_reed", "Ilya Reed")],
        hostiles_neutralised: 0,
        materials_awarded: 0,
        biomass_awarded: 0,
        power_awarded: 0,
    };
    let mission = campaign.strategy.selected_mission().unwrap().clone();
    campaign.apply_mission_outcome(&outcome, &mission, &data);
    assert_eq!(campaign.roster[2].availability, Availability::Recovering);
    assert_eq!(campaign.roster[2].traumas.len(), 1);
    assert!(!campaign
        .deployment_roster(&data, &data.mission)
        .iter()
        .any(|unit| unit.id == "ilya_reed"));
    for _ in 0..3 {
        campaign.advance_recovery();
    }
    assert_eq!(campaign.roster[2].availability, Availability::Ready);
    assert_eq!(campaign.roster[2].traumas.len(), 1);
}

#[test]
fn xeno_triage_shortens_new_injury_recovery() {
    let data = GameData::load().unwrap();
    let mut campaign = CampaignState::new(&data);
    campaign
        .strategy
        .research
        .iter_mut()
        .find(|research| research.id == "xeno_triage")
        .unwrap()
        .completed = true;
    let outcome = MissionOutcome {
        result: ObjectiveState::Failed,
        colonists_deployed: 4,
        colonists_incapacitated: vec![consequence("ilya_reed", "Ilya Reed")],
        hostiles_neutralised: 0,
        materials_awarded: 0,
        biomass_awarded: 0,
        power_awarded: 0,
    };
    let mission = campaign.strategy.selected_mission().unwrap().clone();
    campaign.apply_mission_outcome(&outcome, &mission, &data);
    assert_eq!(campaign.roster[2].injuries[0].recovery_operations, 2);
}

#[test]
fn colony_conversations_remember_each_heard_story_beat() {
    let data = GameData::load().unwrap();
    let mut campaign = CampaignState::new(&data);

    campaign.acknowledge_colonist("mara_venn");
    campaign.acknowledge_colonist("mara_venn");
    assert!(campaign.colony_story.has_heard("mara_arrival"));
    assert_eq!(campaign.colony_story.archived_notes().len(), 1);
    assert_eq!(
        campaign.colony_story.archived_notes()[0].speaker,
        "Mara Venn"
    );

    campaign.operations_completed = 1;
    campaign.first_hour.first_outcome_won = Some(true);
    campaign.acknowledge_colonist("mara_venn");
    assert!(campaign.colony_story.has_heard("mara_first_victory"));
    assert_eq!(campaign.colony_story.archived_notes().len(), 2);
}
