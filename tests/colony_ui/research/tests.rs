use super::*;
use mirexis::data::GameData;

#[test]
fn pending_research_tracks_incomplete_doctrines_until_all_are_finished() {
    let data = GameData::load().unwrap();
    let mut campaign = CampaignState::new(&data);

    assert!(has_pending(&campaign));
    assert_eq!(
        campaign
            .strategy
            .research
            .iter()
            .filter(|research| !research.completed)
            .count(),
        3
    );
    campaign.strategy.research[0].completed = true;

    assert!(has_pending(&campaign));
    assert_eq!(
        campaign
            .strategy
            .research
            .iter()
            .filter(|research| !research.completed)
            .count(),
        2
    );

    for research in &mut campaign.strategy.research {
        research.completed = true;
    }
    assert!(!has_pending(&campaign));
}

#[test]
fn research_launcher_fits_the_operations_panel() {
    let launcher = research_launcher_bounds();
    assert!(launcher.x >= 878.0);
    assert!(launcher.right() <= 1240.0);
    assert!(launcher.bottom() <= 682.0);
    assert!(launcher.h >= 44.0);
}
