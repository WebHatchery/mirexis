//! Labelled colonist profile: biography, origin, relationships, and history.

use super::*;
use crate::campaign::CharacterRecord;

const LEFT_X: f32 = 344.0;
const RIGHT_X: f32 = 800.0;
const TOP_Y: f32 = 414.0;

fn label(text: &str, x: f32, y: f32) {
    draw_ui_text_ex(text, x, y, TextStyle::new(15.0, dark::ACCENT).params());
}

pub fn draw_profile(
    campaign: &CampaignState,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    character: &CharacterRecord,
) {
    label("BIOGRAPHY", LEFT_X, TOP_Y);
    draw_text_block(
        &character.biography,
        LEFT_X,
        TOP_Y + 8.0,
        430.0,
        84.0,
        16.0,
        3.0,
        dark::TEXT,
    );
    label("ORIGIN", LEFT_X, TOP_Y + 116.0);
    let origin = if character.origin.is_empty() {
        "Colony founder".to_owned()
    } else if character.origin_description.is_empty() {
        character.origin.clone()
    } else {
        format!("{} — {}", character.origin, character.origin_description)
    };
    draw_text_block(
        &origin,
        LEFT_X,
        TOP_Y + 124.0,
        430.0,
        100.0,
        16.0,
        3.0,
        dark::TEXT,
    );
    draw_relationships(campaign, assets, visuals, character);
    label("HISTORY", RIGHT_X, TOP_Y + 116.0);
    let history = character_history(campaign, character)
        .unwrap_or_else(|| "No scars or event legacies recorded.".to_owned());
    draw_text_block(
        &history,
        RIGHT_X,
        TOP_Y + 124.0,
        412.0,
        100.0,
        15.0,
        3.0,
        dark::TEXT,
    );
}

fn draw_relationships(
    campaign: &CampaignState,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    character: &CharacterRecord,
) {
    label("RELATIONSHIPS", RIGHT_X, TOP_Y);
    let summaries = campaign.relationship_summaries(&character.id);
    if summaries.is_empty() {
        draw_ui_text_ex(
            "No bonds yet.",
            RIGHT_X,
            TOP_Y + 26.0,
            TextStyle::new(15.0, dark::TEXT_DIM).params(),
        );
        return;
    }
    let mut partners = campaign
        .relationships
        .iter()
        .filter_map(|relation| {
            let partner_id = if relation.first_id == character.id {
                &relation.second_id
            } else if relation.second_id == character.id {
                &relation.first_id
            } else {
                return None;
            };
            let partner = campaign
                .roster
                .iter()
                .find(|entry| &entry.id == partner_id)?;
            Some((relation.bond, partner))
        })
        .collect::<Vec<_>>();
    partners.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.name.cmp(&right.1.name))
    });
    for (index, (summary, (_, partner))) in summaries.iter().zip(partners).take(3).enumerate() {
        let y = TOP_Y + 12.0 + index as f32 * 28.0;
        crate::portrait_ui::draw_character_portrait(
            assets,
            visuals,
            Rect::new(RIGHT_X, y, 24.0, 24.0),
            &partner.id,
            &partner.name,
            Color::new(0.45, 0.78, 0.96, 1.0),
        );
        draw_ui_text_ex(
            summary,
            RIGHT_X + 34.0,
            y + 17.0,
            TextStyle::new(14.0, dark::TEXT).params(),
        );
    }
}

/// Event legacies and scars, with scar effects as currently applied.
pub fn character_history(campaign: &CampaignState, character: &CharacterRecord) -> Option<String> {
    let mut history = Vec::new();
    if !character.event_legacies.is_empty() {
        history.push(
            character
                .event_legacies
                .iter()
                .map(|legacy| format!("{} ({:+} {})", legacy.name, legacy.amount, legacy.stat))
                .collect::<Vec<_>>()
                .join(" · "),
        );
    }
    if !character.traumas.is_empty() {
        let trauma_ward_active = campaign
            .colony
            .has_active_upgrade(BuildingKind::Infirmary, TRAUMA_WARD_UPGRADE);
        history.push(
            character
                .traumas
                .iter()
                .map(|trauma| {
                    format!(
                        "{} ({})",
                        trauma.name,
                        crate::trauma::effective_effect(trauma, trauma_ward_active)
                    )
                })
                .collect::<Vec<_>>()
                .join(" · "),
        );
    }
    (!history.is_empty()).then(|| history.join(" / "))
}

/// Short summary of the strongest bond and current scars for the header.
pub fn bonds_and_scars(campaign: &CampaignState, character: &CharacterRecord) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(bond) = campaign
        .relationship_summaries(&character.id)
        .into_iter()
        .next()
    {
        parts.push(bond);
    }
    if !character.traumas.is_empty() {
        parts.push(format!(
            "SCARS // {}",
            character
                .traumas
                .iter()
                .map(|trauma| trauma.name.to_uppercase())
                .collect::<Vec<_>>()
                .join(" · ")
        ));
    }
    (!parts.is_empty()).then(|| parts.join("   "))
}
