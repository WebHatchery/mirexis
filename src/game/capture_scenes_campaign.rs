//! Capture builders for colony, campaign, and roster screens.

use super::*;
use crate::data::OperationModifier;

impl Game {
    pub(super) fn capture_campaign_scene(&mut self, scene: &str) -> bool {
        match scene {
            "title" => {
                self.state = AppState::Title;
                true
            }
            "title_controller" => {
                self.state = AppState::Title;
                self.save_exists = true;
                self.title_focus_continue = true;
                self.title_focus_active = true;
                true
            }
            "title_hover" => {
                self.state = AppState::Title;
                self.title_hover_preview = true;
                true
            }
            "colony_1024" | "colony" => {
                self.campaign.first_hour.stage = crate::first_hour::FirstHourStage::MeetCoordinator;
                self.state = AppState::Colony;
                true
            }
            "colony_build" | "colony_build_1024" => {
                self.colony_explorer.set_build_mode(true);
                self.state = AppState::Colony;
                true
            }
            "colony_utilities_1024" | "colony_utilities" | "delete_save_confirm" => {
                self.state = AppState::Colony;
                self.show_utilities = true;
                self.save_exists = true;
                self.delete_save_armed = scene == "delete_save_confirm";
                true
            }
            "facility_upgrades_1024" | "facility_upgrades" => {
                self.capture_facility_upgrades();
                true
            }
            "facility_upgrades_blocked" => {
                self.capture_facility_upgrades();
                // Short of materials with no stored power: some facilities lose
                // power and the rest cannot afford a branch.
                self.campaign.colony.resources.materials = 40;
                self.campaign.colony.resources.power = 0;
                true
            }
            "settings" => {
                self.state = AppState::Colony;
                self.show_settings = true;
                true
            }
            "field_notes_1024" | "field_notes" => {
                self.capture_field_notes();
                true
            }
            "memorial_1024" | "memorial" => {
                self.capture_memorial();
                true
            }
            "memorial_page_two" => {
                self.capture_memorial_page_two();
                true
            }
            "contact" => {
                self.capture_contact();
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Contact);
                true
            }
            "contact_gear" => {
                self.capture_contact_gear();
                true
            }
            "contact_event_1024" | "contact_event" => {
                self.capture_contact_event();
                true
            }
            "ninth_recruitment" => {
                self.capture_ninth_recruitment();
                true
            }
            "outsider_arc_1024" | "outsider_arc" => {
                self.capture_recruited_roster_screen();
                self.state = AppState::Colony;
                self.colony_operations_open = true;
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Outsider);
                true
            }
            "adaptation" => {
                self.capture_adaptation();
                true
            }
            "gene_lab_1024" | "gene_lab" => {
                self.capture_gene_lab();
                true
            }
            "evolution" => {
                self.capture_evolution();
                true
            }
            "mara_evolution" => {
                self.capture_mara_evolution();
                true
            }
            "ilya_evolution" => {
                self.capture_ilya_evolution();
                true
            }
            "sol_evolution" => {
                self.capture_sol_evolution();
                true
            }
            "nadi_evolution" => {
                self.capture_nadi_evolution();
                true
            }
            "escalation" => {
                self.capture_escalation();
                true
            }
            "escalation_operation" => {
                self.capture_escalation_operation();
                true
            }
            "escalation_response" => {
                self.capture_escalation_response();
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Escalation);
                true
            }
            "mirexis" => {
                self.capture_mirexis();
                true
            }
            "mirexis_path" => {
                self.capture_mirexis_path();
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Mirexis);
                true
            }
            "redoubt_end" => {
                self.capture_mirexis_end("human_redoubt");
                true
            }
            "colony_legacy_1024" | "colony_legacy" => {
                self.capture_mirexis_end("human_redoubt");
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Legacy);
                true
            }
            "commonwealth_end" => {
                self.capture_mirexis_end("living_commonwealth");
                true
            }
            "threshold_end" => {
                self.capture_mirexis_end("open_threshold");
                true
            }
            "finale_debrief" => {
                self.capture_finale_debrief();
                true
            }
            "adaptation_operation" => {
                self.capture_adaptation_operation();
                true
            }
            "glass_nerve" => {
                self.capture_template_operation(
                    "adaptation_glass_nerve",
                    14,
                    OperationModifier::AscendantInterference,
                );
                true
            }
            "three_knives" => {
                self.capture_template_operation(
                    "escalation_three_knives",
                    16,
                    OperationModifier::EscalationCrossfire,
                );
                true
            }
            "door_of_light" => {
                self.capture_template_operation(
                    "mirexis_threshold_door_of_light",
                    24,
                    OperationModifier::AscendantInterference,
                );
                true
            }
            "research_1024" | "research" => {
                self.capture_research();
                true
            }
            "operations_preparation_1024" | "operations_preparation" => {
                self.capture_research();
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Preparation);
                true
            }
            "operations_status" => {
                self.capture_research();
                self.operations_focus = Some(crate::ui_action::OperationsFocus::Status);
                true
            }
            "legacy" => {
                self.capture_legacy();
                true
            }
            "roster_1024" | "roster" => {
                self.state = AppState::Roster;
                true
            }
            "roster_techniques" => {
                self.state = AppState::Roster;
                self.roster_view = crate::ui_action::RosterView::Techniques;
                true
            }
            "roster_equipment_1024" | "roster_equipment" => {
                self.state = AppState::Roster;
                self.roster_view = crate::ui_action::RosterView::Equipment;
                true
            }
            "recruited_roster" => {
                self.capture_recruited_roster_screen();
                true
            }
            "ninth_roster" => {
                self.capture_ninth_roster();
                true
            }
            "roster_info" => {
                self.capture_recruited_roster_info();
                true
            }
            "recruited_gene_lab" => {
                self.capture_recruited_gene_lab();
                true
            }
            "advanced_roster" => {
                self.capture_advanced_roster();
                true
            }
            "relationships" => {
                self.capture_relationships(AppState::Roster);
                self.roster_view = crate::ui_action::RosterView::Profile;
                true
            }
            "trauma" => {
                self.capture_trauma();
                true
            }
            "bonded_briefing" => {
                self.capture_relationships(AppState::MissionBriefing);
                true
            }
            "briefing_1024" | "briefing" => {
                self.campaign.first_hour.stage = crate::first_hour::FirstHourStage::FirstBriefing;
                self.state = AppState::MissionBriefing;
                true
            }
            "recruited_briefing" => {
                self.capture_recruited_briefing();
                true
            }
            "threat_briefing" => {
                self.capture_template_operation(
                    "sporefield_extraction",
                    4,
                    OperationModifier::BroodFrenzy,
                );
                self.briefing_detail = Some(crate::ui_action::BriefingDetail::EnemyIntel);
                self.state = AppState::MissionBriefing;
                true
            }
            "loadout_briefing" => {
                self.capture_trauma();
                self.briefing_detail = Some(crate::ui_action::BriefingDetail::Loadout);
                self.state = AppState::MissionBriefing;
                true
            }
            "first_hour_guide" | "first_hour_guide_metrics" => {
                self.capture_first_hour_guide();
                self.campaign.first_hour.metrics_open = scene == "first_hour_guide_metrics";
                true
            }
            "first_hour_return" => {
                self.capture_first_hour_return();
                true
            }
            "first_hour_dialogue_1024" | "first_hour_dialogue" => {
                self.capture_first_hour_dialogue();
                true
            }
            "first_hour_promise" | "first_hour_skipped_promise" => {
                self.capture_first_hour_promise();
                // Skipped prompts still leave the required campaign handoff.
                self.campaign.first_hour.guidance_enabled = scene == "first_hour_promise";
                true
            }
            "first_hour_header_1024" | "first_hour_header" => {
                self.capture_first_hour_operations();
                self.colony_operations_open = false;
                true
            }
            "first_hour_operations_1024" | "first_hour_operations" => {
                self.capture_first_hour_operations();
                true
            }
            _ => false,
        }
    }
}
