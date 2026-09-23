//! Selected colonist profile and readable roster choice pages.

use super::*;

pub fn draw_selected_character(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
    view: RosterView,
    actions: &mut Vec<UiAction>,
) {
    let panel = Rect::new(316.0, 96.0, 946.0, 580.0);
    draw_surface_with_title(
        panel,
        Some("COLONIST / TRAINING / TECHNIQUES / EQUIPMENT"),
        &SurfaceStyle::new(Color::new(0.055, 0.07, 0.08, 0.98))
            .with_border(1.0, Color::new(0.25, 0.38, 0.40, 0.8))
            .with_header(42.0, Color::new(0.08, 0.105, 0.115, 1.0)),
        TextStyle::new(17.0, dark::TEXT),
    );
    let Some(character) = campaign.selected_character() else {
        return;
    };
    draw_character_profile(campaign, data, assets, visuals, character);
    draw_tabs(view, mouse, actions);
    match view {
        RosterView::Training => draw_training_controls(campaign, data, character, mouse, actions),
        RosterView::Techniques => draw_techniques(campaign, data, character, mouse, actions),
        RosterView::Equipment => {
            draw_equipment_controls(campaign, character, data, assets, visuals, mouse, actions)
        }
    }
    if button(
        Rect::new(1020.0, 103.0, 214.0, 30.0),
        "RETURN TO COLONY",
        true,
        mouse,
    ) {
        actions.push(UiAction::ReturnToColony);
    }
}

fn draw_character_profile(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    character: &crate::campaign::CharacterRecord,
) {
    crate::portrait_ui::draw_character_portrait(
        assets,
        visuals,
        Rect::new(344.0, 150.0, 120.0, 110.0),
        &character.id,
        &character.name,
        Color::new(0.28, 0.88, 0.72, 1.0),
    );
    draw_ui_text_ex(
        &character.name,
        484.0,
        174.0,
        TextStyle::new(30.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &character.biography,
        484.0,
        190.0,
        730.0,
        62.0,
        18.0,
        3.0,
        dark::TEXT,
    );
    let mutation = data
        .mutations
        .iter()
        .find(|entry| entry.id == character.mutation_id)
        .map_or(character.mutation_id.as_str(), |entry| entry.name.as_str());
    draw_text_block(
        &format!(
            "LEVEL {} · {} XP · {} · {:?} · ORIGIN {}",
            character.level,
            character.experience,
            mutation,
            character.availability,
            if character.origin.is_empty() {
                "COLONY FOUNDER"
            } else {
                character.origin.as_str()
            }
        ),
        344.0,
        266.0,
        868.0,
        34.0,
        16.0,
        2.0,
        dark::ACCENT,
    );
    let equipment = character
        .equipment_ids
        .iter()
        .filter_map(|id| data.equipment.iter().find(|item| &item.id == id))
        .map(|item| item.name.as_str())
        .collect::<Vec<_>>()
        .join(" · ");
    draw_ui_text_ex(
        &format!("LOADOUT  {}", equipment),
        344.0,
        309.0,
        TextStyle::new(15.0, dark::TEXT).params(),
    );
    if let Some(history) = character_history(campaign, character) {
        draw_text_block(&history, 344.0, 311.0, 868.0, 29.0, 14.0, 1.0, dark::TEXT);
    }
}

fn character_history(
    campaign: &CampaignState,
    character: &crate::campaign::CharacterRecord,
) -> Option<String> {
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
    (!history.is_empty()).then(|| format!("HISTORY  {}", history.join(" / ")))
}

fn draw_tabs(view: RosterView, mouse: Vec2, actions: &mut Vec<UiAction>) {
    for (index, (option, label)) in [
        (RosterView::Training, "TRAINING"),
        (RosterView::Techniques, "TECHNIQUES"),
        (RosterView::Equipment, "EQUIPMENT"),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = Rect::new(344.0 + index as f32 * 296.0, 340.0, 282.0, 44.0);
        if button_with_state(rect, label, true, view == option, mouse) {
            actions.push(UiAction::SelectRosterView(option));
        }
    }
}

fn draw_training_controls(
    campaign: &CampaignState,
    data: &GameData,
    character: &crate::campaign::CharacterRecord,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    for (index, class) in data.classes.iter().enumerate() {
        let cost = campaign.training_cost(&character.id, class).unwrap_or(100);
        let lock = campaign.class_training_lock_reason(&character.id, class);
        let has_barracks = campaign.colony.has_facility(BuildingKind::Barracks);
        let affordable = campaign.colony.resources.materials >= cost as i32;
        let active = character.active_class == class.id;
        let status = if active {
            "ACTIVE".to_owned()
        } else if let Some(reason) = lock {
            reason
        } else if !has_barracks {
            "REQUIRES BARRACKS".to_owned()
        } else if !affordable {
            format!("NEEDS {cost} MAT")
        } else {
            format!("TRAIN · {cost} MAT")
        };
        let column = index % 3;
        let row = index / 3;
        let rect = Rect::new(
            344.0 + column as f32 * 296.0,
            394.0 + row as f32 * 54.0,
            282.0,
            50.0,
        );
        if button_with_state(rect, "", true, active, mouse) {
            actions.push(UiAction::InspectRosterChoice(RosterChoice::Class(
                class.id.clone(),
            )));
        }
        draw_ui_text_ex(
            &class.name,
            rect.x + 12.0,
            rect.y + 21.0,
            TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            &status,
            rect.x + 12.0,
            rect.y + 40.0,
            TextStyle::new(14.0, if active { dark::POSITIVE } else { dark::TEXT }).params(),
        );
    }
}

fn draw_techniques(
    campaign: &CampaignState,
    data: &GameData,
    character: &crate::campaign::CharacterRecord,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(class) = data
        .classes
        .iter()
        .find(|class| class.id == character.active_class)
    else {
        return;
    };
    draw_ui_text_ex(
        &format!(
            "{} TECHNIQUE SLOT{} · OPERATION XP UNLOCKS NEW TECHNIQUES",
            class.technique_slots,
            if class.technique_slots == 1 { "" } else { "S" }
        ),
        344.0,
        410.0,
        TextStyle::new(16.0, dark::ACCENT).params(),
    );
    if campaign
        .colony
        .has_active_upgrade(BuildingKind::Barracks, SIMULATION_HALL_UPGRADE)
    {
        draw_ui_text_ex(
            "SIMULATION HALL · TECHNIQUE TRIALS COST 10 LESS XP",
            344.0,
            435.0,
            TextStyle::new(15.0, dark::TEXT).params(),
        );
    }
    for (index, technique) in class.techniques.iter().enumerate() {
        let required = campaign.skill_experience_required(technique.experience_required);
        let active = character.active_skills.contains(&technique.id);
        let learned = character.learned_skills.contains(&technique.id);
        let status = if active {
            "EQUIPPED".to_owned()
        } else if learned {
            "LEARNED · TAP TO EQUIP".to_owned()
        } else {
            format!("LEARN · {required} XP")
        };
        let rect = Rect::new(344.0 + index as f32 * 444.0, 466.0, 426.0, 172.0);
        if button_with_state(rect, "", true, active, mouse) {
            actions.push(UiAction::InspectRosterChoice(RosterChoice::Technique(
                technique.id.clone(),
            )));
        }
        draw_ui_text_ex(
            &technique.name,
            rect.x + 16.0,
            rect.y + 30.0,
            TextStyle::new(22.0, dark::TEXT_BRIGHT).params(),
        );
        draw_text_block(
            &technique.description,
            rect.x + 16.0,
            rect.y + 42.0,
            rect.w - 32.0,
            84.0,
            17.0,
            3.0,
            dark::TEXT,
        );
        draw_ui_text_ex(
            &status,
            rect.x + 16.0,
            rect.bottom() - 16.0,
            TextStyle::new(16.0, dark::ACCENT).params(),
        );
    }
}

fn draw_equipment_controls(
    campaign: &CampaignState,
    character: &crate::campaign::CharacterRecord,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    for (index, item) in data.equipment.iter().enumerate() {
        let cost = workshop_cost(campaign, &item.slot, data);
        let equipped = character.equipment_ids.contains(&item.id);
        let unlocked = campaign.equipment_is_unlocked(item);
        let prototype = campaign.salvage_prototypes > 0 && item.required_protocol.is_empty();
        let status = if !unlocked {
            "LOCKED".to_owned()
        } else if equipped {
            "EQUIPPED".to_owned()
        } else if prototype {
            "SALVAGE PROTOTYPE".to_owned()
        } else {
            format!("CRAFT · {cost} MAT")
        };
        let rect = equipment_row_rect(index);
        if button_with_state(rect, "", true, equipped, mouse) {
            actions.push(UiAction::InspectRosterChoice(RosterChoice::Equipment(
                item.id.clone(),
            )));
        }
        if let Some(atlas_index) = crate::visual_assets::equipment_index(&item.id) {
            visuals.draw_atlas_cell(
                assets,
                &visuals.equipment,
                atlas_index,
                Rect::new(rect.x + 5.0, rect.y + 4.0, 42.0, 42.0),
                if unlocked { WHITE } else { dark::TEXT_DIM },
            );
        }
        draw_ui_text_ex(
            &item.name,
            rect.x + 54.0,
            rect.y + 20.0,
            TextStyle::new(15.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            &status,
            rect.x + 54.0,
            rect.y + 40.0,
            TextStyle::new(14.0, if equipped { dark::POSITIVE } else { dark::TEXT }).params(),
        );
    }
}
