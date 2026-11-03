//! Three-quarter battlefield rendering, projected overlays, depth, and hit handling.
pub mod rendering;
pub use rendering::*;

use crate::data::{ObjectiveKind, Team};
use crate::first_hour::{FirstHourProgress, TacticalLesson};
use crate::grid_ui::{
    CameraInsets, GridView, WorldCamera, CANOPY_ART_PIVOT, CANOPY_ART_SCALE, TERRAIN_ART_PIVOT,
    TERRAIN_ART_SCALE,
};
use crate::state::{GameSession, ObjectiveState};
use crate::ui::{TargetingView, UiAction, UiContext};
use macroquad::prelude::*;
use macroquad_toolkit::grid::TilePos;
use macroquad_toolkit::prelude::{draw_surface, SurfaceStyle};

pub mod targeting_card;

pub fn tactical_panel() -> Rect {
    crate::ui::tactical_world_rect()
}

pub fn tactical_viewport(panel: Rect) -> Rect {
    Rect::new(panel.x + 8.0, panel.y + 8.0, panel.w - 16.0, panel.h - 16.0)
}

pub fn map_input_enabled(input_enabled: bool, command_open: bool, mouse: Vec2) -> bool {
    input_enabled
        && !crate::camera_controls::tactical_bounds().contains(mouse)
        && !crate::tactical_hud::rail_bounds().contains(mouse)
        && !(command_open && crate::ui::tactical_command_panel_rect().contains(mouse))
}

pub fn camera_art_insets(zoom: f32) -> CameraInsets {
    CameraInsets {
        left: 4.0 * zoom,
        top: 42.0 * zoom,
        right: 4.0 * zoom,
        bottom: 18.0 * zoom,
    }
}

fn draw_tactical_world(
    ctx: &UiContext<'_>,
    view: GridView,
    grid_rect: Rect,
    hovered: Option<TilePos>,
    tiles: &[TilePos],
    preview_tile: TilePos,
) {
    crate::ui::set_ui_clip(ctx.ui, Some(grid_rect));
    for position in tiles {
        if view.terrain_is_visible(*position, grid_rect, 30.0) {
            draw_terrain_tile(ctx, view, *position, hovered);
        }
    }
    draw_obscuring_fields(ctx, view);
    targeting_card::draw_class_action_target_tiles(ctx, view);
    targeting_card::draw_skill_target_tiles(ctx, view);
    for position in tiles {
        if view.is_visible(*position, grid_rect, 90.0) {
            draw_tile_contents(ctx, view, *position);
        }
    }
    crate::cover_ui::draw_edges(view, &ctx.session.tactical.cover_edges);
    crate::reinforcement_ui::draw(ctx.session, view, ctx.assets, ctx.visuals);
    crate::enemy_intent_ui::draw_forecast(ctx.session, ctx.data.config.max_action_points, view);
    crate::action_preview_ui::draw_route(ctx.session, preview_tile, view);

    let mut units = ctx.session.tactical.units.iter().collect::<Vec<_>>();
    units.sort_by_key(|unit| unit.position.x + unit.position.y);
    for unit in units {
        let targetable = targetable_unit(ctx, unit);
        crate::tactical_unit_ui::draw_unit(
            ctx.assets,
            ctx.visuals,
            view,
            unit,
            ctx.data.config.max_action_points,
            ctx.session.tactical.selected_unit.as_deref() == Some(&unit.id),
            targetable,
        );
    }
    draw_foreground(ctx, view, hovered);
    ctx.feedback
        .draw(ctx.session, view, ctx.assets, ctx.visuals);
    crate::ui::set_ui_clip(ctx.ui, None);
}

fn targetable_unit(ctx: &UiContext<'_>, unit: &crate::state::UnitState) -> bool {
    match ctx.targeting {
        Some(TargetingView::Equipment {
            unit_id,
            equipment_id,
        }) => ctx
            .session
            .can_use_equipment(unit_id, equipment_id, &unit.id),
        Some(TargetingView::ClassAction {
            unit_id,
            target_kind,
        }) if target_kind != crate::data::TechniqueTarget::Tile => {
            ctx.session.can_target_class_action(unit_id, &unit.id)
        }
        Some(TargetingView::Skill { unit_id, skill_id })
            if crate::skills::target_kind(skill_id) != Some(crate::data::TechniqueTarget::Tile) =>
        {
            crate::skills::can_target_unit(ctx.session, unit_id, skill_id, &unit.id)
        }
        _ => false,
    }
}

struct TacticalControlsContext<'a, 'b> {
    ctx: &'a UiContext<'b>,
    panel: Rect,
    grid_rect: Rect,
    view: GridView,
    hovered_unit: Option<&'b crate::state::UnitState>,
    hovered: Option<TilePos>,
    preview_tile: TilePos,
    mouse: Vec2,
    input_enabled: bool,
    map_input_enabled: bool,
    suppress_map_click: bool,
    actions: &'a mut Vec<UiAction>,
}

fn draw_tactical_controls(context: TacticalControlsContext<'_, '_>) {
    let TacticalControlsContext {
        ctx,
        panel,
        grid_rect,
        view,
        hovered_unit,
        hovered,
        preview_tile,
        mouse,
        input_enabled,
        map_input_enabled,
        suppress_map_click,
        actions,
    } = context;
    if input_enabled {
        if let Some(unit) = hovered_unit {
            let tooltip_viewport = if ctx.tactical_panel_open {
                Rect::new(
                    grid_rect.x,
                    grid_rect.y,
                    crate::ui::tactical_command_panel_rect().x - grid_rect.x - 8.0,
                    grid_rect.h,
                )
            } else {
                grid_rect
            };
            crate::tactical_unit_ui::draw_hover_card(unit, view, tooltip_viewport);
        }
    }
    crate::first_hour_tactical_ui::draw_map_focus(ctx, view, grid_rect, input_enabled);
    let preview_input_consumed = crate::action_preview_ui::draw(
        ctx.session,
        preview_tile,
        panel,
        ctx.assets,
        ctx.visuals,
        crate::action_preview_ui::PreviewInteraction {
            mouse,
            actions,
            interactive: map_input_enabled && ctx.targeting.is_none(),
        },
    );
    if ctx.targeting.is_some() {
        targeting_card::draw(ctx, preview_tile, panel, mouse, actions);
    }
    handle_click(
        ctx,
        hovered,
        grid_rect,
        mouse,
        suppress_map_click || preview_input_consumed || !map_input_enabled,
        actions,
    );
}

pub fn draw(
    ctx: &UiContext<'_>,
    camera: &mut WorldCamera,
    mouse: Vec2,
    input_enabled: bool,
    actions: &mut Vec<UiAction>,
) -> bool {
    let panel = tactical_panel();
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.018, 0.034, 0.040, 0.99))
            .with_border(1.0, Color::new(0.20, 0.50, 0.48, 0.9))
            .with_inner_border(6.0, 1.0, Color::new(0.16, 0.28, 0.28, 0.7))
            .with_left_accent(4.0, Color::new(0.18, 0.54, 0.48, 0.9)),
    );
    let grid_rect = tactical_viewport(panel);
    let map_input_enabled = map_input_enabled(input_enabled, ctx.tactical_panel_open, mouse);
    if map_input_enabled {
        camera.reveal_changed_tactical_selection(ctx.session.tactical.selected_tile, grid_rect);
    }
    let over_camera_controls = crate::camera_controls::tactical_bounds().contains(mouse);
    let world_gesture_active = camera.primary_gesture_active();
    if input_enabled && over_camera_controls && is_mouse_button_pressed(MouseButton::Left) {
        camera.guard_next_primary_release();
    }
    let over_forecast = crate::action_preview_ui::attack_card_bounds(panel).contains(mouse)
        && crate::action_preview_ui::attack_preview_is_valid(
            ctx.session,
            ctx.session.tactical.selected_tile,
        );
    let over_targeting =
        ctx.targeting.is_some() && targeting_card::card_bounds(panel).contains(mouse);
    let camera_dragged = if map_input_enabled && !over_forecast && !over_targeting {
        camera.update(grid_rect, mouse)
    } else if input_enabled && over_camera_controls {
        if is_mouse_button_released(MouseButton::Left) {
            camera.clear_pointer_interaction();
            world_gesture_active
        } else {
            false
        }
    } else {
        camera.clear_pointer_interaction();
        false
    };
    let suppress_map_click = !input_enabled || camera_dragged;
    camera.step_glide(grid_rect, get_frame_time());
    camera.clamp_isometric_with_insets(
        ctx.session.tactical.fog.width,
        ctx.session.tactical.fog.height,
        crate::grid_ui::TACTICAL_HALF_WIDTH,
        crate::grid_ui::TACTICAL_HALF_HEIGHT,
        grid_rect,
        camera_art_insets(camera.zoom),
    );
    let view = GridView::with_camera(
        ctx.session.tactical.fog.width,
        ctx.session.tactical.fog.height,
        grid_rect,
        camera,
    );
    draw_backdrop(grid_rect);
    if !ctx.session.tactical.hazards.is_empty() {
        crate::hazard_ui::draw_legend(panel);
    }
    let ground_hovered = grid_rect
        .contains(mouse)
        .then(|| view.tile_at(mouse))
        .flatten();
    let hovered_unit = grid_rect.contains(mouse).then(|| {
        ctx.session
            .tactical
            .units
            .iter()
            .filter(|unit| crate::tactical_unit_ui::hover_hit(view, unit, mouse))
            .max_by_key(|unit| unit.position.x + unit.position.y)
    });
    let hovered_unit = hovered_unit.flatten();
    let hovered = hovered_unit.map(|unit| unit.position).or(ground_hovered);
    let mut tiles = ctx
        .session
        .tactical
        .fog
        .iter_with_pos()
        .map(|(position, _)| position)
        .collect::<Vec<_>>();
    tiles.sort_by_key(|position| position.x + position.y);
    let preview_tile = if crate::action_preview_ui::attack_card_bounds(panel).contains(mouse)
        && crate::action_preview_ui::attack_preview_is_valid(
            ctx.session,
            ctx.session.tactical.selected_tile,
        ) {
        ctx.session.tactical.selected_tile
    } else {
        hovered.unwrap_or(ctx.session.tactical.selected_tile)
    };
    draw_tactical_world(ctx, view, grid_rect, hovered, &tiles, preview_tile);
    draw_tactical_controls(TacticalControlsContext {
        ctx,
        panel,
        grid_rect,
        view,
        hovered_unit,
        hovered,
        preview_tile,
        mouse,
        input_enabled,
        map_input_enabled,
        suppress_map_click,
        actions,
    });
    crate::camera_controls::draw_tactical(
        mouse,
        input_enabled && !world_gesture_active,
        ctx.session.selected_unit().is_some(),
        actions,
    );
    camera_dragged
}
