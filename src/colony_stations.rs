//! Colony buildings as walk-up stations: reach, approach points, and the work
//! each place offers. Every colony operation is reached by walking to a person
//! or a building; nothing waits behind a header menu.
pub mod panel;

use crate::campaign::CampaignState;
use crate::colony::{BuildingKind, BuildingState, ColonyState};
use crate::colony_exploration::{can_occupy_with_radius, grid_vec};
use crate::data::GameData;
use crate::ui::UiAction;
use crate::ui_action::OperationsFocus;
use macroquad::prelude::{vec2, Vec2};

/// Furthest a walker may stand from a building's plot edge and still use it.
pub const STATION_REACH: f32 = 0.62;
/// Clearance between a building's plot edge and an approach spot.
const APPROACH_GAP: f32 = 0.08;

/// Distance from `position` to the edge of the plot square at `plot`.
pub fn station_distance(plot: [i32; 2], position: Vec2) -> f32 {
    let center = grid_vec(plot);
    let dx = ((position.x - center.x).abs() - 0.5).max(0.0);
    let dy = ((position.y - center.y).abs() - 0.5).max(0.0);
    vec2(dx, dy).length()
}

pub fn nearest_station(colony: &ColonyState, position: Vec2) -> Option<&BuildingState> {
    colony
        .buildings
        .iter()
        .map(|building| (building, station_distance(building.position, position)))
        .filter(|(_, distance)| *distance <= STATION_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(building, _)| building)
}

pub fn station<'a>(colony: &'a ColonyState, building_id: &str) -> Option<&'a BuildingState> {
    colony
        .buildings
        .iter()
        .find(|building| building.id == building_id)
}

pub fn in_reach(colony: &ColonyState, building_id: &str, position: Vec2) -> bool {
    station(colony, building_id)
        .is_some_and(|building| station_distance(building.position, position) <= STATION_REACH)
}

/// The open spot beside a building that is closest to the walker.
pub fn approach_point(
    colony: &ColonyState,
    plot: [i32; 2],
    from: Vec2,
    player_radius: f32,
) -> Option<Vec2> {
    let center = grid_vec(plot);
    let offset = 0.5 + player_radius + APPROACH_GAP;
    let mut candidates: Vec<Vec2> = [
        (-1.0, 0.0),
        (1.0, 0.0),
        (0.0, -1.0),
        (0.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (1.0, 1.0),
    ]
    .into_iter()
    .map(|(x, y)| center + vec2(x, y) * offset)
    .collect();
    candidates.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    candidates
        .into_iter()
        .find(|spot| can_occupy_with_radius(colony, *spot, player_radius))
}

/// One piece of work a station offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationRoute {
    pub label: String,
    pub enabled: bool,
    pub actions: Vec<UiAction>,
}

impl StationRoute {
    fn new(label: impl Into<String>, enabled: bool, actions: Vec<UiAction>) -> Self {
        Self {
            label: label.into(),
            enabled,
            actions,
        }
    }
}

/// What a building is for, in one plain sentence.
pub fn station_purpose(kind: BuildingKind) -> &'static str {
    match kind {
        BuildingKind::CommandCentre => {
            "Mission offers, briefings, campaign decisions, and the colony's records."
        }
        BuildingKind::Barracks => "Training, techniques, and gear for every colonist.",
        BuildingKind::Infirmary => "Treatment for colonists carrying injuries home.",
        BuildingKind::ResearchAnnex => "Field doctrines compared and adopted here.",
        BuildingKind::SalvageYard => "Recovered objects sorted into materials or leads.",
        BuildingKind::Workshop => "Weapons and field equipment fitted to the squad.",
        BuildingKind::Barricade => "Cover for the colony when the assault arrives.",
        BuildingKind::Hydroponics => "Food for the colony and every deployment.",
        BuildingKind::PowerPlant => "Power for the colony's facilities.",
        BuildingKind::GeneLab => "Mutation evolution for colonists ready to change.",
        BuildingKind::Waystation => "Outsiders who might join the colony wait here.",
        BuildingKind::Commons => "A shared meal steadies the squad before it deploys.",
        BuildingKind::RelayMast => "Scans for fresh mission routes, at a cost in attention.",
        BuildingKind::Watchtower => "Watch over the western approach.",
        BuildingKind::RedoubtArsenal | BuildingKind::ChoirGarden | BuildingKind::ThresholdSpire => {
            "The colony's chosen future, made physical."
        }
    }
}

pub fn station_routes(
    campaign: &CampaignState,
    data: &GameData,
    building: &BuildingState,
) -> Vec<StationRoute> {
    if building.damaged {
        let cost = campaign
            .colony
            .repair_cost_for(&building.id)
            .unwrap_or_else(|| building.kind.repair_cost());
        return vec![StationRoute::new(
            format!("REPAIR // {cost} MAT"),
            campaign.colony.can_repair_building(&building.id),
            vec![UiAction::RepairBuilding(building.id.clone())],
        )];
    }
    let mut routes = function_routes(campaign, data, building);
    if let Some(route) = upgrade_route(campaign, building) {
        routes.push(route);
    }
    routes
}

fn function_routes(
    campaign: &CampaignState,
    data: &GameData,
    building: &BuildingState,
) -> Vec<StationRoute> {
    // Powered-only facility work keeps the plot-tap rules from build mode.
    let powered_action =
        crate::colony_map_ui::interaction::building_action(campaign, data, building);
    let powered = |label: String, action: UiAction| {
        let enabled = powered_action.as_ref() == Some(&action);
        StationRoute::new(label, enabled, vec![action])
    };
    match building.kind {
        BuildingKind::CommandCentre => {
            let mut routes = command_centre_routes(campaign);
            if campaign.first_hour.stage == crate::first_hour::FirstHourStage::Complete {
                routes.push(StationRoute::new(
                    "COLONY CONSTRUCTION",
                    true,
                    vec![UiAction::SetColonyBuildMode(true)],
                ));
            }
            routes
        }
        BuildingKind::Barracks => vec![StationRoute::new(
            "ROSTER // TRAINING",
            true,
            vec![UiAction::OpenRoster],
        )],
        BuildingKind::Workshop => vec![StationRoute::new(
            "SQUAD GEAR",
            true,
            vec![
                UiAction::OpenRoster,
                UiAction::SelectRosterView(crate::ui_action::RosterView::Equipment),
            ],
        )],
        BuildingKind::Infirmary => {
            let injured = campaign
                .roster
                .iter()
                .any(|character| !character.injuries.is_empty());
            vec![if injured {
                StationRoute::new(
                    crate::colony_exploration::dialogue::treatment_button_label(campaign),
                    campaign.can_treat_first_injury(),
                    vec![UiAction::TreatInjury],
                )
            } else {
                StationRoute::new("NO INJURIES TO TREAT", false, Vec::new())
            }]
        }
        BuildingKind::ResearchAnnex => {
            let pending = campaign
                .strategy
                .research
                .iter()
                .filter(|research| !research.completed)
                .count();
            vec![StationRoute::new(
                format!("FIELD DOCTRINES // {pending} OPEN"),
                true,
                vec![UiAction::OpenOperationsFocus(OperationsFocus::Research)],
            )]
        }
        BuildingKind::SalvageYard => vec![powered(
            crate::colony_ui::salvage::salvage_label(campaign),
            UiAction::OpenSalvage,
        )],
        BuildingKind::Commons => vec![powered(
            crate::colony_ui::commons::commons_button_label(
                campaign.commons_meal_operation == Some(campaign.operations_completed),
                campaign.selected_squad_count(),
                campaign.colony.resources.food,
                campaign.commons_meal_food_cost(),
            ),
            UiAction::HostCommonsMeal,
        )],
        BuildingKind::RelayMast => vec![powered(
            crate::colony_ui::relay::relay_button_label(
                campaign.strategy.campaign_complete,
                campaign.relay_scan_operation == Some(campaign.operations_completed),
                campaign.colony.resources.power,
                !campaign.strategy.factions.is_empty(),
            ),
            UiAction::RunRelayScan,
        )],
        BuildingKind::Waystation => campaign
            .available_outsider(data)
            .map(|outsider| {
                powered(
                    format!("RECRUIT {}", outsider.name.to_uppercase()),
                    UiAction::RecruitOutsider,
                )
            })
            .into_iter()
            .collect(),
        BuildingKind::GeneLab => vec![powered(
            crate::colony_exploration::dialogue::gene_lab_button_label(campaign),
            UiAction::OpenGeneLab,
        )],
        kind if kind.is_identity() => powered_action
            .clone()
            .map(|action| {
                let label = match action {
                    UiAction::PrepareIdentityBuilding => "PREPARE",
                    _ => "TEND",
                };
                StationRoute::new(label, true, vec![action])
            })
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

fn command_centre_routes(campaign: &CampaignState) -> Vec<StationRoute> {
    vec![
        StationRoute::new(
            "MISSIONS & OPERATIONS",
            true,
            vec![UiAction::OpenOperations],
        ),
        StationRoute::new(
            "COLONY STATUS",
            true,
            vec![UiAction::OpenOperationsFocus(OperationsFocus::Status)],
        ),
        StationRoute::new(
            format!(
                "FIELD NOTES // {}",
                campaign.colony_story.archived_notes().len()
            ),
            true,
            vec![UiAction::ToggleFieldNotes],
        ),
        StationRoute::new(
            format!("MEMORIAL // {}", crate::memorial_ui::record_count(campaign)),
            true,
            vec![UiAction::ToggleMemorial],
        ),
    ]
}

fn upgrade_route(campaign: &CampaignState, building: &BuildingState) -> Option<StationRoute> {
    if building.kind.upgrade_options().is_empty() {
        return None;
    }
    let (label, enabled) = if building.level >= 2 {
        ("UPGRADE // ACTIVE", false)
    } else if crate::colony_ui::upgrades::upgrade_queued(campaign, &building.id) {
        ("UPGRADE // QUEUED", false)
    } else if !campaign.colony.building_is_powered(&building.id) {
        ("UPGRADE // NEEDS POWER", false)
    } else {
        ("UPGRADE FACILITY", true)
    };
    Some(StationRoute::new(
        label,
        enabled,
        vec![
            UiAction::OpenFacilityUpgrade,
            UiAction::SelectUpgradeFacility(building.kind),
        ],
    ))
}
