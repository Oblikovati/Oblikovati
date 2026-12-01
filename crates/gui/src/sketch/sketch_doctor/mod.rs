// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Diagnostics (Sketch Doctor) GUI state, actions, overlay highlight, and Close Loop menu.
pub(crate) mod panel;

use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::Ui;

/// The five diagnostic test toggles shown in Diagnose Sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchDoctorChecks {
    pub redundant_points: bool,
    pub missing_coincident: bool,
    pub overlapping_curves: bool,
    pub open_loops: bool,
    pub self_intersecting_loops: bool,
}

impl Default for GuiSketchDoctorChecks {
    fn default() -> Self {
        Self::all()
    }
}

impl GuiSketchDoctorChecks {
    /// All five diagnostic tests enabled (initial default each time Diagnose Sketch opens).
    pub const fn all() -> Self {
        Self {
            redundant_points: true,
            missing_coincident: true,
            overlapping_curves: true,
            open_loops: true,
            self_intersecting_loops: true,
        }
    }
}

/// Diagnostic finding category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchDoctorKind {
    SelfIntersectingLoop,
    OverlappingCurves,
    OpenLoop,
    MissingCoincident,
    RedundantPoint,
}

impl GuiSketchDoctorKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::SelfIntersectingLoop => "Self-intersecting loop",
            Self::OverlappingCurves => "Overlapping curves",
            Self::OpenLoop => "Open loop",
            Self::MissingCoincident => "Missing coincident constraint",
            Self::RedundantPoint => "Redundant point",
        }
    }
}

/// Available treatment paths in the Treat wizard stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchDoctorTreatment {
    CloseLoop,
    EditSketch,
}

impl GuiSketchDoctorTreatment {
    pub const fn label(self) -> &'static str {
        match self {
            Self::CloseLoop => "Close Loop",
            Self::EditSketch => "Edit Sketch",
        }
    }
}

/// Wizard stage of Sketch Diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchDoctorStage {
    Select,
    Examine,
    Treat,
}

/// One diagnostic finding presented in the problem tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchDoctorFinding {
    pub id: usize,
    pub kind: GuiSketchDoctorKind,
    pub label: String,
    pub explanation: String,
    pub treatments: Vec<GuiSketchDoctorTreatment>,
}

/// Sub-dialog currently open over Sketch Diagnostics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchDoctorModal {
    DiagnoseOptions(GuiSketchDoctorChecks),
    ReturnToSketchEnvironment,
}

/// Snapshot of the active Sketch Diagnostics wizard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchDoctorPanel {
    pub stage: GuiSketchDoctorStage,
    pub findings: Vec<GuiSketchDoctorFinding>,
    pub selected_finding: Option<usize>,
    pub highlighted: bool,
    pub selected_treatment: Option<GuiSketchDoctorTreatment>,
    pub modal: Option<GuiSketchDoctorModal>,
}

/// Snapshot of the active Close Loop workflow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCloseLoopPanel {
    pub instruction_open: bool,
    pub selected_curve_count: usize,
}

/// Projected viewport-space geometry for the green diagnostic highlight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchDoctorHighlight {
    pub sketch_polylines: Vec<Vec<[f64; 2]>>,
    pub sketch_crossings: Vec<[f64; 2]>,
    pub screen_polylines: Vec<Vec<[i32; 2]>>,
    pub screen_crossings: Vec<[i32; 2]>,
}

/// Combined Sketch Diagnostics and Close Loop GUI snapshot in `GuiCommandState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchDoctorState {
    pub panel: Option<GuiSketchDoctorPanel>,
    pub close_loop: Option<GuiCloseLoopPanel>,
    pub highlight: Option<GuiSketchDoctorHighlight>,
}

/// Actions dispatched by Sketch Diagnostics and Close Loop UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchDoctorAction {
    Open,
    OpenDiagnoseOptions,
    SetChecks(GuiSketchDoctorChecks),
    RunDiagnosis,
    CancelDiagnoseOptions,
    SelectFinding(usize),
    SetHighlighted(bool),
    NextStage,
    PrevStage,
    SelectTreatment(GuiSketchDoctorTreatment),
    Finish,
    AcknowledgeReturnToSketch,
    Cancel,
    StartCloseLoopDirect,
    AcknowledgeCloseLoop,
    AcceptCloseLoop,
    CancelCloseLoop,
}

impl GuiSketchDoctorAction {
    pub fn enabled(self, state: &GuiCommandState) -> bool {
        match self {
            Self::Open | Self::StartCloseLoopDirect => {
                state.sketch_at_ready && !state.transaction_open
            }
            Self::AcknowledgeCloseLoop | Self::AcceptCloseLoop | Self::CancelCloseLoop => {
                state.sketch_doctor.close_loop.is_some()
            }
            _ => state.sketch_doctor.panel.is_some(),
        }
    }
}

const CLOSE_LOOP_MENU: &str = "##close-loop-command-menu";
const HIGHLIGHT_GREEN: [f32; 4] = [0.10, 0.85, 0.25, 1.0];

/// Render the vivid green diagnostic highlight over the sketch viewport.
pub(crate) fn draw_highlight_overlay(ui: &Ui, request: &GuiFrameRequest) {
    let Some(highlight) = request.commands.sketch_doctor.highlight.as_ref() else {
        return;
    };
    let draw = ui.get_background_draw_list();
    for polyline in &highlight.screen_polylines {
        for pair in polyline.windows(2) {
            draw.add_line(
                [pair[0][0] as f32, pair[0][1] as f32],
                [pair[1][0] as f32, pair[1][1] as f32],
                HIGHLIGHT_GREEN,
            )
            .thickness(3.0)
            .build();
        }
    }
    for crossing in &highlight.screen_crossings {
        draw.add_circle(
            [crossing[0] as f32, crossing[1] as f32],
            6.5,
            HIGHLIGHT_GREEN,
        )
        .thickness(2.5)
        .build();
    }
}

/// Render the Close Loop row in the sketch curve context menu when applicable.
pub(crate) fn close_loop_context_row(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if state
        .sketch_context
        .as_ref()
        .is_some_and(|context| context.close_loop)
    {
        let action = GuiShellAction::SketchDoctor(GuiSketchDoctorAction::StartCloseLoopDirect);
        if ui
            .menu_item_config("Close Loop")
            .enabled(action.enabled(state))
            .build()
        {
            actions.push(action);
        }
    }
}

/// Render the active Close Loop right-click marking/context menu.
pub(crate) fn close_loop_command_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(close_loop) = state.sketch_doctor.close_loop.as_ref() else {
        return;
    };
    if close_loop.instruction_open {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(CLOSE_LOOP_MENU);
    }
    let Some(_popup) = ui.begin_popup(CLOSE_LOOP_MENU) else {
        return;
    };
    if ui.menu_item("OK") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::AcceptCloseLoop,
        ));
    }
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::CancelCloseLoop,
        ));
    }
}
