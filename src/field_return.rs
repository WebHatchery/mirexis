//! Return-from-mission choices: two colonists who fought each argue for one
//! map-specific way to spend the trip home.

use crate::campaign::CharacterRecord;
use crate::data::{FieldReturnChoiceDef, FieldReturnDef, GameData};
use serde::{Deserialize, Serialize};

/// Mission ids that exist outside the template list but still end in a return.
pub const AUTHORED_RESCUE_MISSION: &str = "authored_rescue";
pub const COLONY_DEFENSE_MISSION: &str = "colony_defense";
const LEGACY_STATS: [&str; 5] = ["accuracy", "armour", "health", "movement", "damage"];

/// A return waiting for the player's call, persisted so a reload cannot skip it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingFieldReturn {
    pub mission_id: String,
    pub mission_name: String,
    pub faction_id: String,
    /// One speaker per choice; both entries name the same colonist when only
    /// one deployed.
    pub speaker_ids: [String; 2],
}

/// The call the squad made on the way home.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldReturnRecord {
    pub mission_id: String,
    pub choice_id: String,
    pub speaker_id: String,
    pub attention_change: i32,
    pub operation: u32,
}

pub fn definition<'a>(data: &'a GameData, mission_id: &str) -> Option<&'a FieldReturnDef> {
    data.campaign
        .field_returns
        .iter()
        .find(|entry| entry.mission == mission_id)
}

pub fn legacy_id(mission_id: &str, choice_id: &str) -> String {
    format!("field_{mission_id}_{choice_id}")
}

/// Pairs each choice with the deployed colonist most likely to argue for it.
/// Colonists who walked out on their feet speak before those carried out.
pub fn pick_speakers(
    definition: &FieldReturnDef,
    roster: &[CharacterRecord],
    deployed_ids: &[String],
    incapacitated_ids: &[String],
) -> Option<[String; 2]> {
    let mut candidates = deployed_ids
        .iter()
        .filter_map(|id| roster.iter().find(|character| &character.id == id))
        .collect::<Vec<_>>();
    candidates.sort_by_key(|character| incapacitated_ids.contains(&character.id));
    let first = pick_voice(&definition.choices[0], &candidates)?;
    let remaining = candidates
        .iter()
        .copied()
        .filter(|character| character.id != first)
        .collect::<Vec<_>>();
    let second = pick_voice(&definition.choices[1], &remaining).unwrap_or_else(|| first.clone());
    Some([first, second])
}

fn pick_voice(choice: &FieldReturnChoiceDef, candidates: &[&CharacterRecord]) -> Option<String> {
    choice
        .voices
        .iter()
        .find_map(|class| {
            candidates.iter().find(|character| {
                &character.active_class == class || character.class_history.contains(class)
            })
        })
        .or_else(|| candidates.first())
        .map(|character| character.id.clone())
}

/// Readable reward lines for one choice; the legacy line names the speaker.
pub fn effect_lines(
    choice: &FieldReturnChoiceDef,
    faction_name: &str,
    speaker_name: &str,
    legacy_already_carried: bool,
) -> Vec<String> {
    let mut lines = Vec::new();
    let resources = [
        (choice.materials, "MATERIALS"),
        (choice.biomass, "BIOMASS"),
        (choice.power, "POWER"),
        (choice.food, "FOOD"),
        (choice.alien_components, "ALIEN COMPONENTS"),
    ]
    .into_iter()
    .filter(|(amount, _)| *amount != 0)
    .map(|(amount, label)| format!("{amount:+} {label}"))
    .collect::<Vec<_>>();
    if !resources.is_empty() {
        lines.push(resources.join(" · "));
    }
    if choice.legacy_amount != 0 && !legacy_already_carried {
        lines.push(format!(
            "{}: {:+} {} FOR GOOD",
            speaker_name.to_uppercase(),
            choice.legacy_amount,
            choice.legacy_stat.to_uppercase()
        ));
    }
    if choice.attention != 0 {
        lines.push(format!(
            "{} ATTENTION {:+}",
            faction_name.to_uppercase(),
            choice.attention
        ));
    }
    lines
}

pub fn validate_definitions(data: &GameData) -> Result<(), String> {
    crate::data::ensure_unique(
        "field return mission",
        data.campaign
            .field_returns
            .iter()
            .map(|entry| entry.mission.as_str()),
    )?;
    let mission_ids = data
        .campaign
        .mission_templates
        .iter()
        .map(|template| template.id.as_str())
        .chain([AUTHORED_RESCUE_MISSION, COLONY_DEFENSE_MISSION]);
    for mission_id in mission_ids.clone() {
        if definition(data, mission_id).is_none() {
            return Err(format!("Mission {mission_id} has no field return"));
        }
    }
    for entry in &data.campaign.field_returns {
        if !mission_ids.clone().any(|id| id == entry.mission) {
            return Err(format!(
                "Field return references missing mission {}",
                entry.mission
            ));
        }
        if entry.choices.len() != 2 || entry.choices[0].id == entry.choices[1].id {
            return Err(format!(
                "Field return {} needs two distinct choices",
                entry.mission
            ));
        }
        for choice in &entry.choices {
            validate_choice(data, &entry.mission, choice)?;
        }
    }
    Ok(())
}

fn validate_choice(
    data: &GameData,
    mission: &str,
    choice: &FieldReturnChoiceDef,
) -> Result<(), String> {
    let gains = [
        choice.materials,
        choice.biomass,
        choice.power,
        choice.food,
        choice.alien_components,
    ];
    if gains.iter().any(|amount| *amount < 0) {
        return Err(format!(
            "Field return {mission}/{} cannot cost resources",
            choice.id
        ));
    }
    if gains.iter().all(|amount| *amount == 0) && choice.legacy_amount == 0 {
        return Err(format!(
            "Field return {mission}/{} must reward the squad",
            choice.id
        ));
    }
    if choice.legacy_amount != 0
        && (!LEGACY_STATS.contains(&choice.legacy_stat.as_str())
            || choice.legacy_name.is_empty()
            || !(-127..=127).contains(&choice.legacy_amount))
    {
        return Err(format!(
            "Field return {mission}/{} has an invalid legacy",
            choice.id
        ));
    }
    if let Some(class) = choice
        .voices
        .iter()
        .find(|class| !data.classes.iter().any(|def| &def.id == *class))
    {
        return Err(format!(
            "Field return {mission}/{} names unknown voice class {class}",
            choice.id
        ));
    }
    Ok(())
}
