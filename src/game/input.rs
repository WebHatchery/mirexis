//! Keyboard-to-intent translation for each application state.

use super::{AppState, Game};
use crate::data::Team;
use crate::state::GameSession;
use crate::ui::{self, UiAction};
use macroquad::prelude::{is_key_down, is_key_pressed, vec2, KeyCode};
use macroquad_toolkit::grid::TilePos;
use macroquad_toolkit::input::GamepadFrame;
use macroquad_toolkit::prelude::InputState;

impl Game {
    pub fn cycle_selected_character(&mut self, delta: i32) {
        if self.campaign.roster.is_empty() {
            return;
        }
        let current = self
            .campaign
            .roster
            .iter()
            .position(|character| character.id == self.campaign.selected_character_id)
            .unwrap_or(0);
        let next = (current as i32 + delta).rem_euclid(self.campaign.roster.len() as i32) as usize;
        self.events.push(UiAction::SelectColonist(
            self.campaign.roster[next].id.clone(),
        ));
    }

    pub fn cycle_selected_mission(&mut self, delta: i32) {
        let offers = &self.campaign.strategy.mission_offers;
        if offers.is_empty() {
            return;
        }
        let current = offers
            .iter()
            .position(|mission| mission.id == self.campaign.strategy.selected_mission_id)
            .unwrap_or(0);
        let next = (current as i32 + delta).rem_euclid(offers.len() as i32) as usize;
        self.events
            .push(UiAction::SelectMission(offers[next].id.clone()));
    }

    pub fn controller_confirm_tactical(&mut self) {
        let tile = self.session.tactical.selected_tile;
        if let Some(targeting) = &self.targeting {
            if let Some(action) = targeted_confirm_action(&self.session, targeting, tile) {
                self.events.push(action);
            }
            return;
        }

        let hostile = self
            .session
            .tactical
            .units
            .iter()
            .find(|unit| unit.position == tile && unit.team == Team::Hostile)
            .map(|unit| unit.id.clone());
        if let Some(hostile_id) = hostile.filter(|id| self.session.can_attack_selected(id)) {
            self.events.push(UiAction::AttackSelected(hostile_id));
        } else if self.session.can_attack_selected_cover(tile) {
            self.events.push(UiAction::AttackCover(tile));
        } else if self.session.can_move_selected_to(tile) {
            self.events.push(UiAction::MoveSelected(tile));
        } else {
            self.events.push(UiAction::SelectTile(tile));
        }
    }
}

pub fn targeted_confirm_action(
    session: &GameSession,
    targeting: &super::TacticalTargeting,
    tile: TilePos,
) -> Option<UiAction> {
    let target = session
        .tactical
        .units
        .iter()
        .find(|unit| unit.position == tile);
    match targeting {
        super::TacticalTargeting::Equipment {
            unit_id,
            equipment_id,
        } => target.and_then(|target| {
            session
                .can_use_equipment(unit_id, equipment_id, &target.id)
                .then(|| UiAction::UseEquipmentOn(target.id.clone()))
        }),
        super::TacticalTargeting::ClassAction {
            unit_id,
            target_kind: crate::data::TechniqueTarget::Tile,
        } => session
            .can_target_class_action_tile(unit_id, tile)
            .then_some(UiAction::UseClassActionOnTile(tile)),
        super::TacticalTargeting::ClassAction { unit_id, .. } => target.and_then(|target| {
            session
                .can_target_class_action(unit_id, &target.id)
                .then(|| UiAction::UseClassActionOn(target.id.clone()))
        }),
        super::TacticalTargeting::Skill { unit_id, skill_id }
            if crate::skills::target_kind(skill_id) == Some(crate::data::TechniqueTarget::Tile) =>
        {
            crate::skills::can_target_tile(session, unit_id, skill_id, tile)
                .then_some(UiAction::UseSkillOnTile(tile))
        }
        super::TacticalTargeting::Skill { unit_id, skill_id } => target.and_then(|target| {
            crate::skills::can_target_unit(session, unit_id, skill_id, &target.id)
                .then(|| UiAction::UseSkillOn(target.id.clone()))
        }),
    }
}

pub fn settings_overlay_input(
    show_settings: bool,
    escape_pressed: bool,
    cancel_pressed: bool,
) -> Option<UiAction> {
    if show_settings && (escape_pressed || cancel_pressed) {
        Some(UiAction::ToggleSettings)
    } else {
        None
    }
}

pub fn field_notes_overlay_input(
    show_field_notes: bool,
    escape_pressed: bool,
    cancel_pressed: bool,
) -> Option<UiAction> {
    if show_field_notes && (escape_pressed || cancel_pressed) {
        Some(UiAction::ToggleFieldNotes)
    } else {
        None
    }
}

pub fn first_hour_help_overlay_input(
    help_open: bool,
    escape_pressed: bool,
    cancel_pressed: bool,
) -> Option<UiAction> {
    if help_open && (escape_pressed || cancel_pressed) {
        Some(UiAction::ToggleFirstHourHelp)
    } else {
        None
    }
}

pub fn colony_modal_input(
    facility_upgrade_open: bool,
    salvage_open: bool,
    escape_pressed: bool,
    cancel_pressed: bool,
) -> Option<UiAction> {
    if !(escape_pressed || cancel_pressed) {
        return None;
    }
    if facility_upgrade_open {
        Some(UiAction::CloseFacilityUpgrade)
    } else if salvage_open {
        Some(UiAction::CloseSalvage)
    } else {
        None
    }
}
impl Game {
    /// True when Escape has a game sheet, mode or sub-screen to back out of.
    fn escape_has_target(&self) -> bool {
        let overlay = self.show_settings
            || self.show_utilities
            || self.show_field_notes
            || self.show_memorial
            || self.campaign.first_hour.help_open;
        overlay
            || match self.state {
                AppState::Colony => {
                    self.facility_upgrade_open
                        || self.salvage_open
                        || self.operations_focus.is_some()
                        || self.colony_explorer.is_talking()
                        || self.colony_operations_open
                        || self.colony_explorer.build_mode()
                }
                AppState::Roster
                | AppState::GeneLab
                | AppState::MissionBriefing
                | AppState::DemoComplete => true,
                AppState::Tactical => {
                    self.phase_replay.is_active()
                        || self.show_tactical_help
                        || self.show_battle_log
                        || self.targeting.is_some()
                }
                AppState::Title | AppState::Debrief | AppState::FieldReturn => false,
            }
    }

    pub fn capture_input(&mut self) -> bool {
        let mut input = InputState::capture();
        // Escape belongs to the game only while it has something to close;
        // otherwise the press is left for the shared menu.
        input.escape_pressed = self.escape_has_target() && macroquad_toolkit::menu::take_escape();
        let pad = self.gamepad.capture();
        if pad.connected && !self.gamepad_connected {
            self.notifications
                .info("Controller online // A confirm · B cancel · Y help");
        } else if !pad.connected && self.gamepad_connected {
            self.notifications.warning("Controller disconnected");
        }
        self.gamepad_connected = pad.connected;
        self.capture_colony_camera_input(&input);
        if self.capture_overlay_input(&input, &pad) {
            return false;
        }
        self.capture_state_input(&input, &pad)
    }

    fn capture_colony_camera_input(&mut self, input: &InputState) {
        if self.state != AppState::Colony {
            self.colony_suppress_map_release = false;
            return;
        }
        let interaction_enabled = crate::colony_ui::colony_map_input_enabled(
            self.campaign.first_hour.help_open,
            self.show_settings || self.show_utilities,
            self.show_field_notes,
            self.show_memorial,
            self.facility_upgrade_open || self.operations_focus.is_some(),
            self.salvage_open,
        );
        if !interaction_enabled || !self.colony_explorer.build_mode() {
            // Exploring uses the follow camera: taps walk, nothing pans.
            self.colony_camera.clear_pointer_interaction();
            self.colony_suppress_map_release = false;
            return;
        }

        let ui = macroquad_toolkit::ui::VirtualUi::new(
            crate::ui::LOGICAL_WIDTH,
            crate::ui::LOGICAL_HEIGHT,
        );
        let mouse = ui.screen_to_ui(input.mouse_pos);
        let panel = crate::colony_map_ui::panel_bounds(self.colony_operations_open);
        let viewport = crate::colony_map_ui::viewport_bounds(panel);
        let zoom_clicked = crate::camera_controls::zoom_factor(
            mouse,
            crate::colony_map_ui::zoom_controls_origin(panel),
            !self.colony_camera.primary_gesture_active(),
        );
        if let Some(factor) = zoom_clicked {
            self.colony_camera.glide_zoom_center(viewport, factor);
            self.colony_camera.guard_next_primary_release();
        }
        let camera_dragged = self.colony_camera.update(viewport, mouse);
        self.colony_camera
            .step_glide(viewport, macroquad::prelude::get_frame_time());
        if zoom_clicked.is_some() || camera_dragged {
            self.colony_camera.clear_pending_colony_plot();
        }
        self.colony_camera.clamp_isometric_with_insets(
            crate::colony::COLONY_WIDTH as usize,
            crate::colony::COLONY_HEIGHT as usize,
            crate::colony_map_ui::COLONY_HALF_WIDTH,
            crate::colony_map_ui::COLONY_HALF_HEIGHT,
            viewport,
            crate::colony_map_ui::ColonyView::camera_insets(self.colony_camera.zoom),
        );
        self.colony_suppress_map_release = zoom_clicked.is_some() || camera_dragged;
    }

    fn capture_overlay_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if let Some(action) =
            settings_overlay_input(self.show_settings, input.escape_pressed, pad.cancel)
        {
            self.events.push(action);
        }
        if self.show_settings {
            // Keep queued UI actions drainable, but do not let physical input
            // fall through to the screen underneath the settings modal.
            return false;
        }
        if self.show_utilities {
            if input.escape_pressed || pad.cancel {
                self.events.push(UiAction::ToggleUtilities);
            }
            return false;
        }
        if let Some(action) =
            field_notes_overlay_input(self.show_field_notes, input.escape_pressed, pad.cancel)
        {
            self.events.push(action);
        }
        if self.show_field_notes {
            return false;
        }
        if self.show_memorial {
            if input.escape_pressed || pad.cancel {
                self.events.push(UiAction::ToggleMemorial);
            } else if pad.previous {
                self.events.push(UiAction::PreviousMemorialPage);
            } else if pad.next {
                self.events.push(UiAction::NextMemorialPage);
            }
            return false;
        }
        if let Some(action) = first_hour_help_overlay_input(
            self.campaign.first_hour.help_open,
            input.escape_pressed,
            pad.cancel,
        ) {
            self.events.push(action);
        }
        if self.campaign.first_hour.help_open {
            return false;
        }
        if self.state == AppState::Colony {
            let modal_open =
                self.facility_upgrade_open || self.salvage_open || self.operations_focus.is_some();
            if let Some(action) = colony_modal_input(
                self.facility_upgrade_open,
                self.salvage_open,
                input.escape_pressed,
                pad.cancel,
            ) {
                self.events.push(action);
            } else if self.operations_focus.is_some() && (input.escape_pressed || pad.cancel) {
                self.events.push(UiAction::CloseOperationsFocus);
            }
            if modal_open {
                return false;
            }
        }
        false
    }

    fn capture_state_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        match self.state {
            AppState::Title => self.title_input(input, pad),
            AppState::Colony => self.colony_input(input, pad),
            AppState::Roster | AppState::GeneLab => self.roster_appstate_genelab_input(input, pad),
            AppState::MissionBriefing => self.missionbriefing_input(input, pad),
            AppState::Tactical => self.tactical_input(input, pad),
            AppState::Debrief => self.debrief_input(input, pad),
            AppState::FieldReturn => self.field_return_input(pad),
            AppState::DemoComplete => self.democomplete_input(input, pad),
        }
    }

    fn title_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if input.left_pressed {
            self.title_focus_active = false;
        }
        if pad.left || pad.up || pad.previous {
            self.title_focus_continue = false;
            self.title_focus_active = true;
        } else if (pad.right || pad.down || pad.next) && self.save_exists {
            self.title_focus_continue = true;
            self.title_focus_active = true;
        }
        if input.space_pressed || is_key_pressed(KeyCode::Enter) {
            self.events.push(UiAction::StartMission);
        }
        if pad.confirm {
            self.title_focus_active = true;
            self.events
                .push(if self.title_focus_continue && self.save_exists {
                    UiAction::Continue
                } else {
                    UiAction::StartMission
                });
        }
        false
    }

    fn colony_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        // Overlays already handled this Escape; physical input falls through.
        let overlay_open = self.show_settings
            || self.show_utilities
            || self.show_field_notes
            || self.show_memorial
            || self.campaign.first_hour.help_open
            || self.facility_upgrade_open
            || self.salvage_open
            || self.operations_focus.is_some();
        if (input.escape_pressed || pad.cancel) && !overlay_open {
            // Step back out of a conversation or the drawer before leaving.
            // With no header bar, Escape opens the utility menu last.
            self.events.push(if self.colony_explorer.is_talking() {
                UiAction::LeaveColonyStation
            } else if self.colony_operations_open {
                UiAction::ToggleOperations
            } else if self.colony_explorer.build_mode() {
                UiAction::SetColonyBuildMode(false)
            } else {
                UiAction::OpenMenu
            });
        }
        if is_key_pressed(KeyCode::B)
            && !overlay_open
            && !self.colony_explorer.is_talking()
            && !self.colony_operations_open
            && self.campaign.first_hour.stage == crate::first_hour::FirstHourStage::Complete
        {
            self.events.push(UiAction::SetColonyBuildMode(
                !self.colony_explorer.build_mode(),
            ));
        }
        if self.colony_operations_open {
            if pad.confirm || pad.menu {
                self.events.push(UiAction::OpenMissionBriefing);
            }
            if pad.previous {
                self.cycle_selected_mission(-1);
            } else if pad.next {
                self.cycle_selected_mission(1);
            }
        } else if pad.confirm && !self.colony_explorer.is_talking() {
            self.events.push(UiAction::InteractColony);
        }
        if !self.colony_explorer.build_mode() {
            let screen_x = i32::from(is_key_down(KeyCode::D) || pad.right) as f32
                - i32::from(is_key_down(KeyCode::A) || pad.left) as f32;
            let screen_y = i32::from(is_key_down(KeyCode::S) || pad.down) as f32
                - i32::from(is_key_down(KeyCode::W) || pad.up) as f32;
            let direction = vec2(screen_x + screen_y, screen_y - screen_x);
            self.colony_explorer
                .set_keyboard_direction(direction.normalize_or_zero());
            if is_key_pressed(KeyCode::E) {
                self.events.push(UiAction::InteractColony);
            }
        } else {
            self.colony_explorer.set_keyboard_direction(vec2(0.0, 0.0));
        }
        false
    }

    fn roster_appstate_genelab_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if input.escape_pressed || pad.cancel {
            self.events.push(UiAction::ReturnToColony);
        }
        if pad.up || pad.left || pad.previous {
            self.cycle_selected_character(-1);
        } else if pad.down || pad.right || pad.next {
            self.cycle_selected_character(1);
        }
        false
    }

    fn missionbriefing_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if input.escape_pressed || pad.cancel {
            self.events.push(UiAction::ReturnToColony);
        }
        if input.space_pressed || is_key_pressed(KeyCode::Enter) || pad.menu {
            self.events.push(UiAction::DeployMission);
        }
        if pad.left || pad.right || pad.secondary {
            self.events.push(UiAction::CycleFormation);
        }
        if pad.up || pad.previous {
            self.cycle_selected_character(-1);
        } else if pad.down || pad.next {
            self.cycle_selected_character(1);
        }
        if pad.confirm {
            let selected = self.campaign.selected_character_id.clone();
            self.events.push(UiAction::ToggleDeployment(selected));
        }
        false
    }

    fn tactical_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if self.phase_replay.is_active() {
            if input.space_pressed || input.escape_pressed || pad.confirm || pad.cancel {
                self.phase_replay.clear();
            }
            return true;
        }
        if input.escape_pressed || pad.cancel {
            self.events.push(if self.show_tactical_help {
                UiAction::ToggleTacticalHelp
            } else if self.show_battle_log {
                UiAction::ToggleBattleLog
            } else if self.targeting.is_some() {
                UiAction::CancelTargeting
            } else {
                UiAction::OpenMenu
            });
        }
        if is_key_pressed(KeyCode::H) {
            self.events.push(UiAction::ToggleTacticalHelp);
        }
        if pad.tertiary {
            self.events.push(UiAction::ToggleTacticalHelp);
        }
        if is_key_pressed(KeyCode::B) || pad.secondary {
            self.events.push(UiAction::ToggleBattleLog);
        }
        if !self.show_tactical_help && !self.show_battle_log {
            if is_key_pressed(KeyCode::Tab) || pad.next || pad.previous {
                self.events.push(UiAction::SelectNextReady);
            }
            if is_key_pressed(KeyCode::S) {
                self.events.push(UiAction::Save);
            }
            if is_key_pressed(KeyCode::L) {
                self.events.push(UiAction::Load);
            }
            if is_key_pressed(KeyCode::Enter) {
                self.events.push(UiAction::EndPhase);
            }
            if pad.menu {
                self.events.push(UiAction::EndPhase);
            }
            if self.targeting.is_none() {
                if let Some((dx, dy)) = ui::tile_move_from_keys() {
                    self.session.move_selection(dx, dy);
                }
            }
            let dx = (pad.right as i32) - (pad.left as i32);
            let dy = (pad.down as i32) - (pad.up as i32);
            if dx != 0 || dy != 0 {
                self.session.move_selection(dx, dy);
            }
            if pad.confirm {
                self.controller_confirm_tactical();
            }
        }
        false
    }

    fn debrief_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if input.space_pressed || is_key_pressed(KeyCode::Enter) || pad.confirm {
            self.events.push(UiAction::ReturnToColony);
        }
        false
    }

    fn field_return_input(&mut self, pad: &GamepadFrame) -> bool {
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Key1) || pad.left {
            self.field_return_focus = 0;
        } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Key2) || pad.right {
            self.field_return_focus = 1;
        }
        if is_key_pressed(KeyCode::Enter) || pad.confirm {
            self.events
                .push(UiAction::ResolveFieldReturn(self.field_return_focus));
        }
        false
    }

    fn democomplete_input(&mut self, input: &InputState, pad: &GamepadFrame) -> bool {
        if input.space_pressed
            || input.escape_pressed
            || is_key_pressed(KeyCode::Enter)
            || pad.confirm
            || pad.cancel
        {
            self.events.push(UiAction::ReturnToTitle);
        }
        false
    }
}
