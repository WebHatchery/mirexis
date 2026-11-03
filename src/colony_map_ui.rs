//! Interactive isometric colony map and modular settlement building art.

use crate::campaign::CampaignState;
use crate::colony::{BuildingKind, COLONY_HEIGHT, COLONY_WIDTH, SETTLEMENT_CENTER};
use crate::data::GameData;
use crate::grid_ui::WorldCamera;
use crate::ui::UiAction;
use crate::visual_assets::VisualCatalog;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::ui::VirtualUi;

pub const COLONY_HALF_WIDTH: f32 = 26.0;
pub const COLONY_HALF_HEIGHT: f32 = 13.0;

pub mod building_art;
pub mod controls;
pub mod identity_art;
pub mod interaction;
pub mod plot;
pub mod terrain;
pub mod view;
pub use plot::in_clearance_zone;
pub use view::ColonyView;

pub struct ColonyMapContext<'a> {
    pub campaign: &'a CampaignState,
    pub data: &'a GameData,
    pub assets: &'a AssetManager,
    pub visuals: &'a VisualCatalog,
    pub ui: &'a VirtualUi,
    pub camera: &'a WorldCamera,
    pub explorer: &'a crate::colony_exploration::ColonyExplorer,
    pub mouse: Vec2,
    pub operations_open: bool,
    pub interaction_enabled: bool,
    pub suppress_map_release: bool,
    pub actions: &'a mut Vec<UiAction>,
}

struct ColonyArtContext<'a> {
    campaign: &'a CampaignState,
    data: &'a GameData,
    assets: &'a AssetManager,
    visuals: &'a VisualCatalog,
    explorer: &'a crate::colony_exploration::ColonyExplorer,
    view: ColonyView,
    mouse: Vec2,
    interaction_enabled: bool,
    operations_open: bool,
}

struct ColonyInteractionContext<'a> {
    campaign: &'a CampaignState,
    data: &'a GameData,
    camera: &'a WorldCamera,
    explorer: &'a crate::colony_exploration::ColonyExplorer,
    view: ColonyView,
    mouse: Vec2,
    hovered: Option<[i32; 2]>,
    clicked_npc: Option<String>,
    interaction_enabled: bool,
    operations_open: bool,
    suppress_map_release: bool,
    actions: &'a mut Vec<UiAction>,
}

/// Draws the colony and returns the in-world interaction tag, if one shows.
pub fn draw(context: ColonyMapContext<'_>) -> Option<Rect> {
    let ColonyMapContext {
        campaign,
        data,
        assets,
        visuals,
        ui,
        camera,
        explorer,
        mouse,
        operations_open,
        interaction_enabled,
        suppress_map_release,
        actions,
    } = context;
    let panel = panel_bounds(operations_open);
    let viewport = viewport_bounds(panel);
    let view = ColonyView::new(viewport, camera);
    draw_wetland_backdrop(viewport);
    crate::ui::set_ui_clip(ui, Some(viewport));
    draw_campaign_evolution(campaign, view);
    draw_service_paths(campaign, view);
    let hovered = hovered_plot(view, mouse);
    let clicked_npc = draw_colony_art(ColonyArtContext {
        campaign,
        data,
        assets,
        visuals,
        explorer,
        view,
        mouse,
        interaction_enabled,
        operations_open,
    });
    crate::ui::set_ui_clip(ui, None);
    let prompt = draw_colony_interactions(ColonyInteractionContext {
        campaign,
        data,
        camera,
        explorer,
        view,
        mouse,
        hovered,
        clicked_npc,
        interaction_enabled,
        operations_open,
        suppress_map_release,
        actions,
    });
    if interaction_enabled && explorer.build_mode() && !explorer.is_talking() {
        draw_text(
            format!(
                "BUILD MODE // TAP A PLOT TWICE TO CONFIRM // {} MAT AVAILABLE",
                campaign.colony.resources.materials
            ),
            panel.x + 14.0,
            panel.bottom() - 160.0,
            16.0,
            Color::new(0.70, 0.92, 0.84, 1.0),
        );
    }
    prompt
}

fn draw_colony_art(context: ColonyArtContext<'_>) -> Option<String> {
    let ColonyArtContext {
        campaign,
        data,
        assets,
        visuals,
        explorer,
        view,
        mouse,
        interaction_enabled,
        operations_open,
    } = context;
    let interaction_mouse = if interaction_enabled {
        mouse
    } else {
        vec2(-1_000_000.0, -1_000_000.0)
    };
    let hovered = hovered_plot(view, interaction_mouse);
    let planning_site = hovered.filter(|position| {
        explorer.build_mode()
            && campaign.colony.building_at(*position).is_none()
            && campaign.colony.project_at(*position).is_none()
            && campaign
                .colony
                .validate_construction_site(*position)
                .is_ok()
    });
    for sum in 0..(COLONY_WIDTH + COLONY_HEIGHT - 1) {
        for y in 0..COLONY_HEIGHT {
            let position = [sum - y, y];
            if (0..COLONY_WIDTH).contains(&position[0]) && view.visible(position) {
                plot::draw_ground(
                    campaign,
                    assets,
                    visuals,
                    view,
                    position,
                    hovered == Some(position),
                    planning_site,
                );
            }
        }
    }
    let mut clicked_npc = None;
    for sum in 0..(COLONY_WIDTH + COLONY_HEIGHT - 1) {
        for y in 0..COLONY_HEIGHT {
            let x = sum - y;
            if !(0..COLONY_WIDTH).contains(&x) {
                continue;
            }
            if view.visible([x, y]) {
                plot::draw_contents(campaign, assets, visuals, view, [x, y], planning_site);
            }
        }
        clicked_npc = clicked_npc.or_else(|| {
            explorer.draw_depth(
                sum,
                crate::colony_exploration::ColonyDepthContext {
                    campaign,
                    data,
                    assets,
                    visuals,
                    view,
                    mouse: interaction_mouse,
                },
            )
        });
    }
    if interaction_enabled && !explorer.is_talking() && !operations_open {
        draw_first_hour_route(campaign, explorer, view);
    }
    crate::first_hour_consequences_ui::draw(campaign, view);
    draw_ending_manifestation(campaign, assets, visuals, view);
    clicked_npc
}

fn draw_colony_interactions(context: ColonyInteractionContext<'_>) -> Option<Rect> {
    let ColonyInteractionContext {
        campaign,
        data,
        camera,
        explorer,
        view,
        mouse,
        hovered,
        clicked_npc,
        interaction_enabled,
        operations_open,
        suppress_map_release,
        actions,
    } = context;
    if interaction_enabled {
        if let Some(npc_id) = clicked_npc.as_deref() {
            if crate::colony_exploration::npc_position(campaign, npc_id).is_some() {
                actions.push(UiAction::ApproachColonist(npc_id.to_owned()));
            }
        }
    }
    // The open drawer already is the Command Centre; walking away closes it.
    let exploring = interaction_enabled && !explorer.is_talking() && !explorer.build_mode();
    let prompt = (exploring && !operations_open)
        .then(|| explorer.interaction_target(campaign, data))
        .flatten()
        .and_then(|target| controls::draw_interaction_prompt(campaign, data, &target, view, mouse));
    let prompt_tapped = prompt.is_some_and(|rect| rect.contains(mouse));
    if interaction_enabled && !explorer.is_talking() && explorer.build_mode() {
        interaction::draw_hover_card(campaign, data, hovered, camera.pending_colony_plot());
        interaction::handle_plot_click(campaign, data, hovered, suppress_map_release, actions);
        controls::draw_build_controls(campaign, mouse, actions);
        controls::draw_build_exit(mouse, actions);
    } else if exploring
        && prompt_tapped
        && !suppress_map_release
        && is_mouse_button_released(MouseButton::Left)
    {
        actions.push(UiAction::InteractColony);
    } else if exploring
        && !suppress_map_release
        && clicked_npc.is_none()
        && is_mouse_button_released(MouseButton::Left)
    {
        if let Some(position) = hovered {
            actions.push(match campaign.colony.building_at(position) {
                Some(building) => UiAction::ApproachStation(building.id.clone()),
                None => UiAction::WalkColony(encode_world_position(
                    view.world_position(mouse, position),
                )),
            });
        }
    }
    if interaction_enabled {
        explorer.draw_dialogue(campaign, data, mouse, actions);
    }
    prompt
}

const WORLD_POSITION_SCALE: f32 = 1_000.0;

pub fn encode_world_position(position: Vec2) -> [i32; 2] {
    [
        (position.x * WORLD_POSITION_SCALE).round() as i32,
        (position.y * WORLD_POSITION_SCALE).round() as i32,
    ]
}

pub fn decode_world_position(encoded: [i32; 2]) -> Vec2 {
    vec2(
        encoded[0] as f32 / WORLD_POSITION_SCALE,
        encoded[1] as f32 / WORLD_POSITION_SCALE,
    )
}

pub fn zoom_controls_origin(panel: Rect) -> Vec2 {
    vec2(panel.right() - 104.0, panel.bottom() - 56.0)
}

/// The colony fills the screen; the Operations drawer takes the right edge.
pub fn panel_bounds(operations_open: bool) -> Rect {
    Rect::new(
        0.0,
        0.0,
        if operations_open {
            852.0
        } else {
            crate::ui::LOGICAL_WIDTH
        },
        crate::ui::LOGICAL_HEIGHT,
    )
}

/// No frame or control strip: the whole panel is walkable world.
pub fn viewport_bounds(panel: Rect) -> Rect {
    panel
}

pub fn draw_ending_manifestation(
    campaign: &CampaignState,
    assets: &AssetManager,
    visuals: &VisualCatalog,
    view: ColonyView,
) {
    if !campaign.strategy.campaign_complete {
        return;
    }
    match campaign.strategy.mirexis_path_id.as_str() {
        "human_redoubt" => {
            for position in [[1, 1], [5, 1], [1, 4], [5, 4]] {
                let center = view.plot_center(position);
                visuals.draw_atlas_cell(
                    assets,
                    &visuals.colony,
                    plot::building_index(BuildingKind::Barricade),
                    Rect::new(center.x - 44.0, center.y - 64.0, 88.0, 88.0),
                    Color::new(0.78, 0.92, 1.0, 0.96),
                );
            }
        }
        "living_commonwealth" => {
            for position in [[1, 1], [5, 1], [1, 4], [5, 4]] {
                let center = view.plot_center(position);
                visuals.draw_atlas_cell(
                    assets,
                    &visuals.colony,
                    plot::building_index(BuildingKind::Hydroponics),
                    Rect::new(center.x - 46.0, center.y - 68.0, 92.0, 92.0),
                    Color::new(0.65, 1.0, 0.52, 0.94),
                );
                draw_line(
                    392.0,
                    294.0,
                    center.x,
                    center.y,
                    4.0,
                    Color::new(0.52, 0.94, 0.32, 0.48),
                );
            }
        }
        "open_threshold" => {
            let center = vec2(690.0, 244.0);
            for radius in [74.0, 58.0, 40.0] {
                draw_poly_lines(
                    center.x,
                    center.y,
                    4,
                    radius,
                    45.0,
                    4.0,
                    Color::new(0.72, 0.48, 1.0, 0.84),
                );
            }
            visuals.draw_atlas_cell(
                assets,
                &visuals.colony,
                plot::building_index(BuildingKind::GeneLab),
                Rect::new(center.x - 58.0, center.y - 76.0, 116.0, 116.0),
                Color::new(0.76, 0.58, 1.0, 0.88),
            );
        }
        _ => {}
    }
}

pub fn draw_campaign_evolution(campaign: &CampaignState, view: ColonyView) {
    let accent = if campaign.strategy.campaign_complete {
        match campaign.strategy.mirexis_path_id.as_str() {
            "human_redoubt" => Color::new(0.35, 0.72, 0.92, 0.54),
            "living_commonwealth" => Color::new(0.58, 0.95, 0.30, 0.54),
            "open_threshold" => Color::new(0.72, 0.48, 1.0, 0.54),
            _ => Color::new(0.34, 0.86, 0.68, 0.48),
        }
    } else if campaign.strategy.escalation_complete {
        Color::new(0.96, 0.50, 0.24, 0.42)
    } else if campaign.strategy.adaptation_complete {
        Color::new(0.64, 0.88, 0.34, 0.40)
    } else if campaign.strategy.contact_complete {
        Color::new(0.38, 0.68, 0.96, 0.38)
    } else {
        return;
    };
    let anchor = view.plot_center([11, 3]);
    for ring in 0..4 {
        draw_poly_lines(
            anchor.x,
            anchor.y,
            match campaign.strategy.mirexis_path_id.as_str() {
                "living_commonwealth" => 7,
                "open_threshold" => 4,
                _ => 6,
            },
            34.0 + ring as f32 * 14.0,
            45.0,
            2.0,
            Color::new(accent.r, accent.g, accent.b, accent.a / (ring as f32 + 1.0)),
        );
    }
    draw_line(
        anchor.x,
        anchor.y - 64.0,
        anchor.x,
        anchor.y + 64.0,
        2.0,
        accent,
    );
}

pub fn hovered_plot(view: ColonyView, mouse: Vec2) -> Option<[i32; 2]> {
    if !view.viewport.contains(mouse) {
        return None;
    }
    let mut hovered = None;
    for y in 0..COLONY_HEIGHT {
        for x in 0..COLONY_WIDTH {
            let c = view.plot_center([x, y]);
            let dx = (mouse.x - c.x).abs() / view.half_width;
            let dy = (mouse.y - c.y).abs() / view.half_height;
            if dx + dy <= 1.0 {
                hovered = Some([x, y]);
            }
        }
    }
    hovered
}

pub fn draw_wetland_backdrop(panel: Rect) {
    let field = Rect::new(
        panel.x + 14.0,
        panel.y + 48.0,
        panel.w - 28.0,
        panel.h - 98.0,
    );
    draw_rectangle(
        field.x,
        field.y,
        field.w,
        field.h,
        Color::new(0.018, 0.040, 0.045, 1.0),
    );
    for index in 0..18 {
        let x = field.x + ((index * 83) % 760) as f32;
        let y = field.y + ((index * 47) % 430) as f32;
        draw_line(
            x,
            y,
            x + 13.0,
            y - 18.0,
            2.0,
            Color::new(0.12, 0.28, 0.24, 0.45),
        );
        draw_circle(x + 7.0, y + 3.0, 2.0, Color::new(0.17, 0.42, 0.35, 0.55));
    }
    draw_circle(690.0, 226.0, 70.0, Color::new(0.04, 0.14, 0.15, 0.35));
    draw_circle_lines(690.0, 226.0, 70.0, 2.0, Color::new(0.13, 0.34, 0.34, 0.4));
}

pub fn draw_service_paths(campaign: &CampaignState, view: ColonyView) {
    let hub = view.plot_center(SETTLEMENT_CENTER);
    for building in &campaign.colony.buildings {
        if building.position == SETTLEMENT_CENTER {
            continue;
        }
        let target = view.plot_center(building.position);
        draw_line(
            hub.x,
            hub.y + 9.0,
            target.x,
            target.y + 9.0,
            10.0,
            Color::new(0.13, 0.19, 0.18, 0.90),
        );
        draw_line(
            hub.x,
            hub.y + 8.0,
            target.x,
            target.y + 8.0,
            2.0,
            Color::new(0.34, 0.42, 0.36, 0.52),
        );
    }
}

pub fn first_hour_destination(campaign: &CampaignState) -> Option<Vec2> {
    campaign
        .first_hour
        .colony_guidance_target()
        .and_then(|id| crate::colony_exploration::npc_position(campaign, id))
        .or_else(|| {
            campaign
                .first_hour
                .operations_guidance()
                .then(|| crate::colony_exploration::grid_vec(SETTLEMENT_CENTER))
        })
}

pub fn draw_first_hour_route(
    campaign: &CampaignState,
    explorer: &crate::colony_exploration::ColonyExplorer,
    view: ColonyView,
) {
    let Some(destination) = first_hour_destination(campaign) else {
        return;
    };
    if campaign.first_hour.operations_guidance()
        && crate::colony_stations::nearest_station(&campaign.colony, explorer.position())
            .is_some_and(|building| building.position == SETTLEMENT_CENTER)
    {
        // Already at the Command Centre: the USE prompt takes over.
        return;
    }
    let start = view.world_center(explorer.position());
    let end = view.world_center(destination);
    let direction = (end - start).normalize_or_zero();
    if direction.length_squared() < 0.01 {
        return;
    }
    let route_start = start + direction * 20.0;
    let route_end = end - direction * 22.0;
    let route_length = route_start.distance(route_end);
    let dash = 11.0;
    let gap = 8.0;
    let mut distance = 0.0;
    while distance < route_length {
        let from = route_start + direction * distance;
        let to = route_start + direction * (distance + dash).min(route_length);
        draw_line(
            from.x,
            from.y,
            to.x,
            to.y,
            3.0,
            Color::new(0.95, 0.78, 0.30, 0.72),
        );
        distance += dash + gap;
    }
    let normal = vec2(-direction.y, direction.x);
    let arrow_base = end - direction * 14.0;
    draw_line(
        end.x,
        end.y,
        arrow_base.x + normal.x * 8.0,
        arrow_base.y + normal.y * 8.0,
        3.0,
        Color::new(0.95, 0.78, 0.30, 0.92),
    );
    draw_line(
        end.x,
        end.y,
        arrow_base.x - normal.x * 8.0,
        arrow_base.y - normal.y * 8.0,
        3.0,
        Color::new(0.95, 0.78, 0.30, 0.92),
    );
}
