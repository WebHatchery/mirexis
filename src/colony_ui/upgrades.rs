//! One-facility-at-a-time level-two choices for the colony's upgradeable facilities.

use crate::campaign::CampaignState;
use crate::colony::BuildingKind;
use crate::ui::UiAction;
use crate::ui_widgets::{button, button_with_state};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{
    dark, draw_surface_with_title, draw_text_block_ex, SurfaceStyle, TextStyle,
};

pub const UPGRADE_RECT: Rect = Rect::new(1064.0, 312.0, 176.0, 32.0);
pub const UPGRADE_PANEL: Rect = Rect::new(80.0, 34.0, 1120.0, 670.0);
pub const UPGRADEABLE_FACILITIES: [BuildingKind; 7] = [
    BuildingKind::CommandCentre,
    BuildingKind::Barracks,
    BuildingKind::Infirmary,
    BuildingKind::PowerPlant,
    BuildingKind::Hydroponics,
    BuildingKind::Workshop,
    BuildingKind::GeneLab,
];

pub fn draw_launcher(campaign: &CampaignState, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let available = UPGRADEABLE_FACILITIES.iter().any(|kind| {
        campaign.colony.buildings.iter().any(|building| {
            building.kind == *kind
                && building.level < 2
                && !building.damaged
                && campaign.colony.building_is_powered(&building.id)
                && !upgrade_queued(campaign, &building.id)
        })
    });
    let queued = UPGRADEABLE_FACILITIES.iter().any(|kind| {
        campaign
            .colony
            .buildings
            .iter()
            .any(|building| building.kind == *kind && upgrade_queued(campaign, &building.id))
    });
    let all_upgraded = UPGRADEABLE_FACILITIES.iter().all(|kind| {
        campaign
            .colony
            .buildings
            .iter()
            .any(|building| building.kind == *kind && building.level >= 2)
    });
    let (label, enabled) = if available {
        ("UPGRADES // CHOOSE", true)
    } else if queued {
        ("UPGRADES // QUEUED", false)
    } else if all_upgraded {
        ("UPGRADES // ACTIVE", false)
    } else {
        ("UPGRADES // REPAIR", false)
    };
    if button(UPGRADE_RECT, label, enabled, mouse) {
        actions.push(UiAction::OpenFacilityUpgrade);
    }
}

const LIST_X: f32 = 104.0;
const LIST_Y: f32 = 150.0;
const LIST_ROW: Rect = Rect::new(0.0, 0.0, 296.0, 60.0);
const LIST_STEP: f32 = 66.0;
const DETAIL_X: f32 = 424.0;
const CARD_WIDTH: f32 = 364.0;
const CARD_HEIGHT: f32 = 330.0;
const CARD_Y: f32 = 196.0;

/// The facility whose pair is shown: the chosen one, else the first ready,
/// else the first built.
pub fn shown_facility(
    campaign: &CampaignState,
    chosen: Option<BuildingKind>,
) -> Option<(BuildingKind, &crate::colony::BuildingState)> {
    let built = UPGRADEABLE_FACILITIES
        .into_iter()
        .filter_map(|kind| {
            campaign
                .colony
                .buildings
                .iter()
                .find(|building| building.kind == kind)
                .map(|building| (kind, building))
        })
        .collect::<Vec<_>>();
    chosen
        .and_then(|kind| built.iter().find(|(entry, _)| *entry == kind).copied())
        .or_else(|| {
            built
                .iter()
                .find(|(kind, building)| facility_status(campaign, *kind, building) == "READY")
                .copied()
        })
        .or_else(|| built.first().copied())
}

/// Why a facility's branches cannot be queued right now, named in full.
pub fn blocking_reason(
    campaign: &CampaignState,
    kind: BuildingKind,
    building: &crate::colony::BuildingState,
) -> Option<String> {
    let materials = campaign.colony.resources.materials;
    match facility_status(campaign, kind, building) {
        "LEVEL 2 ACTIVE" => Some("Level 2 is already active here.".to_owned()),
        "REPAIR FIRST" => Some("Repair this facility before choosing its branch.".to_owned()),
        "PROJECT QUEUED" => {
            Some("A branch is queued; it resolves after the next operation.".to_owned())
        }
        "NEEDS POWER" => {
            Some("Restore power to this facility before choosing a branch.".to_owned())
        }
        "NEEDS MATERIALS" => Some(format!(
            "Needs {} materials; the colony holds {materials}.",
            kind.upgrade_cost()
        )),
        _ => None,
    }
}

pub fn draw_modal(
    campaign: &CampaignState,
    chosen: Option<BuildingKind>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_rectangle(
        0.0,
        0.0,
        1280.0,
        720.0,
        Color::new(0.005, 0.012, 0.016, 0.62),
    );
    draw_surface_with_title(
        UPGRADE_PANEL,
        Some("FACILITY UPGRADES // LEVEL 2"),
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.080, 0.995))
            .with_border(2.0, dark::ACCENT)
            .with_header(48.0, Color::new(0.08, 0.13, 0.13, 1.0)),
        TextStyle::new(22.0, dark::TEXT_BRIGHT),
    );
    super::draw_ui_text_ex(
        &format!(
            "{} MATERIALS HELD  ·  EACH BRANCH COSTS {}  ·  RESOLVES AFTER THE NEXT OPERATION",
            campaign.colony.resources.materials,
            UPGRADEABLE_FACILITIES[0].upgrade_cost()
        ),
        LIST_X,
        122.0,
        TextStyle::new(15.0, dark::TEXT).params(),
    );
    let shown = shown_facility(campaign, chosen);
    let mut row_index = 0;
    for kind in UPGRADEABLE_FACILITIES {
        let Some(building) = campaign
            .colony
            .buildings
            .iter()
            .find(|building| building.kind == kind)
        else {
            continue;
        };
        let row = Rect::new(
            LIST_X,
            LIST_Y + row_index as f32 * LIST_STEP,
            LIST_ROW.w,
            LIST_ROW.h,
        );
        let selected = shown.is_some_and(|(entry, _)| entry == kind);
        if button_with_state(row, "", true, selected, mouse) {
            actions.push(UiAction::SelectUpgradeFacility(kind));
        }
        let status = facility_status(campaign, kind, building);
        super::draw_ui_text_ex(
            &kind.name().to_uppercase(),
            row.x + 14.0,
            row.y + 25.0,
            TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
        );
        super::draw_ui_text_ex(
            status,
            row.x + 14.0,
            row.y + 46.0,
            TextStyle::new(14.0, facility_status_color(status)).params(),
        );
        row_index += 1;
    }
    if let Some((kind, building)) = shown {
        draw_facility_pair(campaign, kind, building, mouse, actions);
    }
    if button(
        Rect::new(950.0, 658.0, 218.0, 38.0),
        "BACK TO OPERATIONS",
        true,
        mouse,
    ) {
        actions.push(UiAction::CloseFacilityUpgrade);
    }
}

fn draw_facility_pair(
    campaign: &CampaignState,
    kind: BuildingKind,
    building: &crate::colony::BuildingState,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    super::draw_ui_text_ex(
        &format!("{} // CHOOSE ONE BRANCH", kind.name().to_uppercase()),
        DETAIL_X,
        176.0,
        TextStyle::new(20.0, dark::TEXT_BRIGHT).params(),
    );
    let (queue_label, can_queue) = upgrade_button_state(
        building.level,
        building.damaged,
        campaign.colony.building_is_powered(&building.id),
        upgrade_queued(campaign, &building.id),
        campaign.colony.resources.materials,
        kind.upgrade_cost(),
    );
    let reason = blocking_reason(campaign, kind, building);
    for (index, option) in kind.upgrade_options().iter().enumerate() {
        let card = Rect::new(
            DETAIL_X + index as f32 * (CARD_WIDTH + 24.0),
            CARD_Y,
            CARD_WIDTH,
            CARD_HEIGHT,
        );
        draw_rectangle(
            card.x,
            card.y,
            card.w,
            card.h,
            Color::new(0.035, 0.085, 0.085, 1.0),
        );
        draw_rectangle_lines(
            card.x,
            card.y,
            card.w,
            card.h,
            1.0,
            Color::new(0.24, 0.50, 0.46, 0.95),
        );
        super::draw_ui_text_ex(
            if index == 0 { "BRANCH A" } else { "BRANCH B" },
            card.x + 18.0,
            card.y + 28.0,
            TextStyle::new(13.0, dark::ACCENT).params(),
        );
        super::draw_ui_text_ex(
            option.name,
            card.x + 18.0,
            card.y + 58.0,
            TextStyle::new(22.0, dark::TEXT_BRIGHT).params(),
        );
        super::draw_ui_text_ex(
            "LEVEL 2 OUTCOME",
            card.x + 18.0,
            card.y + 92.0,
            TextStyle::new(13.0, dark::ACCENT).params(),
        );
        draw_text_block_ex(
            option.description,
            card.x + 18.0,
            card.y + 100.0,
            card.w - 36.0,
            90.0,
            TextStyle::new(17.0, dark::TEXT).with_line_gap(3.0),
            14.0,
        );
        let action = Rect::new(card.x + 18.0, card.bottom() - 108.0, card.w - 36.0, 44.0);
        if button(
            action,
            &if can_queue {
                format!("QUEUE {}", queue_label.trim_start_matches("QUEUE // "))
            } else {
                queue_label.clone()
            },
            can_queue,
            mouse,
        ) {
            actions.push(UiAction::QueueFacilityUpgrade(
                building.id.clone(),
                option.id.to_owned(),
            ));
        }
        if let Some(reason) = &reason {
            draw_text_block_ex(
                reason,
                card.x + 18.0,
                action.bottom() + 6.0,
                card.w - 36.0,
                48.0,
                TextStyle::new(14.0, dark::WARNING).with_line_gap(2.0),
                12.0,
            );
        }
    }
}

pub fn facility_status_color(status: &str) -> Color {
    match status {
        "READY" | "LEVEL 2 ACTIVE" => dark::POSITIVE,
        "PROJECT QUEUED" => dark::ACCENT,
        "REPAIR FIRST" => dark::NEGATIVE,
        _ => dark::WARNING,
    }
}

pub fn upgrade_button_state(
    level: u8,
    damaged: bool,
    powered: bool,
    queued: bool,
    materials: i32,
    cost: i32,
) -> (String, bool) {
    if level >= 2 {
        ("LEVEL 2 ACTIVE".to_owned(), false)
    } else if damaged {
        ("REPAIR FIRST".to_owned(), false)
    } else if queued {
        ("PROJECT QUEUED".to_owned(), false)
    } else if !powered {
        ("NEED POWER".to_owned(), false)
    } else if materials < cost {
        (format!("NEED {cost} MAT"), false)
    } else {
        (format!("QUEUE // {cost} MAT"), true)
    }
}

pub fn upgrade_queued(campaign: &CampaignState, building_id: &str) -> bool {
    campaign
        .colony
        .facility_upgrade_queue
        .iter()
        .any(|project| project.building_id == building_id)
}

pub fn facility_status(
    campaign: &CampaignState,
    kind: BuildingKind,
    building: &crate::colony::BuildingState,
) -> &'static str {
    if building.level >= 2 {
        "LEVEL 2 ACTIVE"
    } else if building.damaged {
        "REPAIR FIRST"
    } else if upgrade_queued(campaign, &building.id) {
        "PROJECT QUEUED"
    } else if !campaign.colony.building_is_powered(&building.id) {
        "NEEDS POWER"
    } else if campaign.colony.resources.materials < kind.upgrade_cost() {
        "NEEDS MATERIALS"
    } else {
        "READY"
    }
}
