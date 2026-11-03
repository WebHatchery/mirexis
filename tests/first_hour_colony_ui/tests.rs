use super::*;
use mirexis::first_hour::FirstHourStage;

fn progress(stage: FirstHourStage) -> FirstHourProgress {
    FirstHourProgress {
        stage,
        ..FirstHourProgress::default()
    }
}

fn engaged(operations_open: bool, dialogue_target: Option<&str>) -> ColonyEngagement<'_> {
    ColonyEngagement {
        operations_open,
        dialogue_target,
        ..ColonyEngagement::default()
    }
}

#[test]
fn mission_handoff_focus_walks_through_the_command_centre_to_briefing() {
    let progress = progress(FirstHourStage::PrepareFirstOperation);

    // Away from the Command Centre the gold route guides; nothing is boxed.
    assert!(focus_target(&progress, engaged(false, None)).is_none());

    let tag = Rect::new(600.0, 300.0, 180.0, 24.0);
    let in_reach = ColonyEngagement {
        operations_in_reach: true,
        interact_prompt: Some(tag),
        ..ColonyEngagement::default()
    };
    let use_target = focus_target(&progress, in_reach).unwrap();
    assert_eq!(use_target.0, tag);

    let station = ColonyEngagement {
        station_open: Some(COMMAND_CENTRE_ID),
        ..ColonyEngagement::default()
    };
    let route = focus_target(&progress, station).unwrap();
    assert_eq!(route.0, mirexis::colony_stations::panel::route_bounds(0));

    let open = focus_target(&progress, engaged(true, None)).unwrap();
    assert_eq!(open.0, mirexis::colony_ui::mission_briefing_bounds());
    assert_eq!(open.1, "BRIEF SELECTED MISSION");
}

#[test]
fn second_operation_focus_keeps_the_handoff_actionable() {
    let progress = progress(FirstHourStage::SecondOperation);
    let target = focus_target(&progress, engaged(true, None)).unwrap();

    assert_eq!(target.0, BRIEFING_BUTTON);
    assert_eq!(target.1, "BRIEF SELECTED MISSION");
}

#[test]
fn investment_focus_covers_all_equal_preparation_choices() {
    let progress = progress(FirstHourStage::MakeInvestment);
    let target = focus_target(&progress, engaged(true, None)).unwrap();

    assert_eq!(target.0, INVESTMENT_CHOICES);
    assert_eq!(target.1, "CHOOSE PREPARATION");
    assert!(target.0.contains(Vec2::new(900.0, 520.0)));
}

#[test]
fn colony_focus_is_hidden_when_guidance_is_disabled_or_help_is_open() {
    let mut progress = progress(FirstHourStage::SecondOperation);
    progress.guidance_enabled = false;
    assert!(focus_target(&progress, engaged(false, None)).is_none());

    progress.guidance_enabled = true;
    progress.help_open = true;
    assert!(focus_target(&progress, engaged(false, None)).is_none());
}

#[test]
fn required_first_hour_dialogues_focus_their_continue_control() {
    let mara = progress(FirstHourStage::MeetCoordinator);
    let ilya = progress(FirstHourStage::FirstReturnColony);

    for (progress, character_id) in [(&mara, "mara_venn"), (&ilya, "ilya_reed")] {
        let target = focus_target(progress, engaged(false, Some(character_id))).unwrap();
        assert_eq!(
            target.0,
            mirexis::colony_exploration::dialogue_continue_button_bounds()
        );
        assert_eq!(target.1, "CONTINUE");
    }
    assert!(focus_target(&mara, engaged(false, Some("sol_cairn"))).is_none());
    assert!(focus_target(&mara, engaged(false, None)).is_none());
}

#[test]
fn dialogue_continue_button_stays_inside_the_conversation_panel() {
    let button = mirexis::colony_exploration::dialogue_continue_button_bounds();
    let panel = Rect::new(66.0, 400.0, 722.0, 170.0);

    assert!(button.x >= panel.x);
    assert!(button.y >= panel.y);
    assert!(button.right() <= panel.right());
    assert!(button.bottom() <= panel.bottom());
}

#[test]
fn briefing_focus_moves_to_deploy_for_a_ready_squad() {
    let data = mirexis::data::GameData::load().expect("embedded data loads");
    let mut campaign = mirexis::campaign::CampaignState::new(&data);
    campaign.first_hour.stage = FirstHourStage::FirstBriefing;

    assert_eq!(
        briefing_focus_target(&campaign.first_hour, &campaign, &data),
        Some(mirexis::briefing_deployment_ui::deploy_button_bounds())
    );
}

#[test]
fn briefing_focus_recovers_to_a_selectable_row_when_the_squad_is_empty() {
    let data = mirexis::data::GameData::load().expect("embedded data loads");
    let mut campaign = mirexis::campaign::CampaignState::new(&data);
    campaign.first_hour.stage = FirstHourStage::FirstBriefing;
    for character in &mut campaign.roster {
        character.deployment_selected = false;
    }

    let expected = mirexis::briefing_deployment_ui::deployment_row_bounds(campaign.roster.len(), 0);
    assert_eq!(
        briefing_focus_target(&campaign.first_hour, &campaign, &data),
        Some(expected)
    );
}
