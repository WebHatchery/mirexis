//! Focused, readable Operations choices and colony records.

use crate::campaign::CampaignState;
use crate::data::GameData;
use crate::ui::UiAction;
use crate::ui_action::OperationsFocus;
use crate::ui_widgets::readable_button;
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::{
    dark, draw_surface, draw_text_block, draw_ui_text_ex, SurfaceStyle, TextStyle,
};

pub fn draw_modal(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    focus: OperationsFocus,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    if focus == OperationsFocus::Preparation {
        super::operations::draw_preparation(campaign, mouse, actions);
        return;
    }
    draw_rectangle(0.0, 0.0, 1280.0, 720.0, Color::new(0.0, 0.01, 0.015, 0.86));
    let panel = Rect::new(150.0, 90.0, 980.0, 540.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.04, 0.07, 0.075, 1.0))
            .with_border(2.0, Color::new(0.38, 0.82, 0.72, 1.0)),
    );
    let title = match focus {
        OperationsFocus::Preparation => "COLONY PREPARATION",
        OperationsFocus::Status => "COLONY STATUS",
        OperationsFocus::Research => "FIELD DOCTRINES",
        OperationsFocus::CharacterEvent => "COLONY EVENT",
        OperationsFocus::Legacy => "COLONY LEGACY REGISTER",
        OperationsFocus::Contact => "FIRST CONTACT",
        OperationsFocus::Escalation => "CONVERGENCE RESPONSE",
        OperationsFocus::Mirexis => "MIREXIS PATH",
        OperationsFocus::Outsider => "WAYSTATION CONVERSATION",
    };
    draw_ui_text_ex(
        title,
        188.0,
        140.0,
        TextStyle::new(28.0, dark::TEXT_BRIGHT).params(),
    );
    if readable_button(Rect::new(942.0, 104.0, 150.0, 42.0), "BACK", true, mouse) {
        actions.push(UiAction::CloseOperationsFocus);
    }
    match focus {
        OperationsFocus::Preparation => unreachable!("preparation has its own drawer"),
        OperationsFocus::Status => draw_status(campaign, data),
        OperationsFocus::Research => draw_research(campaign, mouse, actions),
        OperationsFocus::CharacterEvent => {
            draw_event(campaign, data, assets, visuals, mouse, actions)
        }
        OperationsFocus::Legacy => draw_legacy(campaign, data),
        OperationsFocus::Contact => draw_contact(campaign, data, mouse, actions),
        OperationsFocus::Escalation => draw_escalation(campaign, data, mouse, actions),
        OperationsFocus::Mirexis => draw_mirexis(campaign, data, mouse, actions),
        OperationsFocus::Outsider => draw_outsider(campaign, data, assets, visuals, mouse, actions),
    }
}

fn draw_status(campaign: &CampaignState, data: &GameData) {
    let doctrine_complete = campaign
        .strategy
        .research
        .iter()
        .any(|research| research.completed);
    let progress = super::operations::phase_progress_label(campaign, data, doctrine_complete);
    draw_text_block(
        &progress,
        188.0,
        160.0,
        904.0,
        70.0,
        20.0,
        4.0,
        dark::TEXT_BRIGHT,
    );
    for (index, faction) in campaign.strategy.factions.iter().enumerate() {
        let row = Rect::new(188.0 + index as f32 * 308.0, 255.0, 288.0, 82.0);
        draw_surface(
            row,
            &SurfaceStyle::new(Color::new(0.055, 0.105, 0.11, 1.0))
                .with_border(1.0, Color::new(0.24, 0.50, 0.47, 1.0)),
        );
        draw_ui_text_ex(
            &faction.name,
            row.x + 16.0,
            row.y + 31.0,
            TextStyle::new(19.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            &format!("ATTENTION {}", faction.attention),
            row.x + 16.0,
            row.y + 61.0,
            TextStyle::new(17.0, dark::WARNING).params(),
        );
    }
    if let Some(threat) = campaign.strategy.active_threat() {
        draw_ui_text_ex(
            &format!(
                "{} · {} OPERATIONS UNTIL ASSAULT · STRENGTH {}",
                threat.name, threat.operations_until, threat.strength
            ),
            188.0,
            391.0,
            TextStyle::new(19.0, dark::WARNING).params(),
        );
    } else {
        draw_ui_text_ex(
            "NO IMMINENT ASSAULT",
            188.0,
            391.0,
            TextStyle::new(19.0, dark::POSITIVE).params(),
        );
    }
    let ready = campaign
        .roster
        .iter()
        .filter(|character| character.availability == crate::campaign::Availability::Ready)
        .count();
    let recovering = campaign.roster.len() - ready;
    let defense = campaign.colony.defense_map();
    draw_ui_text_ex(
        &format!("ROSTER · {ready} READY · {recovering} RECOVERING"),
        188.0,
        449.0,
        TextStyle::new(19.0, dark::TEXT_BRIGHT).params(),
    );
    draw_ui_text_ex(
        &format!(
            "DEFENCE · {} COVER TILES · {} CRITICAL SITES",
            defense.cover_tiles.len(),
            defense.critical_objectives.len()
        ),
        188.0,
        479.0,
        TextStyle::new(18.0, dark::TEXT).params(),
    );
    if super::should_draw_colony_plan(campaign) {
        draw_text_block(
            &format!(
                "NEXT BUILD · {} · {} MATERIALS · ONE OPERATION · {} STRUCTURES MAPPED",
                campaign.colony.planned_construction.name(),
                campaign.colony.planned_construction.material_cost(),
                defense.blocked_tiles.len()
            ),
            188.0,
            505.0,
            904.0,
            70.0,
            18.0,
            4.0,
            dark::ACCENT,
        );
    }
}

fn draw_research(campaign: &CampaignState, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_ui_text_ex(
        &format!(
            "{} MATERIALS AVAILABLE",
            campaign.colony.resources.materials
        ),
        188.0,
        166.0,
        TextStyle::new(17.0, dark::TEXT).params(),
    );
    for (index, research) in campaign.strategy.research.iter().enumerate() {
        let row = Rect::new(188.0, 188.0 + index as f32 * 132.0, 904.0, 120.0);
        draw_surface(
            row,
            &SurfaceStyle::new(Color::new(0.055, 0.105, 0.11, 1.0))
                .with_border(1.0, Color::new(0.24, 0.50, 0.47, 1.0)),
        );
        draw_ui_text_ex(
            &research.name,
            row.x + 20.0,
            row.y + 31.0,
            TextStyle::new(22.0, dark::TEXT_BRIGHT).params(),
        );
        draw_text_block(
            &research.description,
            row.x + 20.0,
            row.y + 42.0,
            632.0,
            66.0,
            18.0,
            3.0,
            dark::TEXT,
        );
        let cost = campaign.research_material_cost(research.materials_cost);
        let label = if research.completed {
            "COMPLETED".to_owned()
        } else if campaign.colony.resources.materials < cost {
            format!("NEEDS {cost} MATERIALS")
        } else {
            format!("RESEARCH · {cost} MATERIALS")
        };
        if readable_button(
            Rect::new(row.right() - 236.0, row.y + 46.0, 216.0, 48.0),
            &label,
            campaign.can_complete_research(&research.id),
            mouse,
        ) {
            actions.push(UiAction::CompleteResearch(research.id.clone()));
        }
    }
}

fn draw_event(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(event) = campaign.strategy.available_event() else {
        return;
    };
    let Some(definition) = data.campaign.events.iter().find(|item| item.id == event.id) else {
        return;
    };
    draw_ui_text_ex(
        &event.title,
        188.0,
        184.0,
        TextStyle::new(25.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &definition.description,
        188.0,
        198.0,
        904.0,
        112.0,
        19.0,
        5.0,
        dark::TEXT,
    );
    let legacy_stat = if event.legacy_stat.is_empty() {
        definition.legacy_stat.as_str()
    } else {
        event.legacy_stat.as_str()
    };
    let legacy_amount = if event.legacy_amount == 0 {
        definition.legacy_amount
    } else {
        event.legacy_amount
    };
    let attention_faction = if event.attention_faction.is_empty() {
        "directorate"
    } else {
        event.attention_faction.as_str()
    };
    let attention_name = campaign
        .strategy
        .factions
        .iter()
        .find(|faction| faction.id == attention_faction)
        .map_or(attention_faction, |faction| faction.name.as_str());
    draw_ui_text_ex(
        &format!(
            "COST {} FOOD · BOND +2 · {} ATTENTION {:+}",
            event.food_cost,
            attention_name.to_uppercase(),
            event.attention_change
        ),
        188.0,
        314.0,
        TextStyle::new(17.0, dark::ACCENT).params(),
    );
    for (index, participant_id) in event.participants.iter().take(2).enumerate() {
        let Some(character) = campaign
            .roster
            .iter()
            .find(|item| &item.id == participant_id)
        else {
            continue;
        };
        let card = Rect::new(188.0 + index as f32 * 460.0, 338.0, 444.0, 242.0);
        draw_surface(
            card,
            &SurfaceStyle::new(Color::new(0.055, 0.105, 0.11, 1.0))
                .with_border(1.0, Color::new(0.35, 0.70, 0.62, 1.0)),
        );
        crate::portrait_ui::draw_character_portrait(
            assets,
            visuals,
            Rect::new(card.x + 16.0, card.y + 16.0, 82.0, 104.0),
            &character.id,
            &character.name,
            dark::ACCENT,
        );
        draw_ui_text_ex(
            &character.name,
            card.x + 116.0,
            card.y + 50.0,
            TextStyle::new(23.0, dark::TEXT_BRIGHT).params(),
        );
        draw_text_block(
            &format!(
                "Carries {:+} {} into future battles.",
                legacy_amount, legacy_stat
            ),
            card.x + 116.0,
            card.y + 62.0,
            308.0,
            64.0,
            18.0,
            4.0,
            dark::TEXT,
        );
        let enabled = campaign
            .strategy
            .can_resolve_first_event(campaign.colony.resources.food);
        let label = if enabled {
            "CHOOSE CARRIER".to_owned()
        } else {
            format!("NEEDS {} FOOD", event.food_cost)
        };
        if readable_button(
            Rect::new(card.x + 16.0, card.bottom() - 68.0, 412.0, 50.0),
            &label,
            enabled,
            mouse,
        ) {
            actions.push(UiAction::ResolveCharacterEvent(participant_id.clone()));
        }
    }
}

fn draw_legacy(campaign: &CampaignState, data: &GameData) {
    let Some(dossier) = crate::epilogue::derive(campaign) else {
        return;
    };
    if let Some(path) = data
        .campaign
        .mirexis_paths
        .iter()
        .find(|path| path.id == campaign.strategy.mirexis_path_id)
    {
        draw_text_block(
            &path.legacy,
            188.0,
            154.0,
            904.0,
            54.0,
            17.0,
            3.0,
            dark::TEXT,
        );
    }
    for (index, line) in dossier.register_rows().iter().enumerate() {
        let row = Rect::new(188.0, 214.0 + index as f32 * 55.0, 904.0, 50.0);
        draw_surface(
            row,
            &SurfaceStyle::new(Color::new(0.055, 0.09, 0.095, 1.0))
                .with_border(1.0, Color::new(0.22, 0.43, 0.42, 1.0)),
        );
        draw_text_block(
            line,
            row.x + 16.0,
            row.y + 5.0,
            row.w - 32.0,
            40.0,
            17.0,
            3.0,
            dark::TEXT_BRIGHT,
        );
    }
}

struct BranchCard<'a> {
    name: &'a str,
    description: &'a str,
    outcome: &'a str,
    cost: &'a str,
    enabled: bool,
    action: UiAction,
}

fn draw_branch_card(index: usize, card: BranchCard<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let row = Rect::new(188.0, 188.0 + index as f32 * 132.0, 904.0, 120.0);
    draw_surface(
        row,
        &SurfaceStyle::new(Color::new(0.055, 0.105, 0.11, 1.0))
            .with_border(1.0, Color::new(0.24, 0.50, 0.47, 1.0)),
    );
    draw_ui_text_ex(
        card.name,
        row.x + 20.0,
        row.y + 30.0,
        TextStyle::new(22.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        card.description,
        row.x + 20.0,
        row.y + 40.0,
        630.0,
        54.0,
        17.0,
        3.0,
        dark::TEXT,
    );
    draw_ui_text_ex(
        &format!("{} · COST {}", card.outcome, card.cost),
        row.x + 20.0,
        row.y + 107.0,
        TextStyle::new(16.0, dark::ACCENT).params(),
    );
    if readable_button(
        Rect::new(row.right() - 236.0, row.y + 43.0, 216.0, 48.0),
        if card.enabled {
            "CHOOSE THIS PATH"
        } else {
            "UNAVAILABLE"
        },
        card.enabled,
        mouse,
    ) {
        actions.push(card.action);
    }
}

fn draw_contact(
    campaign: &CampaignState,
    data: &GameData,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_ui_text_ex(
        &format!(
            "Choose one response to the alien signal.  ·  {} ALIEN COMPONENTS HELD",
            campaign.colony.resources.alien_components
        ),
        188.0,
        166.0,
        TextStyle::new(17.0, dark::TEXT).params(),
    );
    for (index, protocol) in data.campaign.contact_protocols.iter().enumerate() {
        let outcome = if protocol.materials_bonus > 0 {
            format!("GAIN {} MATERIALS", protocol.materials_bonus)
        } else if protocol.biomass_bonus > 0 {
            format!("GAIN {} BIOMASS", protocol.biomass_bonus)
        } else {
            format!("GAIN {} POWER", protocol.power_bonus)
        };
        draw_branch_card(
            index,
            BranchCard {
                name: &protocol.name,
                description: &protocol.description,
                outcome: &outcome,
                cost: &format!("{} ALIEN COMPONENTS", protocol.alien_components_cost),
                enabled: campaign.colony.resources.alien_components
                    >= protocol.alien_components_cost,
                action: UiAction::ChooseContactProtocol(protocol.id.clone()),
            },
            mouse,
            actions,
        );
    }
}

fn draw_escalation(
    campaign: &CampaignState,
    data: &GameData,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_ui_text_ex(
        &format!(
            "Choose one response to the three converging powers.  ·  {}",
            held_balance(campaign)
        ),
        188.0,
        166.0,
        TextStyle::new(17.0, dark::TEXT).params(),
    );
    for (index, response) in data.campaign.escalation_responses.iter().enumerate() {
        let outcome = if response.threat_delay > 0 {
            format!("DELAY ASSAULT +{} OPERATIONS", response.threat_delay)
        } else if response.attention_change_all < 0 {
            format!("ALL FACTIONS ATTENTION {}", response.attention_change_all)
        } else {
            format!(
                "GAIN {} MATERIALS · ATTENTION +{}",
                response.materials_bonus, response.attention_change_all
            )
        };
        draw_branch_card(
            index,
            BranchCard {
                name: &response.name,
                description: &response.description,
                outcome: &outcome,
                cost: &branch_cost(
                    response.materials_cost,
                    response.biomass_cost,
                    response.power_cost,
                ),
                enabled: super::decisions::resources_can_pay(
                    &campaign.colony.resources,
                    response.materials_cost,
                    response.biomass_cost,
                    response.power_cost,
                ),
                action: UiAction::ChooseEscalationResponse(response.id.clone()),
            },
            mouse,
            actions,
        );
    }
}

fn draw_mirexis(
    campaign: &CampaignState,
    data: &GameData,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_ui_text_ex(
        &format!(
            "Choose what the colony becomes after Mirexis.  ·  {}",
            held_balance(campaign)
        ),
        188.0,
        166.0,
        TextStyle::new(17.0, dark::TEXT).params(),
    );
    for (index, path) in data.campaign.mirexis_paths.iter().enumerate() {
        let outcome = if path.defense_cover_bonus > 0 {
            format!("DEFENCE COVER +{}", path.defense_cover_bonus)
        } else if path.deployment_food_discount > 0 {
            format!("DEPLOYMENT FOOD -{}", path.deployment_food_discount)
        } else {
            format!("VICTORY POWER +{}", path.power_bonus)
        };
        draw_branch_card(
            index,
            BranchCard {
                name: &path.name,
                description: &path.description,
                outcome: &outcome,
                cost: &branch_cost(path.materials_cost, path.biomass_cost, path.power_cost),
                enabled: super::decisions::resources_can_pay(
                    &campaign.colony.resources,
                    path.materials_cost,
                    path.biomass_cost,
                    path.power_cost,
                ),
                action: UiAction::ChooseMirexisPath(path.id.clone()),
            },
            mouse,
            actions,
        );
    }
}

/// Balances spent by branch choices, shown once above the cards.
fn held_balance(campaign: &CampaignState) -> String {
    format!(
        "HELD {} MATERIALS · {} BIOMASS · {} POWER",
        campaign.colony.resources.materials,
        campaign.colony.resources.biomass,
        campaign.colony.resources.power
    )
}

fn branch_cost(materials: i32, biomass: i32, power: i32) -> String {
    let costs = [
        (materials, "MATERIALS"),
        (biomass, "BIOMASS"),
        (power, "POWER"),
    ]
    .into_iter()
    .filter(|(amount, _)| *amount > 0)
    .map(|(amount, resource)| format!("{amount} {resource}"))
    .collect::<Vec<_>>();
    costs.join(" · ")
}

fn draw_outsider(
    campaign: &CampaignState,
    data: &GameData,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(beat) = campaign.outsider_arc_beat(data) else {
        return;
    };
    visuals.draw_portrait(
        assets,
        &beat.outsider_id,
        &beat.outsider_name,
        Rect::new(188.0, 168.0, 92.0, 112.0),
        dark::ACCENT,
    );
    draw_ui_text_ex(
        &beat.title,
        304.0,
        189.0,
        TextStyle::new(25.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        &beat.description,
        304.0,
        204.0,
        780.0,
        104.0,
        19.0,
        4.0,
        dark::TEXT,
    );
    for (index, choice) in beat.choices.iter().take(2).enumerate() {
        let card = Rect::new(188.0 + index as f32 * 460.0, 330.0, 444.0, 250.0);
        draw_surface(
            card,
            &SurfaceStyle::new(Color::new(0.055, 0.105, 0.11, 1.0))
                .with_border(1.0, Color::new(0.24, 0.50, 0.47, 1.0)),
        );
        draw_ui_text_ex(
            &choice.label,
            card.x + 16.0,
            card.y + 31.0,
            TextStyle::new(22.0, dark::TEXT_BRIGHT).params(),
        );
        draw_text_block(
            &choice.description,
            card.x + 16.0,
            card.y + 43.0,
            412.0,
            90.0,
            18.0,
            4.0,
            dark::TEXT,
        );
        draw_text_block(
            &format!(
                "LEGACY {:+} {} · ATTENTION {:+} · {}",
                choice.legacy_amount,
                choice.legacy_stat.to_uppercase(),
                choice.attention_change,
                crate::outsider_ui::cost_label(&campaign.colony.resources, choice)
            ),
            card.x + 16.0,
            card.y + 144.0,
            412.0,
            55.0,
            15.0,
            3.0,
            dark::ACCENT,
        );
        if readable_button(
            Rect::new(card.x + 16.0, card.bottom() - 61.0, 412.0, 45.0),
            "CHOOSE THIS RESPONSE",
            crate::outsider_ui::affordable(campaign, choice),
            mouse,
        ) {
            actions.push(UiAction::ResolveOutsiderBeat(beat.stage, choice.id.clone()));
        }
    }
}
