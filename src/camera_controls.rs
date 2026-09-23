//! Visible camera controls for colony exploration and tactical recovery.

use macroquad::prelude::{is_mouse_button_released, MouseButton, Rect, Vec2};

pub const CONTROL_WIDTH: f32 = 38.0;
pub const CONTROL_HEIGHT: f32 = 28.0;

pub fn zoom_factor(mouse: Vec2, origin: Vec2, allow_activation: bool) -> Option<f32> {
    if !allow_activation || !is_mouse_button_released(MouseButton::Left) {
        return None;
    }
    if Rect::new(origin.x, origin.y, CONTROL_WIDTH, CONTROL_HEIGHT).contains(mouse) {
        Some(1.0 / 1.25)
    } else if Rect::new(origin.x + 42.0, origin.y, CONTROL_WIDTH, CONTROL_HEIGHT).contains(mouse) {
        Some(1.25)
    } else {
        None
    }
}

/// Kept below first-hour guidance and away from command and forecast panels.
pub fn tactical_bounds() -> Rect {
    Rect::new(24.0, 184.0, 280.0, 56.0)
}

pub fn draw_tactical(
    mouse: Vec2,
    interactive: bool,
    has_selection: bool,
    actions: &mut Vec<crate::ui::UiAction>,
) {
    let bounds = tactical_bounds();
    for (offset, label, action) in [
        (0.0, "-", crate::ui::UiAction::ZoomTactical(false)),
        (64.0, "+", crate::ui::UiAction::ZoomTactical(true)),
    ] {
        if crate::ui_widgets::readable_button(
            Rect::new(bounds.x + offset, bounds.y, 56.0, bounds.h),
            label,
            interactive,
            mouse,
        ) {
            actions.push(action);
        }
    }
    if crate::ui_widgets::readable_button(
        Rect::new(bounds.x + 128.0, bounds.y, 152.0, bounds.h),
        "FOCUS UNIT",
        interactive && has_selection,
        mouse,
    ) {
        actions.push(crate::ui::UiAction::RecenterTactical);
    }
}
