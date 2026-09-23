//! Quiet, touch-visible access to save and application utilities.

use crate::ui::UiAction;
use crate::ui_widgets::readable_button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, draw_surface, SurfaceStyle, TextStyle};

pub fn draw_modal(
    open: bool,
    tactical: bool,
    save_exists: bool,
    delete_armed: bool,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    if !open {
        return;
    }
    actions.clear();
    draw_rectangle(0.0, 0.0, 1280.0, 720.0, Color::new(0.01, 0.02, 0.025, 0.84));
    let panel = Rect::new(430.0, 126.0, 420.0, 472.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.04, 0.07, 0.075, 0.99))
            .with_border(2.0, Color::new(0.34, 0.86, 0.68, 1.0)),
    );
    draw_text_ex(
        if tactical {
            "FIELD UTILITIES"
        } else {
            "COLONY UTILITIES"
        },
        466.0,
        174.0,
        TextStyle::new(25.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_ex(
        if tactical {
            "Return to the field when ready."
        } else {
            "Return to the colony when ready."
        },
        466.0,
        199.0,
        TextStyle::new(17.0, dark::TEXT).params(),
    );
    for (index, (label, enabled, action)) in [
        ("SAVE", true, UiAction::Save),
        ("LOAD", save_exists, UiAction::Load),
        ("AUDIO & READABILITY", true, UiAction::ToggleSettings),
        ("RETURN TO TITLE", true, UiAction::ReturnToTitle),
        (
            if delete_armed {
                "CONFIRM DELETE SAVE"
            } else {
                "DELETE SAVE"
            },
            save_exists,
            UiAction::DeleteSave,
        ),
        ("RETURN TO GAME", true, UiAction::ToggleUtilities),
    ]
    .into_iter()
    .enumerate()
    {
        if readable_button(
            Rect::new(466.0, 216.0 + index as f32 * 56.0, 348.0, 44.0),
            label,
            enabled,
            mouse,
        ) {
            actions.push(action);
        }
    }
}
