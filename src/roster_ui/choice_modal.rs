//! Readable, touch-visible details before committing a roster choice.

use super::*;
use crate::ui_widgets::readable_button;

struct ChoiceDetails {
    kind: &'static str,
    name: String,
    description: String,
    status: String,
    effects: String,
    action_label: String,
    action: Option<UiAction>,
}

pub fn draw(
    campaign: &CampaignState,
    data: &GameData,
    choice: &RosterChoice,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(character) = campaign.selected_character() else {
        return;
    };
    let Some(details) = choice_details(campaign, data, character, choice) else {
        return;
    };
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.01, 0.015, 0.86),
    );
    let panel = Rect::new(344.0, 142.0, 592.0, 436.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.04, 0.075, 0.08, 1.0))
            .with_border(2.0, Color::new(0.45, 0.92, 0.78, 1.0)),
    );
    draw_ui_text_ex(
        details.kind,
        panel.x + 34.0,
        panel.y + 42.0,
        TextStyle::new(16.0, dark::ACCENT).params(),
    );
    draw_ui_text_ex(
        &details.name,
        panel.x + 34.0,
        panel.y + 82.0,
        TextStyle::new(30.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &details.description,
        panel.x + 34.0,
        panel.y + 104.0,
        panel.w - 68.0,
        114.0,
        20.0,
        4.0,
        dark::TEXT,
    );
    draw_text_block(
        &details.effects,
        panel.x + 34.0,
        panel.y + 240.0,
        panel.w - 68.0,
        52.0,
        17.0,
        3.0,
        dark::ACCENT,
    );
    draw_text_block(
        &details.status,
        panel.x + 34.0,
        panel.y + 313.0,
        panel.w - 68.0,
        45.0,
        17.0,
        3.0,
        dark::TEXT_BRIGHT,
    );
    if readable_button(
        Rect::new(panel.x + 34.0, panel.bottom() - 73.0, 300.0, 48.0),
        &details.action_label,
        details.action.is_some(),
        mouse,
    ) {
        if let Some(action) = details.action {
            actions.push(action);
        }
    }
    if readable_button(
        Rect::new(panel.right() - 182.0, panel.bottom() - 73.0, 148.0, 48.0),
        "BACK",
        true,
        mouse,
    ) {
        actions.push(UiAction::CloseRosterInspection);
    }
}

fn choice_details(
    campaign: &CampaignState,
    data: &GameData,
    character: &crate::campaign::CharacterRecord,
    choice: &RosterChoice,
) -> Option<ChoiceDetails> {
    match choice {
        RosterChoice::Class(id) => {
            let class = data.classes.iter().find(|entry| &entry.id == id)?;
            let cost = campaign.training_cost(&character.id, class).unwrap_or(100);
            let lock = campaign.class_training_lock_reason(&character.id, class);
            let has_barracks = campaign.colony.has_facility(BuildingKind::Barracks);
            let affordable = campaign.colony.resources.materials >= cost as i32;
            let active = character.active_class == class.id;
            let enabled = !active && lock.is_none() && has_barracks && affordable;
            Some(ChoiceDetails {
                kind: "CLASS TRAINING",
                name: class.name.clone(),
                description: class.description.clone(),
                status: class_training_label(
                    active,
                    lock.as_deref(),
                    has_barracks,
                    affordable,
                    &class.name,
                    cost,
                ),
                effects: format!(
                    "{} APTITUDE · {:+} VITALITY · {:+} ACCURACY · {:+} MOVE",
                    class.primary_aptitude.to_uppercase(),
                    class.health_bonus,
                    class.accuracy_bonus,
                    class.move_bonus
                ),
                action_label: format!("TRAIN · {cost} MATERIALS"),
                action: enabled.then(|| UiAction::TrainSelected(class.id.clone())),
            })
        }
        RosterChoice::Technique(id) => {
            let class = data
                .classes
                .iter()
                .find(|entry| entry.id == character.active_class)?;
            let technique = class.techniques.iter().find(|entry| &entry.id == id)?;
            let required = campaign.skill_experience_required(technique.experience_required);
            let learned = character.learned_skills.contains(&technique.id);
            let active = character.active_skills.contains(&technique.id);
            let equipped_count = character
                .active_skills
                .iter()
                .filter(|skill| class.techniques.iter().any(|entry| &entry.id == *skill))
                .count();
            let has_slot = equipped_count < class.technique_slots as usize;
            let has_barracks = campaign.colony.has_facility(BuildingKind::Barracks);
            let has_experience = character.experience >= required;
            let enabled = if learned {
                active || has_slot
            } else {
                has_barracks && has_experience
            };
            Some(ChoiceDetails {
                kind: "TECHNIQUE",
                name: technique.name.clone(),
                description: technique.description.clone(),
                status: technique_label(
                    active,
                    learned,
                    has_barracks,
                    has_experience,
                    has_slot,
                    &technique.name,
                    required,
                ),
                effects: format!(
                    "{} ACTION POINT{} · {} XP TO LEARN · {} SLOT{}",
                    technique.action_points,
                    if technique.action_points == 1 {
                        ""
                    } else {
                        "S"
                    },
                    required,
                    class.technique_slots,
                    if class.technique_slots == 1 { "" } else { "S" }
                ),
                action_label: if active {
                    "UNEQUIP TECHNIQUE".to_owned()
                } else if learned {
                    "EQUIP TECHNIQUE".to_owned()
                } else {
                    format!("LEARN · {required} XP")
                },
                action: enabled.then(|| {
                    if learned {
                        UiAction::ToggleSelectedSkill(technique.id.clone())
                    } else {
                        UiAction::LearnSelectedSkill(technique.id.clone())
                    }
                }),
            })
        }
        RosterChoice::Equipment(id) => {
            let item = data.equipment.iter().find(|entry| &entry.id == id)?;
            let cost = workshop_cost(campaign, &item.slot, data);
            let unlocked = campaign.equipment_is_unlocked(item);
            let equipped = character.equipment_ids.contains(&item.id);
            let prototype = campaign.salvage_prototypes > 0 && item.required_protocol.is_empty();
            let has_workshop = campaign.colony.has_facility(BuildingKind::Workshop);
            let affordable = prototype || campaign.colony.resources.materials >= cost as i32;
            let enabled = unlocked && !equipped && has_workshop && affordable;
            let replacement = character
                .equipment_ids
                .iter()
                .filter_map(|id| {
                    data.equipment
                        .iter()
                        .find(|equipped_item| &equipped_item.id == id)
                })
                .find(|equipped_item| {
                    equipped_item.slot == item.slot && equipped_item.id != item.id
                })
                .map_or("EMPTY SLOT".to_owned(), |equipped_item| {
                    equipped_item.name.clone()
                });
            let replacement_note = if equipped {
                "CURRENTLY EQUIPPED".to_owned()
            } else {
                format!("REPLACES {replacement}")
            };
            Some(ChoiceDetails {
                kind: "WORKSHOP EQUIPMENT",
                name: item.name.clone(),
                description: item.description.clone(),
                status: equipment_label(
                    unlocked,
                    equipped,
                    prototype,
                    has_workshop,
                    affordable,
                    &item.name,
                    cost,
                ),
                effects: format!(
                    "{} SLOT · {:+} ACCURACY · {:+} DAMAGE · {:+} ARMOUR · {:+} VITALITY\n{replacement_note}",
                    item.slot.to_uppercase(),
                    item.accuracy,
                    item.damage,
                    item.armour,
                    item.health
                ),
                action_label: if equipped {
                    "ALREADY EQUIPPED".to_owned()
                } else if prototype {
                    "ISSUE PROTOTYPE".to_owned()
                } else {
                    format!("CRAFT · {cost} MATERIALS")
                },
                action: enabled.then(|| UiAction::CraftSelected(item.id.clone())),
            })
        }
    }
}
