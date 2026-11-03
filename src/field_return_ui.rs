//! Return-from-mission screen: two squad members each pitch one call for the
//! trip home, and the player picks whose call the squad follows.

use crate::campaign::CampaignState;
use crate::data::{FieldReturnChoiceDef, GameData};
use crate::field_return::{self, PendingFieldReturn};
use crate::ui::{UiAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::ui_widgets::button_with_state;
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::{
    dark, draw_surface, draw_text_block, draw_ui_text_ex, SurfaceStyle, TextStyle,
};
use macroquad_toolkit::ui::VirtualUi;

const BANNER: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: LOGICAL_WIDTH,
    h: 190.0,
};

pub fn choice_card_bounds(index: usize) -> Rect {
    Rect::new(80.0 + index as f32 * 572.0, 214.0, 548.0, 456.0)
}

pub fn choice_button_bounds(index: usize) -> Rect {
    let card = choice_card_bounds(index);
    Rect::new(card.x + 20.0, card.bottom() - 72.0, card.w - 40.0, 54.0)
}

fn text(value: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_ui_text_ex(value, x, y, TextStyle::new(size, color).params());
}

/// Terrain atlas cell and accent for the hostile power the squad just fought.
fn faction_art(faction_id: &str) -> (usize, Color) {
    match faction_id {
        "directorate" => (10, Color::new(1.0, 0.42, 0.28, 1.0)),
        "ascendants" => (11, Color::new(0.74, 0.54, 1.0, 1.0)),
        _ => (9, Color::new(0.62, 0.88, 0.35, 1.0)),
    }
}

pub fn draw(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    ui: &VirtualUi,
    focus: usize,
) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mouse = crate::ui::pointer_position(ui);
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.02, 0.035, 0.045, 1.0),
    );
    let Some(pending) = campaign.pending_field_return.as_ref() else {
        return actions;
    };
    let Some(definition) = field_return::definition(data, &pending.mission_id) else {
        return actions;
    };
    let (terrain, accent) = faction_art(&pending.faction_id);
    visuals.draw_atlas_cell(assets, &visuals.terrain, terrain, BANNER, WHITE);
    draw_rectangle(
        BANNER.x,
        BANNER.y,
        BANNER.w,
        BANNER.h,
        Color::new(0.01, 0.02, 0.03, 0.78),
    );
    draw_rectangle(BANNER.x, BANNER.bottom() - 2.0, BANNER.w, 2.0, accent);
    text(
        &format!(
            "RETURN FROM MISSION // {}",
            pending.mission_name.to_uppercase()
        ),
        80.0,
        46.0,
        15.0,
        accent,
    );
    text(&definition.title, 80.0, 90.0, 34.0, dark::TEXT_BRIGHT);
    draw_text_block(
        &definition.scene,
        80.0,
        106.0,
        1120.0,
        70.0,
        18.0,
        5.0,
        dark::TEXT,
    );
    let faction_name = campaign
        .strategy
        .factions
        .iter()
        .find(|faction| faction.id == pending.faction_id)
        .map_or(pending.faction_id.as_str(), |faction| faction.name.as_str());
    for (index, choice) in definition.choices.iter().take(2).enumerate() {
        let card = ChoiceCard {
            index,
            choice,
            pending,
            faction_name,
            accent,
            focused: focus == index,
        };
        if draw_choice(&card, campaign, data, assets, visuals, mouse) {
            actions.push(UiAction::ResolveFieldReturn(index));
        }
    }
    if pending.speaker_ids[0] != pending.speaker_ids[1] {
        text(
            "Whichever call you take, the two of them settle it together: their bond deepens.",
            80.0,
            700.0,
            14.0,
            dark::TEXT_DIM,
        );
    }
    actions
}

struct ChoiceCard<'a> {
    index: usize,
    choice: &'a FieldReturnChoiceDef,
    pending: &'a PendingFieldReturn,
    faction_name: &'a str,
    accent: Color,
    focused: bool,
}

fn draw_choice(
    card: &ChoiceCard,
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
) -> bool {
    let bounds = choice_card_bounds(card.index);
    let highlighted = card.focused || bounds.contains(mouse);
    draw_surface(
        bounds,
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.082, 0.99)).with_border(
            if highlighted { 2.0 } else { 1.0 },
            if highlighted {
                card.accent
            } else {
                Color::new(0.20, 0.36, 0.36, 1.0)
            },
        ),
    );
    let speaker_id = &card.pending.speaker_ids[card.index];
    let Some(speaker) = campaign
        .roster
        .iter()
        .find(|character| &character.id == speaker_id)
    else {
        return false;
    };
    crate::portrait_ui::draw_character_portrait(
        assets,
        visuals,
        Rect::new(bounds.x + 20.0, bounds.y + 20.0, 104.0, 132.0),
        &speaker.id,
        &speaker.name,
        card.accent,
    );
    let class_name = data
        .classes
        .iter()
        .find(|class| class.id == speaker.active_class)
        .map_or(speaker.active_class.as_str(), |class| class.name.as_str());
    let x = bounds.x + 144.0;
    text(&speaker.name, x, bounds.y + 46.0, 24.0, dark::TEXT_BRIGHT);
    text(
        &class_name.to_uppercase(),
        x,
        bounds.y + 68.0,
        13.0,
        dark::TEXT_DIM,
    );
    text("PROPOSES", x, bounds.y + 104.0, 13.0, card.accent);
    draw_text_block(
        &card.choice.label,
        x,
        bounds.y + 112.0,
        bounds.right() - x - 20.0,
        52.0,
        21.0,
        3.0,
        dark::TEXT_BRIGHT,
    );
    draw_text_block(
        &format!("\"{}\"", card.choice.pitch),
        bounds.x + 20.0,
        bounds.y + 172.0,
        bounds.w - 40.0,
        100.0,
        17.0,
        5.0,
        dark::TEXT,
    );
    draw_rectangle(
        bounds.x + 20.0,
        bounds.y + 284.0,
        bounds.w - 40.0,
        1.0,
        Color::new(0.20, 0.36, 0.36, 1.0),
    );
    let carried = speaker.event_legacies.iter().any(|legacy| {
        legacy.id == field_return::legacy_id(&card.pending.mission_id, &card.choice.id)
    });
    for (line, effect) in
        field_return::effect_lines(card.choice, card.faction_name, &speaker.name, carried)
            .iter()
            .enumerate()
    {
        let color = if effect.contains("ATTENTION") {
            if card.choice.attention > 0 {
                dark::WARNING
            } else {
                dark::POSITIVE
            }
        } else {
            dark::ACCENT
        };
        text(
            effect,
            bounds.x + 20.0,
            bounds.y + 310.0 + line as f32 * 22.0,
            16.0,
            color,
        );
    }
    let first_name = speaker.name.split(' ').next().unwrap_or(&speaker.name);
    button_with_state(
        choice_button_bounds(card.index),
        &format!("FOLLOW {}'S CALL", first_name.to_uppercase()),
        true,
        card.focused,
        mouse,
    )
}
