//! Colony hub presentation and strategic intent production.
pub mod operations;

use crate::campaign::CampaignState;
use crate::colony::{BuildingKind, SIGNAL_CARTOGRAPHY_UPGRADE};
use crate::data::GameData;
use crate::ui::UiAction;
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::*;

pub mod commons;
pub mod context;
pub mod decision_affordance;
pub mod decisions;
pub mod focus;
pub mod medical;
pub mod recruitment;
pub mod relay;
pub mod research;
pub mod research_affordance;
pub mod salvage;
pub mod scene;
pub mod upgrades;
pub use context::{ColonyDrawContext, ColonyDrawResult};
pub use scene::{colony_map_input_enabled, draw_colony};

// Dense late-campaign hubs share the built-in atlas and the heavier text pass.
pub fn draw_ui_text_ex<'a>(text: &str, x: f32, y: f32, params: TextParams<'a>) -> TextDimensions {
    crate::ui::draw_ui_text_ex(text, x, y, params)
}

// Operations panels combine several read-only presentation sources and a
// single returned action sink; the explicit arguments preserve that boundary.
#[allow(clippy::too_many_arguments)]
pub fn should_draw_colony_plan(campaign: &CampaignState) -> bool {
    !campaign.strategy.campaign_complete
}

pub const fn mission_briefing_bounds() -> Rect {
    Rect::new(878.0, 310.0, 362.0, 44.0)
}

pub fn draw_ending_card(campaign: &CampaignState, assets: &AssetManager, visuals: &VisualCatalog) {
    let (cell, accent) = match campaign.strategy.mirexis_path_id.as_str() {
        "human_redoubt" => (10, Color::new(0.36, 0.70, 0.88, 1.0)),
        "living_commonwealth" => (9, Color::new(0.64, 0.92, 0.38, 1.0)),
        "open_threshold" => (11, Color::new(0.72, 0.52, 1.0, 1.0)),
        _ => (2, dark::ACCENT),
    };
    let rect = Rect::new(878.0, 512.0, 80.0, 72.0);
    visuals.draw_atlas_cell(assets, &visuals.terrain, cell, rect, WHITE);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, accent);
    draw_line(
        rect.x + 8.0,
        rect.bottom() - 8.0,
        rect.right() - 8.0,
        rect.y + 8.0,
        2.0,
        accent,
    );
}

pub fn draw_epilogue_dossier(
    dossier: &crate::epilogue::EpilogueDossier,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_ui_text_ex(
        &format!("{} · LEGACY RECORDED", dossier.institution),
        878.0,
        604.0,
        TextStyle::new(14.0, dark::ACCENT).params(),
    );
    if colony_button(
        Rect::new(878.0, 620.0, 362.0, 42.0),
        "OPEN COLONY LEGACY REGISTER",
        true,
        mouse,
    ) {
        actions.push(UiAction::OpenOperationsFocus(
            crate::ui_action::OperationsFocus::Legacy,
        ));
    }
}

pub fn colony_button(rect: Rect, label: &str, enabled: bool, mouse: Vec2) -> bool {
    crate::ui_widgets::button(rect, label, enabled, mouse)
}
