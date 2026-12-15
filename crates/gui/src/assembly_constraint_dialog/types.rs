// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and action types for Assembly Constraints, Drive, Modify, Conflict, and Recover.
use crate::declarative::view_models::GuiAssemblyRelationshipKind as AssemblyRelationshipKind;
use crate::declarative::view_models::assembly_dialogs::{
    GuiAssemblyConstraintRef as AssemblyConstraintRef,
    GuiAssemblyConstraintTab as AssemblyConstraintTab,
    GuiAssemblyConstraintUnit as AssemblyConstraintUnit, GuiAssemblyWorkPlane as AssemblyWorkPlane,
    GuiDriveIncrementMode as DriveIncrementMode, GuiDriveRepetitionMode as DriveRepetitionMode,
    GuiLimitViolationField as LimitViolationField,
};

/// Whether the constraint dialog is creating a new relationship or editing an existing one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAssemblyConstraintMode {
    Place,
    Edit(u64),
}

/// User choices offered in a solver conflict warning dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiConflictChoice {
    Edit,
    Cancel,
    Accept,
    Diagnose,
    UndoSuppression,
    Continue,
}

/// Kind of solver conflict dialog determining available recovery buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiConflictKind {
    SingleRelationship,
    MultiFaceRelationships,
    UnsuppressInconsistent,
}

/// Stage inside the three-step Recover wizard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiRecoverStage {
    Identify,
    Examine,
    Treat,
}

/// Treatment options on the final stage of the Recover wizard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiRecoverTreatment {
    Edit,
    Delete,
    Suppress,
    IsolateAndEdit,
    Diagnose,
}

/// One relationship entry rendered in the Model browser (root Relationships & under occurrences).
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRelationshipEntry {
    pub id: u64,
    pub name: String,
    pub display_label: String,
    pub kind: AssemblyRelationshipKind,
    pub offset: f64,
    pub solution: u8,
    pub suppressed: bool,
    pub visible: bool,
    pub lock_rotation: bool,
    pub locked: bool,
    pub protected: bool,
    pub inconsistent: bool,
    pub has_limits: bool,
    pub occurrences: Vec<String>,
}

/// Snapshot of the open Place Constraint or Edit Constraint dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiConstraintDialogSnapshot {
    pub mode: GuiAssemblyConstraintMode,
    pub tab: AssemblyConstraintTab,
    pub type_index: u8,
    pub solution: u8,
    pub active_selector: u8,
    pub multiselect: bool,
    pub first_ref: Option<AssemblyConstraintRef>,
    pub second_refs: Vec<AssemblyConstraintRef>,
    pub third_ref: Option<AssemblyConstraintRef>,
    pub value_text: String,
    pub value_invalid: bool,
    pub name_text: String,
    pub suppress: bool,
    pub preview: bool,
    pub expanded: bool,
    pub use_resting: bool,
    pub max_enabled: bool,
    pub max_text: String,
    pub max_invalid: bool,
    pub min_enabled: bool,
    pub min_text: String,
    pub min_invalid: bool,
    pub ok_enabled: bool,
    pub apply_enabled: bool,
    pub status_prompt: String,
    pub unit: AssemblyConstraintUnit,
    pub preview_active: bool,
    pub translucent_preview: bool,
    pub angle_preview_label: Option<String>,
    pub warning: Option<String>,
    pub warning_focus: Option<LimitViolationField>,
}

/// Snapshot of the open Drive dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDriveDialogSnapshot {
    pub relationship_id: u64,
    pub relationship_name: String,
    pub parameter_name: String,
    pub unit: AssemblyConstraintUnit,
    pub start_text: String,
    pub end_text: String,
    pub position_value: f64,
    pub position_text: String,
    pub pause_delay_text: String,
    pub minimize_during_recording: bool,
    pub expanded: bool,
    pub drive_adaptivity: bool,
    pub collision_detection: bool,
    pub increment_mode: DriveIncrementMode,
    pub increment_value_text: String,
    pub increment_steps_text: String,
    pub repetition_mode: DriveRepetitionMode,
    pub avi_rate_text: String,
    pub ok_enabled: bool,
    pub warning: Option<String>,
}

/// Snapshot of the compact Edit Dimension (Modify) dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiModifyDialogSnapshot {
    pub relationship_id: u64,
    pub value_text: String,
    pub invalid: bool,
    pub warning: Option<String>,
}

/// Snapshot of an active solver conflict warning dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiConflictDialogSnapshot {
    pub kind: GuiConflictKind,
    pub message: String,
}

/// Snapshot of the three-stage Recover wizard.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiRecoverDialogSnapshot {
    pub relationship_id: u64,
    pub relationship_name: String,
    pub occurrences: Vec<String>,
    pub stage: GuiRecoverStage,
    pub problem_highlighted: bool,
    pub treatment: GuiRecoverTreatment,
}

/// Selectable UCS entry exposed in the assembly Model Browser for Constraint Set picking.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiConstraintUcsEntry {
    pub occurrence: Option<String>,
    pub name: String,
    pub reference: AssemblyConstraintRef,
}

/// Aggregated assembly constraint state projected from `DesktopOwner` into `GuiCommandState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAssemblyConstraintState {
    pub dialog: Option<GuiConstraintDialogSnapshot>,
    pub drive: Option<GuiDriveDialogSnapshot>,
    pub modify: Option<GuiModifyDialogSnapshot>,
    pub conflict: Option<GuiConflictDialogSnapshot>,
    pub recover: Option<GuiRecoverDialogSnapshot>,
    pub relationships: Vec<GuiRelationshipEntry>,
    pub work_planes: Vec<AssemblyWorkPlane>,
    pub assembly_ucs: Vec<GuiConstraintUcsEntry>,
    pub occurrence_ucs: Vec<GuiConstraintUcsEntry>,
    pub preview_transforms: std::collections::BTreeMap<String, [f64; 16]>,
    pub expanded_occurrences: Vec<String>,
    pub selected_relationship: Option<(u64, Option<String>)>,
    pub highlighted_refs: Vec<AssemblyConstraintRef>,
    pub visible_glyphs: Vec<u64>,
}

/// Typed GUI actions dispatched from the constraint dialogs and model browser to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAssemblyConstraintAction {
    OpenPlace,
    OpenEdit(u64),
    RepeatFrom(u64),
    Close,
    SelectTab(AssemblyConstraintTab),
    SelectType(u8),
    SelectSolution(u8),
    SetActiveSelector(u8),
    SetMultiselect(bool),
    SetValueText(String),
    SetName(String),
    SetSuppress(bool),
    SetPreview(bool),
    SetExpanded(bool),
    SetUseResting(bool),
    SetMaxEnabled(bool),
    SetMaxText(String),
    SetMinEnabled(bool),
    SetMinText(String),
    PickReference(AssemblyConstraintRef),
    Apply,
    Accept,
    AcknowledgeWarning,
    ConflictChoice(GuiConflictChoice),
    OpenDrive(u64),
    DriveSetStart(String),
    DriveSetEnd(String),
    DriveSetPauseDelay(String),
    DriveSetMinimize(bool),
    DriveSetExpanded(bool),
    DriveSetAdaptivity(bool),
    DriveSetCollision(bool),
    DriveSetIncrementMode(DriveIncrementMode),
    DriveSetRepetitionMode(DriveRepetitionMode),
    DriveGoStart,
    DriveGoEnd,
    DrivePlayForward,
    DrivePlayBackward,
    DriveAcknowledgeWarning,
    DriveAccept,
    DriveCancel,
    OpenModify(u64),
    ModifySetText(String),
    ModifyAccept,
    ModifyAcknowledgeWarning,
    ModifyCancel,
    SetSuppressed {
        id: u64,
        suppressed: bool,
    },
    ToggleVisibility(u64),
    ToggleLockRotation(u64),
    OtherHalf {
        id: u64,
        from_occurrence: Option<String>,
    },
    Delete(u64),
    OpenRecover(u64),
    RecoverNext,
    RecoverToggleHighlight,
    RecoverSelectTreatment(GuiRecoverTreatment),
    RecoverFinish,
    RecoverCancel,
    AddWorkPlane {
        base_plane: String,
        offset_mm: f64,
    },
    AddRotationalJoint {
        first: String,
        second: String,
        suppressed: bool,
    },
    SeedInconsistentTransitional {
        first_occ: String,
        second_occ: String,
    },
}

impl GuiAssemblyConstraintAction {
    /// Whether this action is enabled in the current document context.
    pub fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        state.document.is_some()
            && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
            && !state.transaction_open
    }
}
