//! Three-quarter tactical projection shared by rendering and inverse hit testing.

use macroquad::prelude::{
    is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released, mouse_wheel, vec2,
    MouseButton, Rect, Vec2,
};
use macroquad_toolkit::camera::{CameraBounds, CameraBoundsPolicy, CameraTransform};
use macroquad_toolkit::grid::TilePos;

pub const TACTICAL_HALF_WIDTH: f32 = 24.0;
pub const TACTICAL_HALF_HEIGHT: f32 = 12.0;
pub const TERRAIN_ART_SCALE: f32 = 1.06;
pub const TERRAIN_ART_PIVOT: [f32; 2] = [0.50, 0.58];
pub const STRUCTURE_ART_SCALE: f32 = 1.10;
pub const STRUCTURE_ART_PIVOT: [f32; 2] = [0.50, 0.68];
pub const CANOPY_ART_SCALE: f32 = 1.15;
pub const CANOPY_ART_PIVOT: [f32; 2] = [0.50, 0.65];
// Terrain and concept atlases are authored as square cells. Preserve that
// source aspect so their isometric diamonds are not stretched vertically.
pub const TERRAIN_ART_ASPECT: f32 = 1.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct CameraInsets {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct WorldCamera {
    pub center: Vec2,
    pub zoom: f32,
    drag_anchor: Option<Vec2>,
    primary_drag_start: Option<Vec2>,
    primary_drag_anchor: Option<Vec2>,
    primary_dragged: bool,
    primary_release_pending: bool,
    pending_colony_plot: Option<[i32; 2]>,
    tracked_tile: Option<TilePos>,
    glide: Glide,
}

/// Pending eased camera motion; direct drags stay 1:1 and cancel it.
#[derive(Debug, Clone, Copy, Default)]
struct Glide {
    center: Option<Vec2>,
    zoom: Option<f32>,
    /// Screen point held fixed while the zoom eases (cursor or viewport centre).
    zoom_anchor: Vec2,
}

const ZOOM_RANGE: (f32, f32) = (0.65, 1.85);
const GLIDE_RATE: f32 = 14.0;

impl WorldCamera {
    pub fn transform(&self) -> Option<CameraTransform> {
        CameraTransform::new(self.center, self.zoom).ok()
    }

    pub fn projected_to_screen(&self, viewport: Rect, projected: Vec2) -> Vec2 {
        self.transform()
            .and_then(|transform| transform.world_to_screen(viewport, projected))
            .unwrap_or_else(|| viewport.center())
    }

    pub fn tactical_start(tile: TilePos) -> Self {
        Self {
            center: projected_tile(tile, TACTICAL_HALF_WIDTH, TACTICAL_HALF_HEIGHT),
            zoom: 1.0,
            drag_anchor: None,
            primary_drag_start: None,
            primary_drag_anchor: None,
            primary_dragged: false,
            primary_release_pending: false,
            pending_colony_plot: None,
            tracked_tile: Some(tile),
            glide: Glide::default(),
        }
    }

    pub fn tactical_view(center_tile: TilePos, tracked_tile: TilePos, zoom: f32) -> Self {
        Self {
            center: projected_tile(center_tile, TACTICAL_HALF_WIDTH, TACTICAL_HALF_HEIGHT),
            zoom: zoom.clamp(0.65, 1.85),
            drag_anchor: None,
            primary_drag_start: None,
            primary_drag_anchor: None,
            primary_dragged: false,
            primary_release_pending: false,
            pending_colony_plot: None,
            tracked_tile: Some(tracked_tile),
            glide: Glide::default(),
        }
    }

    pub fn colony_start(position: [i32; 2]) -> Self {
        Self {
            center: projected_tile(
                TilePos::new(position[0], position[1]),
                crate::colony_map_ui::COLONY_HALF_WIDTH,
                crate::colony_map_ui::COLONY_HALF_HEIGHT,
            ),
            zoom: 1.0,
            drag_anchor: None,
            primary_drag_start: None,
            primary_drag_anchor: None,
            primary_dragged: false,
            primary_release_pending: false,
            pending_colony_plot: None,
            tracked_tile: None,
            glide: Glide::default(),
        }
    }

    /// Close third-person framing centred on an already-projected colony target.
    pub fn colony_follow(target: Vec2, zoom: f32) -> Self {
        Self {
            center: target,
            zoom,
            ..Self::colony_start([0, 0])
        }
    }

    /// Eases the camera toward a projected target and zoom; `blend` is 0..=1.
    pub fn ease_toward(&mut self, target: Vec2, zoom: f32, blend: f32) {
        self.center = self.center.lerp(target, blend);
        self.zoom += (zoom - self.zoom) * blend;
    }

    pub fn update(&mut self, viewport: Rect, mouse: Vec2) -> bool {
        let inside = viewport.contains(mouse);
        let dragging = inside
            && (is_mouse_button_down(MouseButton::Middle)
                || is_mouse_button_down(MouseButton::Right));
        if dragging {
            self.glide.center = None;
            if let Some(previous) = self.drag_anchor {
                self.pan_screen(mouse - previous);
            }
            self.drag_anchor = Some(mouse);
        } else {
            self.drag_anchor = None;
        }

        let primary_down = is_mouse_button_down(MouseButton::Left);
        let primary_pressed = is_mouse_button_pressed(MouseButton::Left);
        self.begin_primary_press(inside, primary_pressed);
        let track_primary = primary_tracking(
            self.primary_drag_start.is_some(),
            inside,
            primary_pressed,
            primary_down,
        );
        let suppress_primary_click = self.update_primary_drag(
            track_primary && !dragging,
            is_mouse_button_released(MouseButton::Left),
            mouse,
        );

        let wheel = mouse_wheel().1;
        if inside && wheel.abs() > f32::EPSILON {
            self.glide_zoom_at(mouse, 1.13_f32.powf(wheel));
        }
        suppress_primary_click
    }

    pub fn primary_gesture_active(&self) -> bool {
        self.primary_drag_start.is_some()
    }

    pub fn guard_next_primary_release(&mut self) {
        self.primary_release_pending = true;
    }

    pub fn pending_colony_plot(&self) -> Option<[i32; 2]> {
        self.pending_colony_plot
    }

    pub fn confirm_colony_plot(&mut self, position: [i32; 2]) -> bool {
        if self.pending_colony_plot == Some(position) {
            self.pending_colony_plot = None;
            true
        } else {
            self.pending_colony_plot = Some(position);
            false
        }
    }

    pub fn clear_pending_colony_plot(&mut self) {
        self.pending_colony_plot = None;
    }

    pub fn clear_pointer_interaction(&mut self) {
        self.drag_anchor = None;
        self.primary_drag_start = None;
        self.primary_drag_anchor = None;
        self.primary_dragged = false;
        self.primary_release_pending = false;
        self.pending_colony_plot = None;
    }

    /// Eases the camera centre toward a projected point.
    pub fn glide_to(&mut self, projected: Vec2) {
        self.glide.center = Some(projected);
    }

    /// Eases zoom by `factor`, keeping `anchor` (a screen point) fixed.
    /// Repeated calls accumulate onto the pending target.
    pub fn glide_zoom_at(&mut self, anchor: Vec2, factor: f32) {
        let base = self.glide.zoom.unwrap_or(self.zoom);
        self.glide.zoom = Some((base * factor).clamp(ZOOM_RANGE.0, ZOOM_RANGE.1));
        self.glide.zoom_anchor = anchor;
    }

    pub fn glide_zoom_center(&mut self, viewport: Rect, factor: f32) {
        self.glide_zoom_at(viewport.center(), factor);
    }

    /// Advances any pending glide by a frame-rate independent step.
    pub fn step_glide(&mut self, viewport: Rect, dt: f32) {
        let blend = 1.0 - (-dt.max(0.0) * GLIDE_RATE).exp();
        if let Some(target) = self.glide.center {
            if (target - self.center).length() < 0.5 {
                self.center = target;
                self.glide.center = None;
            } else {
                self.center = self.center.lerp(target, blend);
            }
        }
        if let Some(target) = self.glide.zoom {
            let next = if (target - self.zoom).abs() < 0.002 {
                self.glide.zoom = None;
                target
            } else {
                self.zoom + (target - self.zoom) * blend
            };
            if self.zoom > f32::EPSILON {
                self.zoom_at(viewport, self.glide.zoom_anchor, next / self.zoom);
            }
        }
    }

    pub fn begin_primary_press(&mut self, inside: bool, pressed: bool) {
        if inside && pressed {
            self.primary_release_pending = false;
        }
    }

    pub fn update_primary_drag(&mut self, down: bool, released: bool, mouse: Vec2) -> bool {
        if down {
            let start = *self.primary_drag_start.get_or_insert(mouse);
            let previous = *self.primary_drag_anchor.get_or_insert(mouse);
            if self.primary_dragged {
                self.glide.center = None;
                self.pan_screen(mouse - previous);
            } else if (mouse - start).length() >= 7.0 {
                self.glide.center = None;
                self.pan_screen(mouse - start);
                self.primary_dragged = true;
                self.primary_release_pending = true;
            }
            self.primary_drag_anchor = Some(mouse);
            return false;
        }

        let release_delta = self.primary_drag_start.map(|start| mouse - start);
        let crossed_threshold_on_release = released
            && !self.primary_dragged
            && release_delta.is_some_and(|delta| delta.length() >= 7.0);
        if crossed_threshold_on_release {
            self.pan_screen(release_delta.expect("threshold requires a drag origin"));
            self.primary_release_pending = true;
        }
        let suppress = released && self.primary_release_pending;
        self.primary_drag_start = None;
        self.primary_drag_anchor = None;
        self.primary_dragged = false;
        if released {
            self.primary_release_pending = false;
        }
        suppress
    }

    pub fn pan_screen(&mut self, delta: Vec2) {
        if let Some(mut transform) = self.transform() {
            if transform.pan_screen(delta) {
                self.center = transform.target();
            }
        }
    }

    pub fn zoom_center(&mut self, viewport: Rect, factor: f32) {
        self.zoom_at(viewport, viewport.center(), factor);
    }

    pub fn zoom_at(&mut self, viewport: Rect, cursor: Vec2, factor: f32) {
        if let Some(mut transform) = self.transform() {
            if transform.zoom_at(viewport, cursor, factor, ZOOM_RANGE) {
                self.center = transform.target();
                self.zoom = transform.zoom();
            }
        }
    }

    pub fn reveal_changed_tactical_selection(&mut self, tile: TilePos, viewport: Rect) {
        if self.tracked_tile == Some(tile) {
            return;
        }
        self.tracked_tile = Some(tile);
        let projected = projected_tile(tile, TACTICAL_HALF_WIDTH, TACTICAL_HALF_HEIGHT);
        let screen = self.projected_to_screen(viewport, projected);
        let safe = Rect::new(
            viewport.x + 96.0,
            viewport.y + 76.0,
            (viewport.w - 192.0).max(1.0),
            (viewport.h - 152.0).max(1.0),
        );
        if !safe.contains(screen) {
            self.glide_to(projected);
        }
    }
    pub fn clamp_isometric(
        &mut self,
        width: usize,
        height: usize,
        half_width: f32,
        half_height: f32,
        viewport: Rect,
    ) {
        self.clamp_isometric_with_insets(
            width,
            height,
            half_width,
            half_height,
            viewport,
            CameraInsets::default(),
        );
    }

    pub fn clamp_isometric_with_insets(
        &mut self,
        width: usize,
        height: usize,
        half_width: f32,
        half_height: f32,
        viewport: Rect,
        insets: CameraInsets,
    ) {
        let mut min = vec2(
            -(height.saturating_sub(1) as f32) * half_width - half_width,
            -half_height,
        );
        let mut max = vec2(
            width.saturating_sub(1) as f32 * half_width + half_width,
            (width.saturating_add(height).saturating_sub(2) as f32) * half_height + half_height,
        );
        min.x -= insets.left / self.zoom;
        min.y -= insets.top / self.zoom;
        max.x += insets.right / self.zoom;
        max.y += insets.bottom / self.zoom;
        let visible_half = viewport.size() * 0.5 / self.zoom;
        let middle = (min + max) * 0.5;
        let bounds = CameraBounds {
            min: (min + visible_half).min(middle),
            max: (max - visible_half).max(middle),
        };
        if let Some(mut transform) = self.transform() {
            if transform.constrain(viewport, bounds, CameraBoundsPolicy::TargetInside) {
                self.center = transform.target();
                // A glide aimed past the map edge would stall here forever.
                self.glide.center = None;
            }
        }
    }
}

pub fn primary_tracking(active: bool, inside: bool, pressed: bool, down: bool) -> bool {
    down && (active || (inside && pressed))
}

pub fn projected_tile(tile: TilePos, half_width: f32, half_height: f32) -> Vec2 {
    vec2(
        (tile.x - tile.y) as f32 * half_width,
        (tile.x + tile.y) as f32 * half_height,
    )
}

#[derive(Debug, Clone, Copy)]
pub struct GridView {
    pub origin: Vec2,
    pub half_width: f32,
    pub half_height: f32,
    elevation_step: f32,
    width: usize,
    height: usize,
}

impl GridView {
    pub fn new(width: usize, height: usize, rect: Rect) -> Self {
        Self::with_camera(
            width,
            height,
            rect,
            &WorldCamera::tactical_start(TilePos::new(
                width.saturating_sub(1) as i32 / 2,
                height.saturating_sub(1) as i32 / 2,
            )),
        )
    }

    pub fn with_camera(width: usize, height: usize, rect: Rect, camera: &WorldCamera) -> Self {
        let half_width = TACTICAL_HALF_WIDTH * camera.zoom;
        let half_height = TACTICAL_HALF_HEIGHT * camera.zoom;
        let elevation_step = (half_height * 0.82).max(8.0);
        Self {
            origin: camera.projected_to_screen(rect, Vec2::ZERO),
            half_width,
            half_height,
            elevation_step,
            width,
            height,
        }
    }

    pub fn tile_center(self, tile: TilePos) -> Vec2 {
        let elevation = self.elevation(tile) as f32;
        vec2(
            self.origin.x + (tile.x - tile.y) as f32 * self.half_width,
            self.origin.y + (tile.x + tile.y) as f32 * self.half_height
                - elevation * self.elevation_step,
        )
    }

    pub fn ground_anchor(self, tile: TilePos) -> Vec2 {
        self.tile_center(tile)
    }

    pub fn art_bounds(self, tile: TilePos, scale: f32, pivot: [f32; 2]) -> Rect {
        let anchor = self.ground_anchor(tile);
        let width = self.half_width * 2.0 * scale;
        let height = width * TERRAIN_ART_ASPECT;
        Rect::new(
            anchor.x - width * pivot[0],
            anchor.y - height * pivot[1],
            width,
            height,
        )
    }

    pub fn tile_rect(self, tile: TilePos) -> Rect {
        let center = self.tile_center(tile);
        Rect::new(
            center.x - self.half_width,
            center.y - self.half_height,
            self.half_width * 2.0,
            self.half_height * 2.0,
        )
    }

    pub fn diamond(self, tile: TilePos) -> [Vec2; 4] {
        let center = self.tile_center(tile);
        [
            vec2(center.x, center.y - self.half_height),
            vec2(center.x + self.half_width, center.y),
            vec2(center.x, center.y + self.half_height),
            vec2(center.x - self.half_width, center.y),
        ]
    }

    pub fn elevation(self, tile: TilePos) -> i8 {
        if inside_region(tile, 12, 19, 3, 2) || inside_region(tile, 29, 17, 3, 3) {
            2
        } else if inside_region(tile, 12, 19, 6, 5) || inside_region(tile, 29, 17, 6, 5) {
            1
        } else if inside_region(tile, 20, 29, 7, 5) || inside_region(tile, 7, 31, 4, 4) {
            -1
        } else {
            0
        }
    }

    pub fn elevation_step(self) -> f32 {
        self.elevation_step
    }

    pub fn cliff_drop(self, tile: TilePos, neighbor: TilePos) -> u8 {
        if neighbor.x < 0
            || neighbor.y < 0
            || neighbor.x >= self.width as i32
            || neighbor.y >= self.height as i32
        {
            return 0;
        }
        self.elevation(tile)
            .saturating_sub(self.elevation(neighbor))
            .max(0) as u8
    }

    pub fn is_visible(self, tile: TilePos, viewport: Rect, margin: f32) -> bool {
        let rect = self.tile_rect(tile);
        rect.right() >= viewport.x - margin
            && rect.x <= viewport.right() + margin
            && rect.bottom() >= viewport.y - margin
            && rect.y <= viewport.bottom() + margin
    }

    pub fn terrain_is_visible(self, tile: TilePos, viewport: Rect, margin: f32) -> bool {
        let bounds = self.art_bounds(tile, STRUCTURE_ART_SCALE, STRUCTURE_ART_PIVOT);
        bounds.right() >= viewport.x - margin
            && bounds.x <= viewport.right() + margin
            && bounds.bottom() >= viewport.y - margin
            && bounds.y <= viewport.bottom() + margin
    }

    pub fn tile_at(self, point: Vec2) -> Option<TilePos> {
        let mut best = None;
        let mut best_depth = f32::NEG_INFINITY;
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let tile = TilePos::new(x, y);
                let center = self.tile_center(tile);
                let normalized = (point.x - center.x).abs() / self.half_width
                    + (point.y - center.y).abs() / self.half_height;
                if normalized <= 1.0 {
                    let depth = (x + y) as f32 + self.elevation(tile) as f32 * 0.1;
                    if depth >= best_depth {
                        best = Some(tile);
                        best_depth = depth;
                    }
                }
            }
        }
        best
    }
}

pub fn inside_region(tile: TilePos, cx: i32, cy: i32, rx: i32, ry: i32) -> bool {
    let dx = tile.x - cx;
    let dy = tile.y - cy;
    dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry
}
