//! Mirexis executable entry point.

use macroquad::prelude::*;
use macroquad_toolkit::capture;

use mirexis::game::Game;

pub const UI_FONT_SIZES: &[u16] = &[
    9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 24, 25, 30, 34, 82,
];

pub fn warm_ui_font_atlases() {
    // Macroquad grows a font atlas by replacing its GPU texture. If that first
    // growth happens after text has already been queued in the same frame, the
    // WebGL batch can retain the deleted texture id. Cache the UI's finite size
    // set before the first frame so atlas replacement happens before any draw.
    let mut characters: Vec<char> = (' '..='~').collect();
    characters.extend(['·', '—']);

    if let Some(font) = macroquad_toolkit::ui::default_ui_font() {
        for size in UI_FONT_SIZES {
            font.populate_font_cache(&characters, *size);
        }
    }
    let macroquad_font = get_default_font();
    for size in UI_FONT_SIZES {
        macroquad_font.populate_font_cache(&characters, *size);
    }
}

pub fn window_conf() -> Conf {
    capture::capture_window_conf("MIREXIS", "Mirexis", 1920, 1080)
}

#[macroquad::main(window_conf)]
pub async fn main() {
    macroquad_toolkit::ui::set_min_ui_font_size(13.0);
    warm_ui_font_atlases();
    let shared = macroquad_toolkit::menu::install(
        "mirexis",
        macroquad_toolkit::settings::SettingsFeatures {
            fullscreen: true,
            ..Default::default()
        },
    );
    macroquad_toolkit::settings::set_menu_style(macroquad_toolkit::settings::MenuStyle {
        background: Color::new(0.012, 0.022, 0.030, 1.0),
        card: Color::new(0.025, 0.055, 0.070, 1.0),
        control: Color::new(0.065, 0.125, 0.150, 1.0),
        control_hover: Color::new(0.100, 0.220, 0.240, 1.0),
        edge: Color::new(0.310, 0.750, 0.640, 1.0),
        accent: Color::new(1.000, 0.780, 0.320, 1.0),
        text: Color::new(0.930, 0.960, 0.940, 1.0),
        heading_font: None,
        body_font: None,
    });
    if capture::capture_requested("MIREXIS") {
        set_fullscreen(false);
    }
    macroquad_toolkit::menu::set_pause_actions(&[macroquad_toolkit::menu::PauseAction {
        id: "utilities",
        label: "Save / Load",
    }]);
    let mut game = Game::new().await;
    game.publish_shared_settings();
    game.handle_menu(macroquad_toolkit::menu::MenuEvent::SettingsApplied(shared));

    if let Some(configs) = capture::CaptureConfig::all_from_env("MIREXIS") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                if macroquad_toolkit::menu::begin_frame() {
                    game.update(dt);
                    game.draw();
                    macroquad_toolkit::menu::end_frame();
                }
            })
            .await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        let dt = get_frame_time().min(0.1);
        if macroquad_toolkit::menu::begin_frame() {
            game.update(dt);
            game.draw();
            macroquad_toolkit::menu::end_frame();
        }
        while let Some(event) = macroquad_toolkit::menu::take_event() {
            game.handle_menu(event);
        }
        analytics.observe_run(game.analytics_run_state());
        analytics.update(game.analytics_playing() && !macroquad_toolkit::menu::is_open());
        next_frame().await;
    }
}
