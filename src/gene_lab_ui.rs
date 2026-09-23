//! Gene Lab mutation research and evolution presentation.

use crate::campaign::CampaignState;
use crate::colony::{BuildingKind, STABILISATION_WING_UPGRADE};
use crate::data::GameData;
use crate::ui::{UiAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::ui_widgets::{button, button_with_state};
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{draw_ui_text_ex, VirtualUi};

pub fn character_list_row_layout(roster_len: usize) -> (f32, f32) {
    if roster_len <= 5 {
        return (88.0, 72.0);
    }
    let row_step = (414.0 / roster_len as f32).min(88.0);
    (row_step, (row_step - 4.0).max(50.0))
}

pub fn evolution_button_label(affordable: bool, biomass_cost: i32) -> String {
    if affordable {
        format!("EVOLVE // {} BIOMASS", biomass_cost)
    } else {
        format!("NEEDS {} BIOMASS", biomass_cost)
    }
}

pub const EVOLUTION_OPTION_START_Y: f32 = 348.0;
pub const EVOLUTION_OPTION_STEP_Y: f32 = 118.0;

pub fn evolution_option_y(index: usize) -> f32 {
    EVOLUTION_OPTION_START_Y + index as f32 * EVOLUTION_OPTION_STEP_Y
}

pub fn draw_gene_lab(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    ui: &VirtualUi,
) -> Vec<UiAction> {
    let mouse = crate::ui::pointer_position(ui);
    let mut actions = Vec::new();
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.025, 0.04, 0.055, 1.0),
    );
    draw_header(campaign);
    draw_character_list(campaign, data, assets, visuals, mouse, &mut actions);
    draw_evolution_panel(campaign, data, assets, visuals, mouse, &mut actions);
    draw_ui_text_ex(
        "TOUCH / MOUSE // TAP COLONIST · EVOLUTION · COLONY  //  PAD // D-PAD · A · B",
        28.0,
        707.0,
        TextStyle::new(10.0, dark::TEXT_DIM).params(),
    );
    actions
}

pub fn draw_header(campaign: &CampaignState) {
    draw_surface(
        Rect::new(18.0, 16.0, LOGICAL_WIDTH - 36.0, 66.0),
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.085, 0.98))
            .with_border(1.0, Color::new(0.22, 0.62, 0.56, 0.8))
            .with_left_accent(5.0, Color::new(0.62, 0.86, 0.42, 1.0)),
    );
    draw_ui_text_ex(
        "GENE LAB",
        42.0,
        57.0,
        TextStyle::new(30.0, dark::TEXT_BRIGHT).params(),
    );
    draw_ui_text_ex(
        "MUTATION RESEARCH // STABILIZATION // EVOLUTION",
        230.0,
        54.0,
        TextStyle::new(15.0, dark::ACCENT).params(),
    );
    draw_ui_text_ex(
        &format!(
            "BIOMASS {}  //  POWER {}/{}",
            campaign.colony.resources.biomass,
            campaign.colony.power_supply(),
            campaign.colony.power_demand()
        ),
        990.0,
        54.0,
        TextStyle::new(15.0, dark::TEXT).params(),
    );
}

pub fn draw_character_list(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let panel = Rect::new(18.0, 96.0, 300.0, 580.0);
    draw_surface_with_title(
        panel,
        Some("COLONIST MUTATIONS"),
        &SurfaceStyle::new(Color::new(0.04, 0.06, 0.07, 0.98))
            .with_border(1.0, Color::new(0.19, 0.40, 0.40, 0.9))
            .with_header(42.0, Color::new(0.06, 0.10, 0.11, 1.0)),
        TextStyle::new(17.0, dark::TEXT),
    );
    let (row_step, row_height) = character_list_row_layout(campaign.roster.len());
    let compact = campaign.roster.len() > 5;
    for (index, character) in campaign.roster.iter().enumerate() {
        let mutation = data
            .mutations
            .iter()
            .find(|mutation| mutation.id == character.mutation_id);
        let mutation_name =
            mutation.map_or(character.mutation_id.as_str(), |entry| entry.name.as_str());
        let status = if character.mutation_evolution_id.is_empty() {
            if mutation.is_some_and(|entry| entry.evolutions.is_empty()) {
                "STABLE"
            } else {
                "READY"
            }
        } else {
            "EVOLVED"
        };
        let row = Rect::new(36.0, 154.0 + index as f32 * row_step, 264.0, row_height);
        if button_with_state(
            row,
            "",
            true,
            character.id == campaign.selected_character_id,
            mouse,
        ) {
            actions.push(UiAction::SelectColonist(character.id.clone()));
        }
        crate::portrait_ui::draw_character_portrait(
            assets,
            visuals,
            if compact {
                Rect::new(42.0, row.y + 3.0, 48.0, row_height - 6.0)
            } else {
                Rect::new(42.0, row.y + 6.0, 54.0, 60.0)
            },
            &character.id,
            &character.name,
            if character.id == campaign.selected_character_id {
                dark::POSITIVE
            } else {
                Color::new(0.24, 0.48, 0.44, 1.0)
            },
        );
        draw_ui_text_ex(
            &format!(
                "{}{}",
                if character.id == campaign.selected_character_id {
                    "> "
                } else {
                    ""
                },
                character.name.to_uppercase()
            ),
            row.x + 70.0,
            row.y + if compact { 20.0 } else { 28.0 },
            TextStyle::new(14.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            &format!("{} // {}", mutation_name.to_uppercase(), status),
            row.x + 70.0,
            row.y + if compact { 39.0 } else { 51.0 },
            TextStyle::new(13.0, dark::TEXT).params(),
        );
    }
    let evolution_note = if campaign
        .colony
        .has_active_upgrade(BuildingKind::GeneLab, STABILISATION_WING_UPGRADE)
    {
        "Evolution is irreversible. Stabilisation Wing suppresses this expression's complications while the lab is online."
    } else {
        "Evolution is irreversible. Every gift carries a complication into later deployments."
    };
    draw_text_block(
        evolution_note,
        40.0,
        if compact { 574.0 } else { 592.0 },
        252.0,
        62.0,
        14.0,
        4.0,
        dark::TEXT,
    );
}

pub fn draw_evolution_panel(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let panel = Rect::new(336.0, 96.0, 926.0, 580.0);
    draw_surface_with_title(
        panel,
        Some("EVOLUTION CHAMBER"),
        &SurfaceStyle::new(Color::new(0.055, 0.07, 0.08, 0.98))
            .with_border(1.0, Color::new(0.25, 0.38, 0.40, 0.8))
            .with_header(42.0, Color::new(0.08, 0.105, 0.115, 1.0)),
        TextStyle::new(17.0, dark::TEXT),
    );
    let Some(character) = campaign.selected_character() else {
        return;
    };
    let Some(mutation) = data
        .mutations
        .iter()
        .find(|mutation| mutation.id == character.mutation_id)
    else {
        return;
    };
    let portrait = Rect::new(366.0, 158.0, 132.0, 152.0);
    crate::portrait_ui::draw_character_portrait(
        assets,
        visuals,
        portrait,
        &character.id,
        &character.name,
        Color::new(0.62, 0.86, 0.42, 1.0),
    );
    draw_anatomy_scan(portrait, &mutation.name);
    draw_ui_text_ex(
        &character.name,
        524.0,
        180.0,
        TextStyle::new(30.0, dark::TEXT_BRIGHT).params(),
    );
    draw_ui_text_ex(
        &format!("BASE EXPRESSION // {}", mutation.name.to_uppercase()),
        524.0,
        214.0,
        TextStyle::new(15.0, dark::ACCENT).params(),
    );

    if let Some(evolution) = mutation
        .evolutions
        .iter()
        .find(|evolution| evolution.id == character.mutation_evolution_id)
    {
        draw_ui_text_ex(
            &format!("EVOLVED // {}", evolution.name.to_uppercase()),
            524.0,
            278.0,
            TextStyle::new(24.0, dark::POSITIVE).params(),
        );
        draw_text_block(
            &evolution.description,
            524.0,
            304.0,
            650.0,
            70.0,
            18.0,
            5.0,
            dark::TEXT,
        );
        draw_text_block(
            "The chamber has stabilized this expression. It cannot be replaced.",
            524.0,
            410.0,
            650.0,
            60.0,
            16.0,
            4.0,
            dark::TEXT,
        );
    } else if mutation.evolutions.is_empty() {
        draw_text_block(
            "No stable evolution path has been researched for this mutation.",
            524.0,
            278.0,
            650.0,
            80.0,
            19.0,
            5.0,
            dark::TEXT,
        );
    } else {
        draw_ui_text_ex(
            "CHOOSE ONE IRREVERSIBLE EXPRESSION",
            524.0,
            268.0,
            TextStyle::new(16.0, dark::WARNING).params(),
        );
        for (index, evolution) in mutation.evolutions.iter().enumerate() {
            let y = evolution_option_y(index);
            let biomass_cost = campaign.mutation_evolution_cost(evolution);
            let affordable = campaign.colony.resources.biomass >= biomass_cost;
            draw_surface(
                Rect::new(366.0, y, 840.0, 100.0),
                &SurfaceStyle::new(Color::new(0.06, 0.11, 0.11, 1.0))
                    .with_border(1.0, Color::new(0.22, 0.48, 0.42, 0.9)),
            );
            draw_ui_text_ex(
                &evolution.name.to_uppercase(),
                386.0,
                y + 32.0,
                TextStyle::new(21.0, dark::TEXT_BRIGHT).params(),
            );
            draw_text_block(
                &evolution.description,
                386.0,
                y + 44.0,
                500.0,
                48.0,
                15.0,
                3.0,
                dark::TEXT,
            );
            if button(
                Rect::new(930.0, y + 30.0, 250.0, 48.0),
                &evolution_button_label(affordable, biomass_cost),
                affordable,
                mouse,
            ) {
                actions.push(UiAction::ChooseMutationEvolution(
                    character.id.clone(),
                    evolution.id.clone(),
                ));
            }
        }
    }

    if button(
        Rect::new(1000.0, 622.0, 220.0, 40.0),
        "RETURN TO COLONY",
        true,
        mouse,
    ) {
        actions.push(UiAction::ReturnToColony);
    }
}

pub fn draw_anatomy_scan(rect: Rect, mutation: &str) {
    let scan = Color::new(0.55, 0.95, 0.56, 0.72);
    for index in 0..3 {
        let y = rect.y + 28.0 + index as f32 * 36.0;
        draw_line(rect.right() + 8.0, y, rect.right() + 22.0, y, 1.0, scan);
        draw_rectangle(
            rect.right() + 24.0,
            y - 3.0,
            44.0 + index as f32 * 18.0,
            6.0,
            Color::new(scan.r, scan.g, scan.b, 0.24),
        );
    }
    draw_text_ex(
        format!("BIO-SCAN // {}", mutation.to_uppercase()),
        rect.x,
        rect.bottom() + 18.0,
        TextStyle::new(13.0, Color::new(0.66, 0.98, 0.68, 1.0)).params(),
    );
}
