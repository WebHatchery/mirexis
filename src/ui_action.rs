//! State-changing intents emitted by immediate-mode screens.

use crate::colony::BuildingKind;
use macroquad_toolkit::grid::TilePos;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BattleLogFilter {
    #[default]
    All,
    Combat,
    Ground,
    System,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RosterView {
    #[default]
    Training,
    Techniques,
    Equipment,
    Profile,
}

/// Briefing detail disclosed on request beside the always-visible risks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BriefingDetail {
    EnemyIntel,
    Loadout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterChoice {
    Class(String),
    Technique(String),
    Equipment(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationsFocus {
    Status,
    Research,
    Legacy,
    Contact,
    Escalation,
    Mirexis,
    Outsider,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    StartMission,
    OpenMissionBriefing,
    SelectMission(String),
    SelectUpgradeFacility(BuildingKind),
    CompleteResearch(String),
    ChooseContactProtocol(String),
    ChooseEscalationResponse(String),
    ChooseMirexisPath(String),
    ChooseMutationEvolution(String, String),
    ResolveFieldReturn(usize),
    RecruitOutsider,
    ResolveOutsiderBeat(u8, String),
    HostCommonsMeal,
    RunRelayScan,
    OpenSalvage,
    ProcessSalvage(crate::campaign::SalvageChoice),
    CloseSalvage,
    RunIdentityStewardship,
    PrepareIdentityBuilding,
    DeployMission,
    CycleFormation,
    ToggleDeployment(String),
    Continue,
    ReturnToTitle,
    ReturnToColony,
    ToggleOperations,
    OpenOperations,
    ApproachStation(String),
    LeaveColonyStation,
    OpenOperationsFocus(OperationsFocus),
    ToggleBriefingDetail(BriefingDetail),
    CloseOperationsFocus,
    OpenRoster,
    OpenGeneLab,
    SelectColonist(String),
    SelectRosterView(RosterView),
    InspectRosterChoice(RosterChoice),
    CloseRosterInspection,
    TrainSelected(String),
    LearnSelectedSkill(String),
    ToggleSelectedSkill(String),
    CraftSelected(String),
    SelectConstruction(BuildingKind),
    ConstructBuilding(BuildingKind, [i32; 2]),
    ConfirmColonyPlot([i32; 2]),
    WalkColony([i32; 2]),
    ApproachColonist(String),
    InteractColony,
    SetColonyBuildMode(bool),
    RepairBuilding(String),
    OpenFacilityUpgrade,
    QueueFacilityUpgrade(String, String),
    CloseFacilityUpgrade,
    TreatInjury,
    SelectTile(TilePos),
    SelectNextReady,
    ZoomTactical(bool),
    RecenterTactical,
    MoveSelected(TilePos),
    AttackSelected(String),
    AttackCover(TilePos),
    InteractObjective,
    ActivateMutation,
    ActivateClassAction,
    ArmClassAction,
    UseClassActionOn(String),
    UseClassActionOnTile(TilePos),
    ActivateSkill(String),
    ArmSkill(String),
    UseSkillOn(String),
    UseSkillOnTile(TilePos),
    ArmEquipment(String),
    CancelTargeting,
    UseEquipmentOn(String),
    SetOverwatch,
    EndPhase,
    SkipPhaseReplay,
    ToggleTacticalHelp,
    ToggleBattleLog,
    ToggleTacticalPanel,
    ToggleUtilities,
    SetBattleLogFilter(BattleLogFilter),
    AdvanceFirstHour,
    AcknowledgeColonist(String),
    ToggleFirstHourHelp,
    ToggleFirstHourMetrics,
    SkipFirstHourTutorial,
    RestartFirstHourTutorial,
    ChooseFirstHourInvestment(String),
    ToggleSettings,
    ToggleFieldNotes,
    ToggleMemorial,
    PreviousMemorialPage,
    NextMemorialPage,
    SelectFieldNote(usize),
    ToggleReducedMotion,
    /// Open the shared Escape menu.
    OpenMenu,
    /// Open the shared settings page (volume, display).
    OpenSharedSettings,
    ExitGame,
    Save,
    Load,
    DeleteSave,
    CancelDeleteSave,
}
