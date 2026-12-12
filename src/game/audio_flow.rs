//! Audio response and persistent settings integration.

use super::Game;
use crate::audio::SoundCue;
use crate::ui::UiAction;
use macroquad_toolkit::settings::{SettingsChoice, SettingsExtension, SettingsSection};
use macroquad_toolkit::ui::VirtualUi;

impl Game {
    /// Keep the game's one custom accessibility choice in the common draft.
    pub fn publish_shared_settings(&self) {
        macroquad_toolkit::menu::set_settings_extension(SettingsExtension {
            general: vec![SettingsSection {
                title: "Accessibility".to_owned(),
                choices: vec![SettingsChoice {
                    key: "mirexis_reduced_motion".to_owned(),
                    label: "Reduced motion".to_owned(),
                    options: vec!["Off".to_owned(), "On".to_owned()],
                    value: if self.audio.settings.reduced_motion {
                        1
                    } else {
                        0
                    },
                    default: 0,
                }],
            }],
            ..SettingsExtension::default()
        });
    }
    pub fn apply_audio_action(&mut self, action: &UiAction) -> bool {
        let game_name = self.data.config.game_name.clone();
        match action {
            UiAction::ToggleSettings => {
                // Keep legacy callers on the same full-window page as title and utility menus.
                self.show_settings = false;
                macroquad_toolkit::menu::open_settings();
            }
            UiAction::ToggleReducedMotion => {
                self.audio.toggle_reduced_motion(&game_name);
                self.publish_shared_settings();
            }
            UiAction::OpenMenu => macroquad_toolkit::menu::open(),
            UiAction::OpenSharedSettings => macroquad_toolkit::menu::open_settings(),
            UiAction::ExitGame => macroquad_toolkit::menu::quit_game(),
            _ => {
                if !tactical_command(action) {
                    self.audio.play(SoundCue::Focus);
                }
                return false;
            }
        }
        true
    }

    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        use macroquad_toolkit::menu::MenuEvent;
        match event {
            MenuEvent::SettingsApplied(settings) => {
                self.audio.apply_settings(&settings);
                if let Some(value) =
                    macroquad_toolkit::menu::settings_choice("mirexis_reduced_motion")
                {
                    let game_name = self.data.config.game_name.clone();
                    self.audio.set_reduced_motion(value == 1, &game_name);
                }
                self.publish_shared_settings();
            }
            MenuEvent::ExitToMenu => self.events.push(UiAction::ReturnToTitle),
            MenuEvent::Action("utilities") if !self.show_utilities => {
                self.events.push(UiAction::ToggleUtilities)
            }
            MenuEvent::Action(_) => {}
        }
    }

    pub fn update_motion(&mut self, dt: f32) {
        if self.audio.settings.reduced_motion {
            self.session.tactical.update_presentation(1.0);
            self.combat_feedback.update(1.0);
            self.phase_replay.clear();
        } else {
            self.session.tactical.update_presentation(dt);
            self.combat_feedback.update(dt);
            self.phase_replay.update(dt);
        }
    }

    pub fn finish_action_audio(&mut self, action: &UiAction, before_events: usize) {
        if tactical_command(action) && self.session.tactical.event_log.len() == before_events {
            self.audio.play(SoundCue::Invalid);
            self.campaign.first_hour.metrics.invalid_command();
        }
    }

    pub fn draw_settings(&self, ui: &VirtualUi, actions: &mut Vec<UiAction>) {
        crate::settings_ui::draw_modal(
            self.audio.settings,
            self.show_settings,
            crate::ui::pointer_position(ui),
            actions,
        );
    }

    pub fn sync_audio(&mut self) {
        if let Some(start) = unplayed_event_start(
            &mut self.played_audio_event_count,
            self.session.tactical.event_log.len(),
        ) {
            self.audio
                .play_events(&self.session.tactical.event_log[start..]);
        }
    }
}

pub fn unplayed_event_start(played_count: &mut usize, event_count: usize) -> Option<usize> {
    if event_count < *played_count {
        *played_count = 0;
    }
    if *played_count == event_count {
        return None;
    }
    let start = *played_count;
    *played_count = event_count;
    Some(start)
}

pub fn tactical_command(action: &UiAction) -> bool {
    matches!(
        action,
        UiAction::MoveSelected(_)
            | UiAction::AttackSelected(_)
            | UiAction::AttackCover(_)
            | UiAction::InteractObjective
            | UiAction::ActivateMutation
            | UiAction::ActivateClassAction
            | UiAction::UseClassActionOn(_)
            | UiAction::UseClassActionOnTile(_)
            | UiAction::ActivateSkill(_)
            | UiAction::UseSkillOn(_)
            | UiAction::UseSkillOnTile(_)
            | UiAction::UseEquipmentOn(_)
            | UiAction::SetOverwatch
            | UiAction::EndPhase
    )
}
