// SPDX-License-Identifier: GPL-2.0-only
//! The Copy tool's current selection, options, and canvas-pick stage.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// One stage of a canvas copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchCopyStage {
    Geometry,
    Base,
    Target,
}

/// Current copy stage and dialog settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchCopyStatus {
    pub stage: GuiSketchCopyStage,
    pub selection_count: usize,
    pub optimize_single: bool,
    pub clipboard: bool,
    pub base_generation: u64,
}

/// Control the current Copy command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchCopyAction {
    Start,
    Done,
    Select,
    SetOptimizeSingle(bool),
    SetClipboard(bool),
    ChooseBase,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    precise.sync_copy_context(state.sketch_copy);
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_copy else {
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Copy",
        [1100., 250.],
        [330., 215.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, "Copy", &mut open).build(
        || {
            ui.text(match status.stage {
                GuiSketchCopyStage::Geometry => "Select geometry",
                GuiSketchCopyStage::Base => "Select base point",
                GuiSketchCopyStage::Target => "Select end point",
            });
            if ui.button("Select") {
                actions.push(GuiShellAction::SketchCopy(GuiSketchCopyAction::Select));
            }
            ui.same_line();
            let base = GuiShellAction::SketchCopy(GuiSketchCopyAction::ChooseBase);
            let disabled = ui.begin_disabled(!base.enabled(state));
            if ui.button("Base Point") {
                actions.push(base);
            }
            drop(disabled);
            let mut clipboard = status.clipboard;
            if ui.checkbox("Clipboard", &mut clipboard) {
                actions.push(GuiShellAction::SketchCopy(
                    GuiSketchCopyAction::SetClipboard(clipboard),
                ));
            }
            let mut enabled = precise.copy_option();
            if ui.checkbox("Precise Input", &mut enabled) {
                precise.set_copy_option(enabled);
            }
            let mut optimize = status.optimize_single;
            if ui.checkbox("Optimize for Single Selection", &mut optimize) {
                actions.push(GuiShellAction::SketchCopy(
                    GuiSketchCopyAction::SetOptimizeSingle(optimize),
                ));
            }
            if ui.button("Done") {
                actions.push(GuiShellAction::SketchCopy(GuiSketchCopyAction::Done));
            }
        },
    );
    if !open {
        actions.push(GuiShellAction::SketchCopy(GuiSketchCopyAction::Done));
    }
}
