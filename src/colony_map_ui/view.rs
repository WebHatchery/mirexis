//! Colony projection, follow-camera targets, plot bounds, and camera-edge art insets.

use super::{COLONY_HALF_HEIGHT, COLONY_HALF_WIDTH};
use crate::grid_ui::{CameraInsets, WorldCamera};
use macroquad::prelude::{vec2, Rect, Vec2};

/// Terraced settlement height: the hub sits two steps up, the marsh edges dip.
pub fn plot_elevation(position: [i32; 2]) -> i8 {
    let distance = (position[0] - 10).abs() + (position[1] - 10).abs();
    if distance <= 4 {
        2
    } else if distance <= 8 {
        1
    } else if (position[0] <= 4 && position[1] >= 12) || (position[0] >= 16 && position[1] <= 7) {
        -1
    } else {
        0
    }
}

/// Unzoomed camera target that puts a walker's feet at the viewport centre,
/// matching `ColonyView::world_center` including terrace height.
pub fn follow_target(position: Vec2) -> Vec2 {
    let elevation = plot_elevation([position.x.round() as i32, position.y.round() as i32]) as f32;
    vec2(
        (position.x - position.y) * COLONY_HALF_WIDTH,
        (position.x + position.y) * COLONY_HALF_HEIGHT - elevation * COLONY_HALF_HEIGHT * 0.62,
    )
}

#[derive(Clone, Copy)]
pub struct ColonyView {
    pub viewport: Rect,
    origin: Vec2,
    pub half_width: f32,
    pub half_height: f32,
    pub zoom: f32,
}

impl ColonyView {
    pub fn new(viewport: Rect, camera: &WorldCamera) -> Self {
        Self {
            viewport,
            origin: camera.projected_to_screen(viewport, Vec2::ZERO),
            half_width: COLONY_HALF_WIDTH * camera.zoom,
            half_height: COLONY_HALF_HEIGHT * camera.zoom,
            zoom: camera.zoom,
        }
    }

    pub fn plot_center(self, position: [i32; 2]) -> Vec2 {
        let elevation = self.elevation(position) as f32;
        vec2(
            self.origin.x + (position[0] - position[1]) as f32 * self.half_width,
            self.origin.y + (position[0] + position[1]) as f32 * self.half_height
                - elevation * self.elevation_step(),
        )
    }

    pub fn world_center(self, position: Vec2) -> Vec2 {
        let elevation =
            self.elevation([position.x.round() as i32, position.y.round() as i32]) as f32;
        vec2(
            self.origin.x + (position.x - position.y) * self.half_width,
            self.origin.y + (position.x + position.y) * self.half_height
                - elevation * self.elevation_step(),
        )
    }

    pub fn world_position(self, screen: Vec2, elevation_plot: [i32; 2]) -> Vec2 {
        let horizontal = (screen.x - self.origin.x) / self.half_width;
        let elevation = self.elevation(elevation_plot) as f32 * self.elevation_step();
        let vertical = (screen.y - self.origin.y + elevation) / self.half_height;
        vec2((horizontal + vertical) * 0.5, (vertical - horizontal) * 0.5)
    }

    pub fn elevation(self, position: [i32; 2]) -> i8 {
        plot_elevation(position)
    }

    pub fn elevation_step(self) -> f32 {
        (self.half_height * 0.62).max(6.0)
    }

    pub fn cliff_drop(self, position: [i32; 2], neighbor: [i32; 2]) -> u8 {
        if neighbor[0] < 0
            || neighbor[1] < 0
            || neighbor[0] >= crate::colony::COLONY_WIDTH
            || neighbor[1] >= crate::colony::COLONY_HEIGHT
        {
            return 0;
        }
        self.elevation(position)
            .saturating_sub(self.elevation(neighbor))
            .max(0) as u8
    }

    pub fn plot_render_bounds(self, position: [i32; 2]) -> Rect {
        let center = self.plot_center(position);
        let horizontal = self.half_width.max(35.0 * self.zoom).max(36.0);
        let above = self.half_height.max(52.0 * self.zoom).max(61.0);
        let below = (self.half_height + 7.0).max(18.0 * self.zoom);
        Rect::new(
            center.x - horizontal,
            center.y - above,
            horizontal * 2.0,
            above + below,
        )
    }

    pub fn visible(self, position: [i32; 2]) -> bool {
        let bounds = self.plot_render_bounds(position);
        bounds.right() >= self.viewport.x
            && bounds.x <= self.viewport.right()
            && bounds.bottom() >= self.viewport.y
            && bounds.y <= self.viewport.bottom()
    }

    pub fn camera_insets(zoom: f32) -> CameraInsets {
        let half_width = COLONY_HALF_WIDTH * zoom;
        let half_height = COLONY_HALF_HEIGHT * zoom;
        let horizontal = half_width.max(35.0 * zoom).max(36.0);
        let above = half_height.max(52.0 * zoom).max(61.0);
        let below = (half_height + 7.0).max(18.0 * zoom);
        CameraInsets {
            left: horizontal - half_width,
            top: above - half_height,
            right: horizontal - half_width,
            bottom: below - half_height,
        }
    }
}
