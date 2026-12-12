//! Options overlay shared by title, city, and tactical screens: the game's
//! own readability preference. Volume and display are on the shared toolkit
//! settings page.

use crate::audio::Preferences;
use crate::ui::UiAction;
use crate::ui_widgets::button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, draw_surface, SurfaceStyle, TextStyle};

pub fn draw_modal(settings: Preferences, open: bool, mouse: Vec2, actions: &mut Vec<UiAction>) {
    if !open {
        return;
    }
    actions.clear();
    draw_rectangle(0.0, 0.0, 1280.0, 720.0, Color::new(0.01, 0.02, 0.025, 0.86));
    let panel = Rect::new(390.0, 216.0, 500.0, 264.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.04, 0.07, 0.075, 0.99))
            .with_border(2.0, Color::new(0.34, 0.86, 0.68, 1.0)),
    );
    text("ACCESSIBILITY", 432.0, 274.0, 28.0, dark::TEXT_BRIGHT);

    text("READABILITY", 432.0, 316.0, 17.0, dark::ACCENT);
    if button(
        Rect::new(432.0, 330.0, 386.0, 42.0),
        if settings.reduced_motion {
            "REDUCED MOTION: ON"
        } else {
            "REDUCED MOTION: OFF"
        },
        true,
        mouse,
    ) {
        actions.push(UiAction::ToggleReducedMotion);
    }

    if button(
        Rect::new(432.0, 404.0, 386.0, 42.0),
        "BACK TO SETTINGS",
        true,
        mouse,
    ) {
        actions.push(UiAction::ToggleSettings);
    }
}

pub fn text(value: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text_ex(value, x, y, TextStyle::new(size, color).params());
}
