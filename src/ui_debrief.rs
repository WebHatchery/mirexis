//! Operation-result and campaign-finale presentation.

use crate::campaign::{CampaignState, CharacterRecord};
use crate::data::MissionDef;
use crate::skill_training::LearnedTechnique;
use crate::state::{CharacterConsequence, MissionOutcome, ObjectiveState};
use crate::ui::{UiAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::ui_widgets::button;
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::VirtualUi;

fn debrief_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) {
    macroquad_toolkit::ui::draw_ui_text_ex(
        text.as_ref(),
        x,
        y,
        TextStyle::new(size, color).params(),
    );
}

pub fn experience_summary(outcome: &MissionOutcome) -> String {
    format!(
        "Field experience: +{} XP each // {} deployed colonists",
        crate::campaign::operation_experience(outcome.result),
        outcome.colonists_deployed
    )
}

pub fn show_early_debrief_voice(campaign: &CampaignState) -> bool {
    !campaign.strategy.campaign_complete && campaign.operations_completed <= 2
}

pub fn return_button_label(campaign: &CampaignState) -> &'static str {
    if crate::demo::campaign_is_complete(campaign.operations_completed) {
        "FINISH DEMO"
    } else {
        "RETURN TO COLONY"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SquadStatus {
    Returned,
    Scar,
    Reserve,
}

pub fn squad_status(
    character_id: &str,
    deployed_ids: &[String],
    incapacitated: &[CharacterConsequence],
) -> SquadStatus {
    if incapacitated.iter().any(|entry| entry.id == character_id) {
        SquadStatus::Scar
    } else if deployed_ids.iter().any(|id| id == character_id) {
        SquadStatus::Returned
    } else {
        SquadStatus::Reserve
    }
}

pub fn debrief_roster_indices(
    roster: &[crate::campaign::CharacterRecord],
    deployed_ids: &[String],
) -> Vec<usize> {
    let mut indices = Vec::new();
    for (index, character) in roster.iter().enumerate() {
        if indices.len() == 5 {
            break;
        }
        if deployed_ids.iter().any(|id| id == &character.id) {
            indices.push(index);
        }
    }
    for index in 0..roster.len() {
        if indices.len() == 5 {
            break;
        }
        if !indices.contains(&index) {
            indices.push(index);
        }
    }
    indices
}

pub fn draw_debrief(
    mission: &MissionDef,
    view: &DebriefView,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    ui: &VirtualUi,
) -> Vec<UiAction> {
    let DebriefView {
        campaign, outcome, ..
    } = *view;
    let mut actions = Vec::new();
    let mouse = crate::ui::pointer_position(ui);
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.025, 0.04, 0.055, 1.0),
    );
    let won = outcome.result == ObjectiveState::Victory;
    let panel = Rect::new(140.0, 76.0, 1000.0, 568.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.045, 0.065, 0.075, 0.98))
            .with_border(1.0, if won { dark::POSITIVE } else { dark::NEGATIVE }),
    );
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        48.0,
        Color::new(0.07, 0.12, 0.13, 1.0),
    );
    debrief_text(
        "OPERATION DEBRIEF // CONSEQUENCE RECORD",
        430.0,
        108.0,
        18.0,
        dark::TEXT,
    );
    debrief_text(
        if won {
            "OPERATION SUCCESS"
        } else {
            "OPERATION FAILED"
        },
        200.0,
        174.0,
        36.0,
        if won { dark::POSITIVE } else { dark::NEGATIVE },
    );
    let finale = campaign.strategy.campaign_complete;
    if finale {
        debrief_text(
            &campaign.strategy.phase_name,
            200.0,
            207.0,
            20.0,
            dark::ACCENT,
        );
        if let Some(dossier) = crate::epilogue::derive(campaign) {
            for (index, line) in dossier.debrief_summary_lines().iter().enumerate() {
                debrief_text(
                    line,
                    200.0,
                    228.0 + index as f32 * 18.0,
                    15.0,
                    dark::POSITIVE,
                );
            }
        }
    }
    if show_early_debrief_voice(campaign) {
        debrief_text(
            if won {
                "ILYA REED // Account for everyone before Mara spends the recovery."
            } else {
                "ILYA REED // Failure is a condition. We treat it, then move."
            },
            200.0,
            214.0,
            16.0,
            dark::ACCENT,
        );
    }
    let report = [
        format!("Operation: {}", mission.name),
        format!("Hostiles neutralised: {}", outcome.hostiles_neutralised),
        format!(
            "Recovered: {} materials · {} biomass · {} power",
            outcome.materials_awarded, outcome.biomass_awarded, outcome.power_awarded
        ),
        experience_summary(outcome),
    ];
    for (index, line) in report.iter().enumerate() {
        debrief_text(
            line,
            200.0,
            if finale {
                292.0 + index as f32 * 17.0
            } else {
                258.0 + index as f32 * 24.0
            },
            if finale { 15.0 } else { 18.0 },
            dark::TEXT,
        );
    }
    if let Some(line) = field_return_preview(campaign) {
        debrief_text(line, 200.0, 404.0, 15.0, dark::ACCENT);
    }
    draw_field_record(mission, assets, visuals, won);
    draw_squad_consequences(view, assets, visuals, mouse);
    if button(
        crate::first_hour_ui::debrief_return_button_bounds(),
        return_button_label(campaign),
        true,
        mouse,
    ) {
        actions.push(UiAction::ReturnToColony);
    }
    actions
}

pub fn draw_field_record(
    mission: &MissionDef,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    won: bool,
) {
    let panel = Rect::new(752.0, 148.0, 338.0, 200.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.028, 0.052, 0.058, 0.98))
            .with_border(1.0, if won { dark::POSITIVE } else { dark::NEGATIVE }),
    );
    let (unit_id, unit_name, terrain, effect, accent, faction) =
        if mission.hostile_faction.contains("directorate") {
            (
                "directorate_rifleman",
                "Directorate Rifleman",
                10,
                4,
                Color::new(1.0, 0.34, 0.22, 1.0),
                "DIRECTORATE",
            )
        } else if mission.hostile_faction.contains("ascendant") {
            (
                "ascendant_sentinel",
                "Ascendant Sentinel",
                11,
                6,
                Color::new(0.72, 0.48, 1.0, 1.0),
                "ASCENDANT",
            )
        } else {
            (
                "brood_stalker",
                "Brood Stalker",
                9,
                5,
                Color::new(0.96, 0.30, 0.34, 1.0),
                "BROOD",
            )
        };
    debrief_text(
        "FIELD RECORD // HOSTILE POWER",
        panel.x + 18.0,
        panel.y + 28.0,
        14.0,
        dark::TEXT_DIM,
    );
    visuals.draw_atlas_cell(
        assets,
        &visuals.terrain,
        terrain,
        Rect::new(panel.x + 16.0, panel.y + 44.0, 144.0, 96.0),
        WHITE,
    );
    visuals.draw_portrait(
        assets,
        unit_id,
        unit_name,
        Rect::new(panel.x + 176.0, panel.y + 44.0, 72.0, 96.0),
        accent,
    );
    visuals.draw_atlas_cell(
        assets,
        &visuals.effects,
        effect,
        Rect::new(panel.x + 244.0, panel.y + 50.0, 78.0, 82.0),
        WHITE,
    );
    debrief_text(faction, panel.x + 18.0, panel.y + 162.0, 18.0, accent);
    debrief_text(
        if won {
            "THREAT NEUTRALISED // FIELD SECURED"
        } else {
            "THREAT ACTIVE // COLONY EXPOSED"
        },
        panel.x + 18.0,
        panel.y + 184.0,
        13.0,
        if won { dark::POSITIVE } else { dark::NEGATIVE },
    );
}

/// Announces the squad's pending call on the way home.
pub fn field_return_preview(campaign: &CampaignState) -> Option<String> {
    let pending = campaign.pending_field_return.as_ref()?;
    let name = |id: &str| {
        campaign
            .roster
            .iter()
            .find(|character| character.id == id)
            .map_or_else(|| id.to_owned(), |character| character.name.clone())
    };
    let [first, second] = &pending.speaker_ids;
    Some(if first == second {
        format!("ON THE WAY HOME // {} has a call to make", name(first))
    } else {
        format!(
            "ON THE WAY HOME // {} and {} each have a call to make",
            name(first),
            name(second)
        )
    })
}

/// Everything the debrief reads for one finished operation.
#[derive(Clone, Copy)]
pub struct DebriefView<'a> {
    pub campaign: &'a CampaignState,
    pub outcome: &'a MissionOutcome,
    pub deployed_ids: &'a [String],
    pub techniques: &'a [LearnedTechnique],
}

impl DebriefView<'_> {
    pub fn won(&self) -> bool {
        self.outcome.result == ObjectiveState::Victory
    }
}

/// One permanent effect a colonist carries out of the operation.
pub struct PermanentEffect {
    pub label: String,
    pub detail: String,
    pub scar: bool,
}

/// Bond notes the operation left on the whole squad.
pub fn squad_notes(campaign: &CampaignState, outcome: &MissionOutcome) -> Vec<&'static str> {
    let won = outcome.result == ObjectiveState::Victory;
    let mut notes = Vec::new();
    if won && outcome.colonists_deployed > 1 {
        notes.push("Bonds strengthened by shared victory");
    }
    if campaign.last_operation_had_commons_meal() {
        notes.push(if won {
            "Commons meal carried the bond"
        } else {
            "Commons meal gave them a table to return to"
        });
    }
    notes
}

pub fn permanent_effects(
    view: &DebriefView,
    character: &CharacterRecord,
    status: SquadStatus,
) -> Vec<PermanentEffect> {
    let mut effects = view
        .techniques
        .iter()
        .filter(|technique| technique.character_id == character.id)
        .map(|technique| PermanentEffect {
            label: format!("TECHNIQUE · {}", technique.name),
            detail: technique.description.clone(),
            scar: false,
        })
        .collect::<Vec<_>>();
    if status == SquadStatus::Scar {
        let recovery = character
            .injuries
            .iter()
            .map(|injury| injury.recovery_operations)
            .max()
            .map(|operations| format!("recovering {operations} operation(s)"));
        let (label, effect) = match character.traumas.last() {
            Some(trauma) => (
                format!("SCAR · {}", trauma.name),
                Some(trauma.effect.clone()),
            ),
            None => ("INCAPACITATED".to_owned(), None),
        };
        let detail = [effect, recovery]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
        effects.push(PermanentEffect {
            label,
            detail,
            scar: true,
        });
    }
    effects
}

fn status_color(status: SquadStatus, won: bool) -> Color {
    match status {
        SquadStatus::Scar => dark::NEGATIVE,
        SquadStatus::Returned if won => dark::POSITIVE,
        SquadStatus::Returned => dark::WARNING,
        SquadStatus::Reserve => dark::TEXT_DIM,
    }
}

/// The single squad consequence area: status cards, technique unlocks, bond
/// notes, and an inspection line for the hovered colonist's permanent effects.
pub fn draw_squad_consequences(
    view: &DebriefView,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
) {
    debrief_text("SQUAD CONSEQUENCES", 200.0, 438.0, 15.0, dark::ACCENT);
    let notes = squad_notes(view.campaign, view.outcome);
    if !notes.is_empty() {
        debrief_text(notes.join(" · "), 370.0, 438.0, 14.0, dark::TEXT_DIM);
    }
    let mut inspected: Option<(usize, Rect)> = None;
    let mut first_with_effects: Option<(usize, Rect)> = None;
    let roster_indices = debrief_roster_indices(&view.campaign.roster, view.deployed_ids);
    for (index, roster_index) in roster_indices.into_iter().enumerate() {
        let character = &view.campaign.roster[roster_index];
        let status = squad_status(
            &character.id,
            view.deployed_ids,
            &view.outcome.colonists_incapacitated,
        );
        let rect = Rect::new(200.0 + index as f32 * 158.0, 458.0, 150.0, 108.0);
        let portrait = Rect::new(rect.x, rect.y, 74.0, 84.0);
        let color = status_color(status, view.won());
        crate::portrait_ui::draw_character_portrait(
            assets,
            visuals,
            portrait,
            &character.id,
            &character.name,
            color,
        );
        debrief_text(
            &character.name,
            rect.x,
            rect.bottom() - 8.0,
            14.0,
            dark::TEXT,
        );
        debrief_text(
            match status {
                SquadStatus::Scar => "SCAR",
                SquadStatus::Returned => "RETURNED",
                SquadStatus::Reserve => "RESERVE",
            },
            rect.x + 80.0,
            rect.y + 30.0,
            14.0,
            color,
        );
        let learned = view
            .techniques
            .iter()
            .filter(|technique| technique.character_id == character.id)
            .collect::<Vec<_>>();
        match learned.as_slice() {
            [] => {}
            [technique] => debrief_text(
                format!("+ {}", technique.name),
                rect.x + 80.0,
                rect.y + 52.0,
                13.0,
                dark::ACCENT,
            ),
            many => debrief_text(
                format!("+ {} TECHNIQUES", many.len()),
                rect.x + 80.0,
                rect.y + 52.0,
                13.0,
                dark::ACCENT,
            ),
        }
        if permanent_effects(view, character, status).is_empty() {
            continue;
        }
        first_with_effects.get_or_insert((roster_index, portrait));
        if rect.contains(mouse) {
            inspected = Some((roster_index, portrait));
        }
    }
    let Some((roster_index, portrait)) = inspected.or(first_with_effects) else {
        return;
    };
    draw_rectangle_lines(
        portrait.x - 3.0,
        portrait.y - 3.0,
        portrait.w + 6.0,
        portrait.h + 6.0,
        2.0,
        dark::ACCENT,
    );
    let character = &view.campaign.roster[roster_index];
    let status = squad_status(
        &character.id,
        view.deployed_ids,
        &view.outcome.colonists_incapacitated,
    );
    debrief_text(
        character.name.to_uppercase(),
        450.0,
        590.0,
        13.0,
        dark::TEXT_DIM,
    );
    for (line, effect) in permanent_effects(view, character, status)
        .iter()
        .take(2)
        .enumerate()
    {
        let y = 609.0 + line as f32 * 18.0;
        let label_color = if effect.scar {
            dark::NEGATIVE
        } else {
            dark::ACCENT
        };
        debrief_text(&effect.label, 450.0, y, 14.0, label_color);
        let label_width =
            macroquad_toolkit::ui::measure_ui_text(&effect.label, None, 14, 1.0).width;
        debrief_text(&effect.detail, 462.0 + label_width, y, 14.0, dark::TEXT);
    }
}
