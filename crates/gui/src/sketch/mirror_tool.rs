// SPDX-License-Identifier: GPL-2.0-only
//! The 2D Sketch Mirror dockable tool window, selection stages, and Self Symmetric option.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(crate) const MIRROR_WINDOW_TITLE: &str = "Mirror###sketch-mirror";

/// One stage of a 2D Sketch Mirror command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchMirrorStage {
    Select,
    MirrorLine,
}

/// Current 2D Sketch Mirror stage, selection counts, and option availability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchMirrorStatus {
    pub stage: GuiSketchMirrorStage,
    pub selection_count: usize,
    pub has_mirror_line: bool,
    pub apply_enabled: bool,
    pub self_symmetric_available: bool,
    pub self_symmetric: bool,
}

/// Control the current 2D Sketch Mirror command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchMirrorAction {
    Start,
    Select,
    ChooseMirrorLine,
    SetSelfSymmetric(bool),
    Apply,
    Done,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_mirror else {
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        MIRROR_WINDOW_TITLE,
        [1100., 250.],
        [280., 185.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(
        ui,
        MIRROR_WINDOW_TITLE,
        &mut open,
    )
    .build(|| {
        ui.text(match status.stage {
            GuiSketchMirrorStage::Select => "Select geometry to mirror",
            GuiSketchMirrorStage::MirrorLine => "Select mirror line",
        });
        let select_label = if status.selection_count == 0 {
            "Select".to_string()
        } else {
            format!("Select ({})", status.selection_count)
        };
        if ui.button(&select_label) {
            actions.push(GuiShellAction::SketchMirror(GuiSketchMirrorAction::Select));
        }
        ui.same_line();
        let line_label = if status.has_mirror_line {
            "Mirror Line (1)"
        } else {
            "Mirror Line"
        };
        if ui.button(line_label) {
            actions.push(GuiShellAction::SketchMirror(
                GuiSketchMirrorAction::ChooseMirrorLine,
            ));
        }
        let mut self_sym = status.self_symmetric;
        let sym_disabled = ui.begin_disabled(!status.self_symmetric_available);
        if ui.checkbox("Self Symmetric", &mut self_sym) {
            actions.push(GuiShellAction::SketchMirror(
                GuiSketchMirrorAction::SetSelfSymmetric(self_sym),
            ));
        }
        drop(sym_disabled);
        let apply = GuiShellAction::SketchMirror(GuiSketchMirrorAction::Apply);
        let apply_disabled = ui.begin_disabled(!apply.enabled(state));
        if ui.button("Apply") {
            actions.push(apply);
        }
        drop(apply_disabled);
        ui.same_line();
        if ui.button("Done") {
            actions.push(GuiShellAction::SketchMirror(GuiSketchMirrorAction::Done));
        }
    });
    if !open {
        actions.push(GuiShellAction::SketchMirror(GuiSketchMirrorAction::Done));
    }
}
