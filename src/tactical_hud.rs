//! Minimal tactical chrome and the on-demand command drawer.

use crate::first_hour::FirstHourStage;
use crate::state::TacticalPhase;
use crate::ui::{draw_ui_text_ex, UiAction, UiContext};
use crate::ui_widgets::{action_status, button, readable_button};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{
    dark, draw_badge, draw_surface, draw_surface_with_title, draw_text_block, meter, SurfaceStyle,
    TextStyle,
};

pub const EDGE_X: f32 = 1184.0;
pub const EDGE_WIDTH: f32 = 80.0;
pub const EDGE_BUTTON_HEIGHT: f32 = 44.0;
pub const EDGE_GAP: f32 = 6.0;

pub fn command_button_bounds() -> Rect {
    Rect::new(EDGE_X, 126.0, EDGE_WIDTH, EDGE_BUTTON_HEIGHT)
}

pub fn end_phase_button_bounds() -> Rect {
    edge_button_bounds(2)
}

pub fn rail_bounds() -> Rect {
    Rect::new(EDGE_X - 4.0, 108.0, EDGE_WIDTH + 8.0, 412.0)
}

/// Objective interaction sits on the rail directly under End Phase.
pub fn objective_button_bounds() -> Rect {
    edge_button_bounds(3)
}

pub fn draw(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_world_chrome(ctx);
    draw_edge_controls(ctx, mouse, actions);
    if ctx.tactical_panel_open {
        draw_command_panel(ctx, mouse, actions);
    }
}

pub fn status_bar_bounds() -> Rect {
    Rect::new(24.0, 18.0, 820.0, 48.0)
}

/// One status bar: operation, round against its limit, objective, selection.
pub fn draw_world_chrome(ctx: &UiContext<'_>) {
    let bar = status_bar_bounds();
    draw_surface(
        bar,
        &SurfaceStyle::new(Color::new(0.025, 0.055, 0.060, 0.88))
            .with_border(1.0, Color::new(0.28, 0.78, 0.66, 0.82))
            .with_left_accent(4.0, Color::new(0.34, 0.86, 0.68, 1.0)),
    );
    let title = ctx.mission.name.to_uppercase();
    draw_text_ex(
        &title,
        bar.x + 16.0,
        bar.y + 20.0,
        TextStyle::new(15.0, dark::TEXT_BRIGHT).params(),
    );
    let title_width = macroquad_toolkit::ui::measure_ui_text(&title, None, 15, 1.0).width;
    draw_text_ex(
        format!(
            "ROUND {}/{}",
            ctx.session.tactical.round, ctx.mission.round_limit
        ),
        bar.x + 32.0 + title_width,
        bar.y + 20.0,
        TextStyle::new(14.0, dark::TEXT).params(),
    );
    let mut status = Vec::new();
    if !matches!(
        ctx.first_hour.stage,
        FirstHourStage::FirstOperation | FirstHourStage::SecondOperationTactical
    ) {
        status.push(format!(
            "OBJECTIVE // {}",
            crate::objective_ui::progress(ctx.session, ctx.mission)
        ));
    }
    if let Some(selected) = ctx.session.selected_unit() {
        status.push(format!(
            "SELECTED // {} · {} AP",
            selected.name, selected.action_points
        ));
    }
    draw_text_ex(
        status.join("    "),
        bar.x + 16.0,
        bar.y + 39.0,
        TextStyle::new(13.0, Color::new(0.62, 0.96, 0.80, 1.0)).params(),
    );
    let phase = match ctx.session.tactical.phase {
        TacticalPhase::Player => "COLONY PHASE",
        TacticalPhase::Enemy => "HOSTILE PHASE",
    };
    draw_badge(
        Rect::new(864.0, 22.0, 188.0, 30.0),
        phase,
        Color::new(0.08, 0.25, 0.21, 0.92),
        dark::TEXT,
    );
    crate::first_hour_investment_ui::draw_tactical_summary(ctx.first_hour, vec2(864.0, 66.0));
}

pub fn draw_edge_controls(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let has_objective = crate::objective_ui::rail_label(
        ctx.mission.objective_kind,
        ctx.session.tactical.objective_state,
    )
    .is_some();
    // Without an objective button the lower rail closes the empty slot.
    let shift = if has_objective {
        0.0
    } else {
        -(EDGE_BUTTON_HEIGHT + EDGE_GAP)
    };
    let mut rail = rail_bounds();
    rail.h += shift;
    draw_surface(
        rail,
        &SurfaceStyle::new(Color::new(0.025, 0.055, 0.060, 0.92))
            .with_border(1.0, Color::new(0.20, 0.50, 0.48, 0.85)),
    );
    draw_text_ex(
        "ACTIONS",
        EDGE_X + 9.0,
        121.0,
        TextStyle::new(13.0, Color::new(0.62, 0.90, 0.82, 1.0)).params(),
    );
    edge_button(
        command_button_bounds(),
        if ctx.tactical_panel_open {
            "CLOSE"
        } else {
            "COMMAND"
        },
        mouse,
        actions,
        UiAction::ToggleTacticalPanel,
    );
    if readable_button(
        edge_button_bounds(1),
        "NEXT READY",
        crate::phase_readiness::ready_count(ctx.session) > 0,
        mouse,
    ) {
        actions.push(UiAction::SelectNextReady);
    }
    let ready = crate::phase_readiness::ready_count(ctx.session);
    let end_label = if ctx.end_phase_armed {
        "CONFIRM END"
    } else {
        "END PHASE"
    };
    if readable_button(end_phase_button_bounds(), end_label, true, mouse) {
        actions.push(UiAction::EndPhase);
    }
    draw_objective_action(ctx, mouse, actions);
    draw_text_ex(
        format!("{ready} READY"),
        EDGE_X + 10.0,
        344.0 + shift,
        TextStyle::new(14.0, dark::TEXT_BRIGHT).params(),
    );
    edge_button(
        Rect::new(EDGE_X, 362.0 + shift, EDGE_WIDTH, EDGE_BUTTON_HEIGHT),
        "LOG",
        mouse,
        actions,
        UiAction::ToggleBattleLog,
    );
    edge_button(
        Rect::new(EDGE_X, 412.0 + shift, EDGE_WIDTH, EDGE_BUTTON_HEIGHT),
        "GUIDE",
        mouse,
        actions,
        UiAction::ToggleTacticalHelp,
    );
    edge_button(
        Rect::new(EDGE_X, 462.0 + shift, EDGE_WIDTH, EDGE_BUTTON_HEIGHT),
        "MENU",
        mouse,
        actions,
        UiAction::ToggleUtilities,
    );
}

pub fn edge_button_bounds(index: usize) -> Rect {
    let first = command_button_bounds();
    Rect::new(
        EDGE_X,
        first.y + index as f32 * (EDGE_BUTTON_HEIGHT + EDGE_GAP),
        EDGE_WIDTH,
        EDGE_BUTTON_HEIGHT,
    )
}

pub fn edge_button(
    rect: Rect,
    label: &str,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    action: UiAction,
) {
    if readable_button(rect, label, true, mouse) {
        actions.push(action);
    }
}

/// Top of the drawer's action rows, directly under the selected unit's
/// details (or the hostile inspector, which ends at the same line).
pub fn drawer_actions_top(panel: Rect) -> f32 {
    panel.y + 330.0
}

/// The drawer frame that unit details and actions are laid out against: it
/// lifts into the forecast line when no reinforcement wave is coming.
pub fn drawer_content_rect(session: &crate::state::GameSession) -> Rect {
    let panel = crate::ui::tactical_command_panel_rect();
    if crate::reinforcements::next_wave_forecast(session).is_some() {
        panel
    } else {
        Rect::new(panel.x, panel.y - 30.0, panel.w, panel.h)
    }
}

pub fn draw_command_panel(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let panel = crate::ui::tactical_command_panel_rect();
    draw_surface_with_title(
        panel,
        Some("COMMAND DRAWER"),
        &SurfaceStyle::new(Color::new(0.035, 0.065, 0.070, 0.985))
            .with_border(2.0, Color::new(0.32, 0.78, 0.66, 0.98))
            .with_inner_border(6.0, 1.0, Color::new(0.17, 0.33, 0.32, 0.75))
            .with_header(38.0, Color::new(0.07, 0.12, 0.125, 1.0)),
        TextStyle::new(16.0, dark::TEXT),
    );
    let x = panel.x + 18.0;
    crate::objective_ui::draw_forecast(ctx.session, x, panel);
    let panel = drawer_content_rect(ctx.session);
    let selected = ctx.session.selected_unit();
    if !crate::enemy_intent_ui::draw_inspector(
        ctx.session,
        ctx.data.config.max_action_points,
        panel,
        ctx.assets,
        ctx.visuals,
    ) {
        draw_selected_unit(ctx, panel, x, selected);
    }

    crate::skill_ui::draw_action_buttons(
        ctx,
        selected,
        Rect::new(x, drawer_actions_top(panel), panel.w - 36.0, 34.0),
        mouse,
        actions,
    );
    draw_ability_actions(ctx, panel, selected, x, mouse, actions);
    draw_overwatch_action(ctx, panel, selected, x, mouse, actions);
}

pub fn draw_selected_unit(
    ctx: &UiContext<'_>,
    panel: Rect,
    x: f32,
    selected: Option<&crate::state::UnitState>,
) {
    draw_text_ex(
        "SELECTED COLONIST",
        x,
        panel.y + 100.0,
        TextStyle::new(15.0, Color::new(0.62, 0.96, 0.80, 1.0)).params(),
    );
    let Some(unit) = selected else {
        draw_ui_text_ex(
            "Select a colonist on the field",
            x,
            panel.y + 146.0,
            TextStyle::new(16.0, dark::TEXT_DIM).params(),
        );
        return;
    };
    let weapon_name = unit
        .equipment_ids
        .iter()
        .filter_map(|id| ctx.data.equipment.iter().find(|item| &item.id == id))
        .find(|item| item.slot == "primary")
        .map_or("Unarmed", |item| item.name.as_str());
    crate::portrait_ui::draw_character_portrait(
        ctx.assets,
        ctx.visuals,
        Rect::new(x, panel.y + 110.0, 88.0, 96.0),
        &unit.id,
        &unit.name,
        Color::new(0.28, 0.88, 0.72, 1.0),
    );
    let detail_x = x + 102.0;
    draw_ui_text_ex(
        &unit.name,
        detail_x,
        panel.y + 134.0,
        TextStyle::new(21.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_ex(
        format!("{} // {}", unit.role, unit.mutation),
        detail_x,
        panel.y + 158.0,
        TextStyle::new(15.0, dark::TEXT).params(),
    );
    draw_text_ex(
        weapon_name,
        detail_x,
        panel.y + 178.0,
        TextStyle::new(14.0, dark::ACCENT).params(),
    );
    draw_text_ex(
        format!(
            "{} DMG · R{} · {} AP · A{} · M{}",
            unit.effective_weapon_damage(),
            unit.weapon_range,
            unit.weapon_ap_cost,
            unit.effective_armour(),
            unit.move_range
        ),
        detail_x,
        panel.y + 196.0,
        TextStyle::new(13.0, dark::ACCENT).params(),
    );
    meter(
        Rect::new(x, panel.y + 214.0, panel.w - 36.0, 20.0),
        unit.health as f32,
        unit.max_health as f32,
        dark::POSITIVE,
        Some(&format!("VITALS {}/{}", unit.health, unit.max_health)),
    );
    meter(
        Rect::new(x, panel.y + 242.0, panel.w - 36.0, 20.0),
        unit.action_points as f32,
        ctx.data.config.max_action_points as f32,
        Color::new(0.33, 0.65, 0.92, 1.0),
        Some(&format!("ACTION POINTS {}", unit.action_points)),
    );
    draw_text_block(
        &action_status(unit),
        x,
        panel.y + 268.0,
        panel.w - 36.0,
        46.0,
        14.0,
        2.0,
        dark::TEXT,
    );
}

pub fn draw_objective_action(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let Some(label) = crate::objective_ui::rail_label(
        ctx.mission.objective_kind,
        ctx.session.tactical.objective_state,
    ) else {
        return;
    };
    if readable_button(
        objective_button_bounds(),
        label,
        ctx.session.can_interact_selected(),
        mouse,
    ) {
        actions.push(UiAction::InteractObjective);
    }
}

pub fn draw_ability_actions(
    ctx: &UiContext<'_>,
    panel: Rect,
    selected: Option<&crate::state::UnitState>,
    x: f32,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let action_width = (panel.w - 52.0) / 3.0;
    if button(
        Rect::new(x, drawer_actions_top(panel) + 42.0, action_width, 34.0),
        crate::ui::mutation_button_label(selected, ctx.session.can_activate_selected_mutation()),
        ctx.session.can_activate_selected_mutation(),
        mouse,
    ) {
        actions.push(UiAction::ActivateMutation);
    }
    crate::class_action_ui::draw_action_button(
        ctx,
        selected,
        Rect::new(
            x + action_width + 8.0,
            drawer_actions_top(panel) + 42.0,
            action_width,
            34.0,
        ),
        mouse,
        actions,
    );
    crate::equipment_ui::draw_action_button(
        ctx,
        selected,
        Rect::new(
            x + (action_width + 8.0) * 2.0,
            drawer_actions_top(panel) + 42.0,
            action_width,
            34.0,
        ),
        mouse,
        actions,
    );
}

pub fn draw_overwatch_action(
    ctx: &UiContext<'_>,
    panel: Rect,
    selected: Option<&crate::state::UnitState>,
    x: f32,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let overwatch_enabled = ctx.session.can_set_selected_overwatch();
    if button(
        Rect::new(x, drawer_actions_top(panel) + 86.0, panel.w - 36.0, 44.0),
        crate::overwatch::overwatch_button_label(selected, overwatch_enabled),
        overwatch_enabled,
        mouse,
    ) {
        actions.push(UiAction::SetOverwatch);
    }
}
