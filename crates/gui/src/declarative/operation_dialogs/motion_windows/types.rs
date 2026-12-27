// SPDX-License-Identifier: GPL-2.0-only
//! What the Drive and the Modify windows show, and what the user asks for there.

/// The inputs of Drive as texts with units.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiDriveInputs {
    /// The motion of a joint that moves; a constraint has one parameter.
    pub parameter: usize,
    pub start: String,
    pub end: String,
    pub pause: String,
    /// The increment is the number of steps and not a distance.
    pub counts_steps: bool,
    pub increment: String,
    /// Each repetition also goes back to the start.
    pub returns: bool,
    pub repetitions: String,
    /// Stop when a moved component gets into another one.
    pub finds_collisions: bool,
    pub expanded: bool,
}

/// The Drive window of one relationship.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiDriveWindow {
    pub name: String,
    pub is_joint: bool,
    pub parameters: Vec<String>,
    pub inputs: GuiDriveInputs,
    pub position: String,
    pub is_playing: bool,
    pub can_accept: bool,
    pub refusal: String,
}

/// One value of the Modify window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiModifyField {
    pub caption: String,
    pub text: String,
    /// The text is not a value of the correct unit.
    pub is_wrong: bool,
}

/// The Modify window of one relationship.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiModifyWindow {
    pub name: String,
    pub is_joint: bool,
    pub fields: Vec<GuiModifyField>,
    pub can_accept: bool,
    pub refusal: String,
}

/// A window that moves the components of one relationship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMotionWindow {
    Drive(GuiDriveWindow),
    Modify(GuiModifyWindow),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiDrivePlay {
    Forward,
    Reverse,
    Stop,
    ToStart,
    ToEnd,
    StepForward,
    StepBack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMotionAction {
    Drive(Box<GuiDriveInputs>),
    Play(GuiDrivePlay),
    /// The new text of one field of Modify.
    Field(usize, String),
    Accept,
    Close,
}
