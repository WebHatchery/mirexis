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
        Some("SELECTED COLONIST"),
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
        RosterView::Profile => super::profile::draw_profile(campaign, assets, visuals, character),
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
        180.0,
        TextStyle::new(30.0, dark::TEXT_BRIGHT).params(),
    );
    let mutation = data
        .mutations
        .iter()
        .find(|entry| entry.id == character.mutation_id)
        .map_or(character.mutation_id.as_str(), |entry| entry.name.as_str());
    draw_ui_text_ex(
        &format!(
            "LEVEL {} · {} XP · {} · {:?}",
            character.level, character.experience, mutation, character.availability,
        ),
        484.0,
        212.0,
        TextStyle::new(16.0, dark::ACCENT).params(),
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
        484.0,
        238.0,
        TextStyle::new(15.0, dark::TEXT).params(),
    );
    if let Some(summary) = super::profile::bonds_and_scars(campaign, character) {
        draw_ui_text_ex(
            &summary,
            484.0,
            262.0,
            TextStyle::new(14.0, dark::TEXT).params(),
        );
    }
}

fn draw_tabs(view: RosterView, mouse: Vec2, actions: &mut Vec<UiAction>) {
    for (index, (option, label)) in [
        (RosterView::Training, "TRAINING"),
        (RosterView::Techniques, "TECHNIQUES"),
        (RosterView::Equipment, "EQUIPMENT"),
        (RosterView::Profile, "PROFILE"),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = Rect::new(344.0 + index as f32 * 222.0, 300.0, 208.0, 40.0);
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
    let has_barracks = campaign.colony.has_facility(BuildingKind::Barracks);
    let mut classes = data
        .classes
        .iter()
        .map(|class| {
            let lock = campaign.class_training_lock_reason(&character.id, class);
            (class, lock)
        })
        .collect::<Vec<_>>();
    classes.sort_by_key(|(class, lock)| (character.active_class != class.id, lock.is_some()));
    for (index, (class, lock)) in classes.into_iter().enumerate() {
        let cost = campaign.training_cost(&character.id, class).unwrap_or(100);
        let locked = lock.is_some();
        let affordable = campaign.colony.resources.materials >= cost as i32;
        let active = character.active_class == class.id;
        let status = if active {
            "ACTIVE".to_owned()
        } else if let Some(reason) = lock {
            format!("LOCKED · {reason}")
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
            TextStyle::new(
                17.0,
                if locked {
                    dark::TEXT_DIM
                } else {
                    dark::TEXT_BRIGHT
                },
            )
            .params(),
        );
        draw_ui_text_ex(
            &status,
            rect.x + 12.0,
            rect.y + 40.0,
            TextStyle::new(14.0, choice_status_color(active, locked)).params(),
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
    let mut items = data.equipment.iter().collect::<Vec<_>>();
    items.sort_by_key(|item| {
        (
            !character.equipment_ids.contains(&item.id),
            !campaign.equipment_is_unlocked(item),
        )
    });
    for (index, item) in items.into_iter().enumerate() {
        let cost = workshop_cost(campaign, &item.slot, data);
        let equipped = character.equipment_ids.contains(&item.id);
        let unlocked = campaign.equipment_is_unlocked(item);
        let prototype = campaign.salvage_prototypes > 0 && item.required_protocol.is_empty();
        let status = if !unlocked {
            equipment_lock_reason(item)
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
            TextStyle::new(
                15.0,
                if unlocked {
                    dark::TEXT_BRIGHT
                } else {
                    dark::TEXT_DIM
                },
            )
            .params(),
        );
        draw_ui_text_ex(
            &status,
            rect.x + 54.0,
            rect.y + 40.0,
            TextStyle::new(14.0, choice_status_color(equipped, !unlocked)).params(),
        );
    }
}

fn choice_status_color(active: bool, locked: bool) -> Color {
    if active {
        dark::POSITIVE
    } else if locked {
        dark::TEXT_DIM
    } else {
        dark::TEXT
    }
}

/// Prerequisite shown on a locked equipment row.
pub fn equipment_lock_reason(item: &crate::data::EquipmentDef) -> String {
    let faction = item
        .required_protocol
        .split('_')
        .next()
        .unwrap_or_default()
        .to_uppercase();
    if item.requires_contact_trace {
        format!("LOCKED · {faction} TRACE")
    } else {
        format!("LOCKED · {faction} PROTOCOL")
    }
}
