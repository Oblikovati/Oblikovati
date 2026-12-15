// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and action types for Assembly Joints, Drive, Modify, Conflict, and Diagnose.
use crate::declarative::view_models::assembly_dialogs::{
    GuiDriveIncrementMode as DriveIncrementMode, GuiDriveRepetitionMode as DriveRepetitionMode,
};
use crate::declarative::view_models::{
    GuiAssemblyJointType as AssemblyJointType, GuiJointDialogTab as JointDialogTab,
    GuiJointDriveParameter as JointDriveParameter, GuiJointOriginRef as JointOriginRef,
};

/// Canonical ribbon tooltip metadata for Assemble -> Relationships -> Joint.
pub const JOINT_TOOLTIP_TITLE: &str = "Joint";
pub const JOINT_TOOLTIP_BODY_1: &str = "Joints determine component placement and motion.";
pub const JOINT_TOOLTIP_BODY_2: &str =
    "A joint fully defines component range of motion, placement, and behavior.";
pub const JOINT_TOOLTIP_BODY_3: &str = "All joint types except Rigid can be animated.";
pub const JOINT_TOOLTIP_ILLUSTRATION: &str = "[Illustration: two components joining]";
pub const JOINT_TOOLTIP_FOOTER: &str = "Press F1 for more help";

/// Whether the Joint property window is creating a new joint or editing an existing one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiJointMode {
    Place,
    Edit(u64),
}

/// Confirmation prompt kind during joint origin selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiJointPromptKind {
    GroundedFirstComponent,
    AlreadyConnected,
}

/// Solver conflict dialog kind determining available recovery choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiJointConflictKind {
    PlaceOrEdit,
    ProtectLocked,
    UnsuppressConflicting,
}

/// User choice in a joint solver conflict warning dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiJointConflictChoice {
    Edit,
    Cancel,
    Accept,
    Diagnose,
    UndoOperation,
    UndoSuppression,
    Continue,
}

/// Snapshot of the open Place Joint or Edit Joint property window.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiJointDialogSnapshot {
    pub mode: GuiJointMode,
    pub tab: JointDialogTab,
    pub joint_type: AssemblyJointType,
    pub type_dropdown_open: bool,
    pub gap_text: String,
    pub gap_enabled: bool,
    pub gap_invalid: bool,
    pub name_text: String,
    pub suppress: bool,
    pub automatic_playing: bool,
    pub active_selector: u8,
    pub first_origin: Option<JointOriginRef>,
    pub second_origin: Option<JointOriginRef>,
    pub connect_flip: bool,
    pub align_flip: bool,
    pub align_controls_active: bool,
    pub play_control_active: bool,
    pub angular_active: bool,
    pub angular_start_checked: bool,
    pub angular_start_text: String,
    pub angular_end_checked: bool,
    pub angular_end_text: String,
    pub angular_current_text: String,
    pub linear_active: bool,
    pub linear_start_checked: bool,
    pub linear_start_text: String,
    pub linear_end_checked: bool,
    pub linear_end_text: String,
    pub linear_current_text: String,
    pub ok_enabled: bool,
    pub apply_enabled: bool,
    pub status_prompt: String,
    pub status_guidance: String,
    pub translucent_preview: bool,
    pub angular_manipulator_visible: bool,
    pub linear_manipulator_visible: bool,
    pub viewport_angle_annotation: Option<String>,
    pub viewport_linear_annotation: Option<String>,
}

/// Snapshot of the open Joint Drive dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiJointDriveSnapshot {
    pub relationship_id: u64,
    pub relationship_name: String,
    pub joint_type: AssemblyJointType,
    pub available_parameters: Vec<JointDriveParameter>,
    pub selected_parameter: JointDriveParameter,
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
    pub repetition_value_text: String,
    pub avi_rate_text: String,
    pub ok_enabled: bool,
}

/// Snapshot of the floating in-place Joint Modify mini-toolbar.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiJointModifySnapshot {
    pub relationship_id: u64,
    pub joint_type: AssemblyJointType,
    pub show_gap: bool,
    pub gap_text: String,
    pub gap_invalid: bool,
    pub show_angular: bool,
    pub angular_text: String,
    pub angular_invalid: bool,
    pub show_linear: bool,
    pub linear_text: String,
    pub linear_invalid: bool,
    pub accept_enabled: bool,
    pub options_menu_open: bool,
    pub pin_position: bool,
    pub auto_fade: bool,
    pub viewport_angular_annotation: Option<String>,
    pub viewport_linear_annotation: Option<String>,
}

/// Snapshot of a Yes/No confirmation prompt during joint placement.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiJointPromptSnapshot {
    pub kind: GuiJointPromptKind,
    pub message: String,
}

/// Snapshot of an active solver conflict warning dialog for a joint.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiJointConflictSnapshot {
    pub kind: GuiJointConflictKind,
    pub message: String,
}

/// Snapshot of the Relationship Conflict Analysis (Diagnose) window.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiJointDiagnoseSnapshot {
    pub relationship_id: u64,
    pub relationship_name: String,
    pub solve_failed: bool,
    pub suppress_broken_selected: bool,
    pub display_only_conflicting: bool,
    pub tree_entries: Vec<(String, String)>,
}

/// Aggregated assembly joint state projected from `DesktopOwner` into `GuiCommandState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAssemblyJointState {
    pub dialog: Option<GuiJointDialogSnapshot>,
    pub drive: Option<GuiJointDriveSnapshot>,
    pub modify: Option<GuiJointModifySnapshot>,
    pub prompt: Option<GuiJointPromptSnapshot>,
    pub conflict: Option<GuiJointConflictSnapshot>,
    pub diagnose: Option<GuiJointDiagnoseSnapshot>,
    pub tooltip_hovered: bool,
    pub visible_glyphs: Vec<u64>,
}

/// Typed GUI actions dispatched from Joint dialogs, ribbon, and model browser to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAssemblyJointAction {
    OpenPlace,
    OpenEdit(u64),
    RepeatFrom(u64),
    Close,
    SetTooltipHovered(bool),
    SelectTab(JointDialogTab),
    SetTypeDropdownOpen(bool),
    SelectType(AssemblyJointType),
    SetActiveSelector(u8),
    PickOrigin(JointOriginRef),
    SetGapText(String),
    SetName(String),
    SetSuppress(bool),
    SetAutomaticPlaying(bool),
    ToggleConnectFlip,
    ToggleAlignFlip,
    AnimatePreview,
    SetAngularStartChecked(bool),
    SetAngularEndChecked(bool),
    SetAngularStartText(String),
    SetAngularEndText(String),
    SetAngularCurrentText(String),
    SetLinearStartChecked(bool),
    SetLinearEndChecked(bool),
    SetLinearStartText(String),
    SetLinearEndText(String),
    SetLinearCurrentText(String),
    Apply,
    Accept,
    PromptAnswer(bool),
    ConflictChoice(GuiJointConflictChoice),
    DiagnoseSetDisplayOnlyConflicting(bool),
    DiagnoseCancel,
    OpenDrive(u64),
    DriveSelectParameter(JointDriveParameter),
    DriveSetStart(String),
    DriveSetEnd(String),
    DriveSetExpanded(bool),
    DriveSetIncrementMode(DriveIncrementMode),
    DriveSetRepetitionMode(DriveRepetitionMode),
    DrivePlayForward,
    DrivePlayBackward,
    DriveAccept,
    DriveCancel,
    OpenModify(u64),
    ModifySetGap(String),
    ModifySetAngular(String),
    ModifySetLinear(String),
    ModifySetOptionsOpen(bool),
    ModifyAccept,
    ModifyCancel,
    ToggleLock(u64),
    ToggleProtect(u64),
    ToggleSuppress(u64),
    ToggleVisibility(u64),
    OtherHalf {
        id: u64,
        from_occurrence: Option<String>,
    },
}

impl GuiAssemblyJointAction {
    /// Whether this joint action is currently enabled for `state`.
    pub fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        state.document.is_some() && !state.transaction_open
    }
}
