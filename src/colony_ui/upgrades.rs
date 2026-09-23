//! Touch-visible level-two choices for the colony's upgradeable facilities.

use crate::campaign::CampaignState;
use crate::colony::BuildingKind;
use crate::ui::UiAction;
use crate::ui_widgets::button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{
    dark, draw_surface_with_title, draw_text_block_ex, SurfaceStyle, TextStyle,
};
use macroquad_toolkit::ui::RectExt;

pub const UPGRADE_RECT: Rect = Rect::new(1064.0, 312.0, 176.0, 32.0);
pub const UPGRADE_PANEL: Rect = Rect::new(80.0, 34.0, 1120.0, 670.0);
pub const CONTENT_RECT: Rect = Rect::new(104.0, 0.0, 1072.0, 0.0);
pub const FACILITY_LIST_Y: f32 = 143.0;
pub const FACILITY_ROW_STEP: f32 = 127.0;
pub const FACILITY_ROW_HEIGHT: f32 = 122.0;
pub const FACILITY_COLUMN_WIDTH: f32 = 530.0;
pub const OPTION_CARD_WIDTH: f32 = 253.0;
pub const OPTION_CARD_HEIGHT: f32 = 86.0;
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

pub fn draw_modal(campaign: &CampaignState, mouse: Vec2, actions: &mut Vec<UiAction>) {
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
        "CHOOSE ONE UPGRADE FOR EACH FACILITY",
        CONTENT_RECT.x,
        112.0,
        TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
    );
    super::draw_ui_text_ex(
        "PROJECT RESOLVES AFTER THE NEXT OPERATION",
        CONTENT_RECT.x,
        134.0,
        TextStyle::new(15.0, dark::TEXT).params(),
    );
    super::draw_ui_text_ex(
        &format!("{} MATERIALS", campaign.colony.resources.materials),
        CONTENT_RECT.right() - 280.0,
        111.0,
        TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
    );
    let cost_note = format!(
        "EACH LEVEL 2 UPGRADE COSTS {}",
        UPGRADEABLE_FACILITIES[0].upgrade_cost()
    );
    super::draw_ui_text_ex(
        &cost_note,
        CONTENT_RECT.right() - 280.0,
        133.0,
        TextStyle::new(15.0, dark::ACCENT).params(),
    );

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
        let column = row_index % 2;
        let row = row_index / 2;
        let origin = vec2(
            CONTENT_RECT.x + column as f32 * (FACILITY_COLUMN_WIDTH + 12.0),
            FACILITY_LIST_Y + row as f32 * FACILITY_ROW_STEP,
        );
        draw_facility_row(campaign, kind, building, origin, mouse, actions);
        row_index += 1;
    }
    if let Some(message) = upgrade_message(campaign) {
        super::draw_ui_text_ex(
            message,
            CONTENT_RECT.x,
            678.0,
            TextStyle::new(15.0, dark::WARNING).params(),
        );
    }
    draw_line(
        CONTENT_RECT.x,
        650.0,
        CONTENT_RECT.right(),
        650.0,
        1.0,
        Color::new(0.16, 0.30, 0.30, 0.8),
    );
    if button(
        Rect::new(950.0, 658.0, 218.0, 38.0),
        "BACK TO OPERATIONS",
        true,
        mouse,
    ) {
        actions.push(UiAction::CloseFacilityUpgrade);
    }
}

pub fn draw_facility_row(
    campaign: &CampaignState,
    kind: BuildingKind,
    building: &crate::colony::BuildingState,
    origin: Vec2,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let row = Rect::new(
        origin.x,
        origin.y,
        FACILITY_COLUMN_WIDTH,
        FACILITY_ROW_HEIGHT,
    );
    let status = facility_status(campaign, kind, building);
    draw_rectangle(
        row.x,
        row.y,
        row.w,
        row.h,
        Color::new(0.025, 0.055, 0.060, 1.0),
    );
    draw_rectangle_lines(
        row.x,
        row.y,
        row.w,
        row.h,
        1.0,
        Color::new(0.12, 0.25, 0.25, 0.9),
    );
    draw_rectangle(row.x, row.y, 3.0, row.h, facility_status_color(status));
    super::draw_ui_text_ex(
        &kind.name().to_uppercase(),
        row.x + 12.0,
        row.y + 23.0,
        TextStyle::new(18.0, dark::TEXT_BRIGHT).params(),
    );
    let status_width = measure_text(status, None, 15, 1.0).width;
    super::draw_ui_text_ex(
        status,
        row.right() - status_width - 10.0,
        row.y + 22.0,
        TextStyle::new(15.0, facility_status_color(status)).params(),
    );

    let queued = upgrade_queued(campaign, &building.id);
    let (queue_label, can_queue) = upgrade_button_state(
        building.level,
        building.damaged,
        campaign.colony.building_is_powered(&building.id),
        queued,
        campaign.colony.resources.materials,
        kind.upgrade_cost(),
    );
    for (option_index, option) in kind.upgrade_options().iter().enumerate() {
        let option_card = Rect::new(
            row.x + 8.0 + option_index as f32 * (OPTION_CARD_WIDTH + 8.0),
            row.y + 29.0,
            OPTION_CARD_WIDTH,
            OPTION_CARD_HEIGHT,
        );
        draw_option_card(
            option_card,
            option_index,
            option,
            UpgradeCardState {
                queue_label: &queue_label,
                can_queue,
                cost: kind.upgrade_cost(),
            },
            mouse,
            building,
            actions,
        );
    }
}

pub struct UpgradeCardState<'a> {
    queue_label: &'a str,
    can_queue: bool,
    cost: i32,
}

pub fn draw_option_card(
    card: Rect,
    option_index: usize,
    option: &crate::colony::FacilityUpgradeOption,
    state: UpgradeCardState<'_>,
    mouse: Vec2,
    building: &crate::colony::BuildingState,
    actions: &mut Vec<UiAction>,
) {
    let UpgradeCardState {
        queue_label,
        can_queue,
        cost,
    } = state;
    let hovered = can_queue && card.contains_point(mouse);
    draw_rectangle(
        card.x,
        card.y,
        card.w,
        card.h,
        if hovered {
            Color::new(0.075, 0.20, 0.18, 1.0)
        } else {
            Color::new(0.035, 0.085, 0.085, 1.0)
        },
    );
    draw_rectangle_lines(
        card.x,
        card.y,
        card.w,
        card.h,
        1.0,
        if hovered {
            Color::new(0.50, 0.94, 0.82, 1.0)
        } else {
            Color::new(0.24, 0.50, 0.46, 0.95)
        },
    );
    draw_rectangle(
        card.x,
        card.y,
        3.0,
        card.h,
        if option_index == 0 {
            dark::ACCENT
        } else {
            Color::new(0.24, 0.48, 0.45, 1.0)
        },
    );
    super::draw_ui_text_ex(
        option.name,
        card.x + 10.0,
        card.y + 19.0,
        TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block_ex(
        option.description,
        card.x + 10.0,
        card.y + 24.0,
        card.w - 20.0,
        43.0,
        TextStyle::new(14.0, dark::TEXT).with_line_gap(1.0),
        12.0,
    );
    super::draw_ui_text_ex(
        &format!("{cost} MAT · {}", compact_action_label(queue_label)),
        card.x + 10.0,
        card.y + 78.0,
        TextStyle::new(
            15.0,
            if can_queue {
                Color::new(0.68, 1.0, 0.88, 1.0)
            } else {
                dark::TEXT
            },
        )
        .params(),
    );
    if hovered && is_mouse_button_released(MouseButton::Left) {
        actions.push(UiAction::QueueFacilityUpgrade(
            building.id.clone(),
            option.id.to_owned(),
        ));
    }
}

pub fn compact_action_label(label: &str) -> &str {
    match label {
        "LEVEL 2 ACTIVE" => "ACTIVE",
        "REPAIR FIRST" => "REPAIR",
        "PROJECT QUEUED" => "QUEUED",
        "NEED POWER" => "POWER",
        "NEED 55 MAT" => "NEED MAT",
        _ => "QUEUE",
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

pub fn upgrade_message(campaign: &CampaignState) -> Option<&'static str> {
    if UPGRADEABLE_FACILITIES.iter().any(|kind| {
        campaign.colony.buildings.iter().any(|building| {
            building.kind == *kind
                && building.level < 2
                && !building.damaged
                && campaign.colony.building_is_powered(&building.id)
                && !upgrade_queued(campaign, &building.id)
                && campaign.colony.resources.materials < kind.upgrade_cost()
        })
    }) {
        Some("INSUFFICIENT MATERIALS // 55 REQUIRED")
    } else if UPGRADEABLE_FACILITIES.iter().any(|kind| {
        campaign
            .colony
            .buildings
            .iter()
            .any(|building| building.kind == *kind && building.level < 2 && building.damaged)
    }) {
        Some("REPAIR A FACILITY BEFORE CHOOSING ITS BRANCH")
    } else if UPGRADEABLE_FACILITIES.iter().any(|kind| {
        campaign.colony.buildings.iter().any(|building| {
            building.kind == *kind
                && building.level < 2
                && !building.damaged
                && !campaign.colony.building_is_powered(&building.id)
                && !upgrade_queued(campaign, &building.id)
        })
    }) {
        Some("RESTORE POWER BEFORE CHOOSING A FACILITY BRANCH")
    } else {
        None
    }
}
