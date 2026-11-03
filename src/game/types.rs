//! Application-state types shared by the game coordinator and child flows.

use crate::data::TechniqueTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Title,
    Colony,
    Roster,
    GeneLab,
    MissionBriefing,
    Tactical,
    Debrief,
    /// The squad decides what to do on the way home from a won mission.
    FieldReturn,
    DemoComplete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TacticalTargeting {
    Equipment {
        unit_id: String,
        equipment_id: String,
    },
    ClassAction {
        unit_id: String,
        target_kind: TechniqueTarget,
    },
    Skill {
        unit_id: String,
        skill_id: String,
    },
}
