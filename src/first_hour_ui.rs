//! Non-blocking first-hour goal banner and revisitable help surface.

use crate::data::TutorialCopy;
use crate::first_hour::{FirstHourProgress, FirstHourStage};
use crate::ui::UiAction;
use crate::ui_widgets::button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{dark, draw_surface, draw_text_block, SurfaceStyle, TextStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GoalBannerLayout {
    pub panel: Rect,
    pub text_origin: Vec2,
    pub text_width: f32,
    pub text_height: f32,
    pub help_button: Rect,
}

pub fn draw(
    progress: &FirstHourProgress,
    copy: &TutorialCopy,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    if progress.help_open {
        actions.clear();
        draw_help(progress, copy, mouse, actions);
        return;
    }
    if progress.stage == FirstHourStage::Complete {
        if button(
            Rect::new(20.0, 88.0, 110.0, 44.0),
            &copy.first_hour_help_button,
            true,
            mouse,
        ) {
            actions.push(UiAction::ToggleFirstHourHelp);
        }
        return;
    }
    draw_goal(progress, copy, mouse, actions);
}

pub fn draw_in_briefing(
    progress: &FirstHourProgress,
    copy: &TutorialCopy,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    if progress.help_open {
        actions.clear();
        draw_help(progress, copy, mouse, actions);
        return;
    }
    draw_goal_with_layout(
        progress,
        copy,
        mouse,
        actions,
        briefing_goal_banner_layout(),
    );
}

pub fn debrief_return_button_bounds() -> Rect {
    Rect::new(200.0, 574.0, 220.0, 48.0)
}

pub fn begin_arrival_button_bounds() -> Rect {
    Rect::new(342.0, 114.0, 182.0, 26.0)
}

pub fn continue_campaign_button_bounds() -> Rect {
    Rect::new(330.0, 114.0, 194.0, 26.0)
}

pub fn draw_goal(
    progress: &FirstHourProgress,
    copy: &TutorialCopy,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_goal_with_layout(
        progress,
        copy,
        mouse,
        actions,
        goal_banner_layout(progress.stage),
    );
}

fn draw_goal_with_layout(
    progress: &FirstHourProgress,
    copy: &TutorialCopy,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    layout: GoalBannerLayout,
) {
    draw_surface(
        layout.panel,
        &SurfaceStyle::new(Color::new(0.025, 0.065, 0.07, 0.97))
            .with_border(1.0, Color::new(0.34, 0.86, 0.68, 0.94))
            .with_left_accent(5.0, Color::new(0.34, 0.86, 0.68, 1.0)),
    );
    text(
        &copy.primary_goal_label,
        layout.text_origin.x,
        layout.text_origin.y - 10.0,
        12.0,
        dark::ACCENT,
    );
    draw_text_block(
        progress.visible_goal(&copy.first_hour_goals),
        layout.text_origin.x,
        layout.text_origin.y,
        layout.text_width,
        layout.text_height,
        15.0,
        2.0,
        dark::TEXT_BRIGHT,
    );
    if button(
        layout.help_button,
        &copy.first_hour_help_button,
        true,
        mouse,
    ) {
        actions.push(UiAction::ToggleFirstHourHelp);
    }
    match progress.stage {
        FirstHourStage::Arrival
            if button(begin_arrival_button_bounds(), "BEGIN ARRIVAL", true, mouse) =>
        {
            actions.push(UiAction::AdvanceFirstHour);
        }
        FirstHourStage::Promise
            if button(
                continue_campaign_button_bounds(),
                "CONTINUE CAMPAIGN",
                true,
                mouse,
            ) =>
        {
            actions.push(UiAction::AdvanceFirstHour);
        }
        _ => {}
    }
    if let Some(rect) = focus_target(progress) {
        draw_focus(rect);
    }
}

pub fn briefing_goal_banner_layout() -> GoalBannerLayout {
    GoalBannerLayout {
        panel: Rect::new(150.0, 10.0, 980.0, 66.0),
        text_origin: vec2(172.0, 45.0),
        text_width: 810.0,
        text_height: 25.0,
        help_button: Rect::new(1010.0, 20.0, 98.0, 30.0),
    }
}

pub fn focus_target(progress: &FirstHourProgress) -> Option<Rect> {
    if !progress.guidance_enabled {
        return None;
    }
    advance_focus_target(progress.stage).or_else(|| debrief_focus_target(progress.stage))
}

pub fn advance_focus_target(stage: FirstHourStage) -> Option<Rect> {
    match stage {
        FirstHourStage::Arrival => Some(begin_arrival_button_bounds()),
        FirstHourStage::Promise => Some(continue_campaign_button_bounds()),
        _ => None,
    }
}

pub fn debrief_focus_target(stage: FirstHourStage) -> Option<Rect> {
    matches!(
        stage,
        FirstHourStage::FirstReturn | FirstHourStage::SecondReturn
    )
    .then_some(debrief_return_button_bounds())
}

pub fn draw_focus(rect: Rect) {
    let color = Color::new(1.0, 0.74, 0.18, 0.96);
    draw_rectangle_lines(
        rect.x - 4.0,
        rect.y - 4.0,
        rect.w + 8.0,
        rect.h + 8.0,
        2.0,
        color,
    );
    draw_rectangle_lines(
        rect.x - 1.0,
        rect.y - 1.0,
        rect.w + 2.0,
        rect.h + 2.0,
        1.0,
        Color::new(color.r, color.g, color.b, 0.42),
    );
    text("NEXT", rect.x + 2.0, rect.y - 7.0, 10.0, dark::ACCENT);
}

pub fn goal_banner_layout(stage: FirstHourStage) -> GoalBannerLayout {
    if matches!(
        stage,
        FirstHourStage::FirstReturn | FirstHourStage::SecondReturn
    ) {
        return GoalBannerLayout {
            panel: Rect::new(580.0, 8.0, 680.0, 60.0),
            text_origin: vec2(598.0, 37.0),
            text_width: 520.0,
            text_height: 24.0,
            help_button: Rect::new(1144.0, 16.0, 98.0, 24.0),
        };
    }

    GoalBannerLayout {
        panel: Rect::new(20.0, 76.0, 520.0, 96.0),
        text_origin: vec2(38.0, 108.0),
        text_width: 276.0,
        text_height: 58.0,
        help_button: Rect::new(426.0, 84.0, 98.0, 24.0),
    }
}

pub fn draw_help(
    progress: &FirstHourProgress,
    copy: &TutorialCopy,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_rectangle(0.0, 0.0, 1280.0, 720.0, Color::new(0.01, 0.02, 0.025, 0.84));
    // Hidden metrics release their band so the actions sit under the guide.
    let shift = if progress.metrics_open { 0.0 } else { -104.0 };
    let panel = Rect::new(200.0, 92.0, 880.0, 536.0 + shift);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.04, 0.07, 0.075, 0.99))
            .with_border(2.0, Color::new(0.34, 0.86, 0.68, 1.0)),
    );
    text(
        &copy.first_hour_help_title,
        240.0,
        138.0,
        30.0,
        dark::TEXT_BRIGHT,
    );
    text(
        &copy.first_hour_current_goal_label,
        240.0,
        184.0,
        13.0,
        dark::ACCENT,
    );
    text(
        progress.visible_goal(&copy.first_hour_goals),
        240.0,
        212.0,
        17.0,
        dark::TEXT,
    );
    section(240.0, 262.0, "COLONY", &copy.first_hour_colony_lines);
    section(650.0, 262.0, "TACTICAL", &copy.first_hour_tactical_lines);
    if button(
        Rect::new(240.0, 372.0, 210.0, 30.0),
        if progress.metrics_open {
            "HIDE SESSION METRICS"
        } else {
            "SESSION METRICS"
        },
        true,
        mouse,
    ) {
        actions.push(UiAction::ToggleFirstHourMetrics);
    }
    if progress.metrics_open {
        draw_metrics(progress);
    }
    if button(
        Rect::new(240.0, 542.0 + shift, 210.0, 42.0),
        &copy.first_hour_help_return_button,
        true,
        mouse,
    ) {
        actions.push(UiAction::ToggleFirstHourHelp);
    }
    if button(
        Rect::new(466.0, 542.0 + shift, 210.0, 42.0),
        &copy.first_hour_help_restart_button,
        true,
        mouse,
    ) {
        actions.push(UiAction::RestartFirstHourTutorial);
    }
    if button(
        Rect::new(692.0, 542.0 + shift, 210.0, 42.0),
        if progress.guidance_enabled {
            &copy.first_hour_help_skip_button
        } else {
            &copy.first_hour_help_skipped_button
        },
        progress.guidance_enabled,
        mouse,
    ) {
        actions.push(UiAction::SkipFirstHourTutorial);
    }
    text(
        &copy.first_hour_skip_notice,
        240.0,
        608.0 + shift,
        13.0,
        dark::TEXT,
    );
}

pub fn draw_metrics(progress: &FirstHourProgress) {
    let metrics = &progress.metrics;
    text(
        &format!(
            "Elapsed {}  ·  first move {}  ·  city interaction {}  ·  first attack {}",
            duration(Some(metrics.elapsed_millis)),
            duration(metrics.first_city_move_millis),
            duration(metrics.first_city_interaction_millis),
            duration(metrics.first_tactical_attack_millis),
        ),
        240.0,
        420.0,
        14.0,
        dark::TEXT,
    );
    text(
        &format!(
            "Operation one {}  ·  Operation two {}",
            operation(
                metrics.operation_one_duration_millis,
                metrics.operation_one_rounds
            ),
            operation(
                metrics.operation_two_duration_millis,
                metrics.operation_two_rounds
            ),
        ),
        240.0,
        448.0,
        14.0,
        dark::TEXT,
    );
    text(
        &format!(
            "Invalid commands {}  ·  field-guide opens {}",
            metrics.invalid_commands, metrics.guide_opens
        ),
        240.0,
        476.0,
        14.0,
        dark::TEXT,
    );
}

pub fn operation(millis: Option<u64>, rounds: Option<u32>) -> String {
    match (millis, rounds) {
        (Some(millis), Some(rounds)) => format!("{} / R{}", duration(Some(millis)), rounds),
        _ => "pending".to_owned(),
    }
}

pub fn duration(millis: Option<u64>) -> String {
    let Some(total_seconds) = millis.map(|value| value / 1_000) else {
        return "—".to_owned();
    };
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}

pub fn section<S: AsRef<str>>(x: f32, y: f32, title: &str, lines: &[S]) {
    text(title, x, y, 16.0, dark::ACCENT);
    for (index, line) in lines.iter().enumerate() {
        text(
            line.as_ref(),
            x,
            y + 30.0 + index as f32 * 28.0,
            14.0,
            dark::TEXT,
        );
    }
}

pub fn text(value: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text_ex(value, x, y, TextStyle::new(size, color).params());
}
