// SPDX-License-Identifier: GPL-2.0-only
//! Public frame request and output packet types for `GuiFrameEngine`.

use crate::{
    GuiCommandState, GuiFrame, GuiFrameActivity, GuiInputCapture, GuiInputEvent, GuiShellAction,
};

#[derive(Clone, Debug)]
pub struct GuiFrameRequest {
    pub extent: [u32; 2],
    pub events: Vec<GuiInputEvent>,
    pub commands: GuiCommandState,
    pub status: Option<String>,
    pub delta_seconds: f32,
    pub framebuffer_scale: [f32; 2],
}

/// A request from the application window controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiWindowAction {
    Minimize,
    ToggleMaximize,
    Move,
}

#[derive(Clone, Debug)]
pub struct GuiWindowControls {
    pub bounds: [[f32; 4]; 3],
    pub focused: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct GuiFrameOutput {
    pub window_action: Option<GuiWindowAction>,
    pub window_controls: GuiWindowControls,
    pub close_prompt: Option<crate::GuiClosePrompt>,
    pub accessible_widgets: Vec<crate::GuiAccessibleWidget>,
    pub accessibility_popup_active: bool,
    pub draws: GuiFrame,
    pub actions: Vec<GuiShellAction>,
    pub declarative_events: Vec<crate::DeclarativeGuiEvent>,
    pub parameter_actions: Vec<crate::GuiParameterAction>,
    /// The labels and marks of the open sketch, in the order that they are drawn.
    pub sketch_marks: Vec<crate::GuiSketchMark>,
    pub extrude_profile_target: Option<crate::GuiExtrudeProfilePick>,
    pub capture: GuiInputCapture,
    pub sketch_double_click: bool,
    pub activity: GuiFrameActivity,
    /// The unobstructed document area in framebuffer pixels, if it has positive size.
    pub document_area: Option<[u32; 4]>,
    /// The document windows that share the document area; empty while one window fills it.
    pub window_tiles: Vec<crate::GuiWindowTile>,
}
