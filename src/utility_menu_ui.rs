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
    let panel = Rect::new(430.0, 136.0, 420.0, 448.0);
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
        182.0,
        TextStyle::new(25.0, dark::TEXT_BRIGHT).params(),
    );
    draw_save_management(save_exists, delete_armed, mouse, actions);
    for (index, (label, action)) in [
        ("AUDIO & READABILITY", UiAction::ToggleSettings),
        ("RETURN TO TITLE", UiAction::ReturnToTitle),
        ("RETURN TO GAME", UiAction::ToggleUtilities),
    ]
    .into_iter()
    .enumerate()
    {
        if readable_button(
            Rect::new(466.0, 400.0 + index as f32 * 56.0, 348.0, 44.0),
            label,
            true,
            mouse,
        ) {
            actions.push(action);
        }
    }
}

/// Save, load, and deletion grouped together; deletion confirms in place.
fn draw_save_management(
    save_exists: bool,
    delete_armed: bool,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_text_ex(
        "SAVE MANAGEMENT",
        466.0,
        222.0,
        TextStyle::new(15.0, dark::ACCENT).params(),
    );
    if readable_button(Rect::new(466.0, 236.0, 168.0, 44.0), "SAVE", true, mouse) {
        actions.push(UiAction::Save);
    }
    if readable_button(
        Rect::new(646.0, 236.0, 168.0, 44.0),
        "LOAD",
        save_exists,
        mouse,
    ) {
        actions.push(UiAction::Load);
    }
    if !delete_armed {
        if readable_button(
            Rect::new(466.0, 292.0, 348.0, 44.0),
            "DELETE SAVE",
            save_exists,
            mouse,
        ) {
            actions.push(UiAction::DeleteSave);
        }
        return;
    }
    draw_text_ex(
        "Delete the campaign save permanently?",
        466.0,
        308.0,
        TextStyle::new(16.0, dark::NEGATIVE).params(),
    );
    if readable_button(
        Rect::new(466.0, 320.0, 168.0, 44.0),
        "CONFIRM DELETE",
        save_exists,
        mouse,
    ) {
        actions.push(UiAction::DeleteSave);
    }
    if readable_button(
        Rect::new(646.0, 320.0, 168.0, 44.0),
        "KEEP SAVE",
        true,
        mouse,
    ) {
        actions.push(UiAction::CancelDeleteSave);
    }
}
