// SPDX-License-Identifier: GPL-2.0-only
//! Dialogs of multi-step operations whose stage the host owns: Section View, sketch Move, the
//! Create Constraint notice, and the menu of the viewport (#4308).
pub mod constraint_dialog;
pub mod drawing_prompt;
pub mod format_text;
pub(crate) mod inference_scope;
mod marking_flick;
pub(crate) mod precise_input;
pub mod section_view;
pub mod sketch_move;
#[cfg(test)]
mod tests;
pub mod viewport_menu;

use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use oblikovati_command_core::PromptFrequency;

/// A window that a ribbon button opens; the host does not know of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationWindow {
    InferenceScope,
    PreciseInput,
}

/// Frame-local widget state of the operation dialogs.
#[derive(Default)]
pub(crate) struct OperationDialogs {
    section_view: section_view::SectionViewUi,
    constraint: constraint_dialog::ConstraintDialogUi,
    drawing_prompt: drawing_prompt::DrawingPromptUi,
    format_text: format_text::FormatTextUi,
    sketch_move: sketch_move::SketchMoveUi,
    viewport_menu: viewport_menu::ViewportMenuUi,
    inference_scope: inference_scope::InferenceScopeUi,
    precise_input: precise_input::PreciseInputUi,
}

impl OperationDialogs {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.sketch_move.register_dockable(registry)?;
        self.inference_scope.register_dockable(registry)?;
        self.precise_input.register_dockable(registry)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.sketch_move.sync_before_docking(state);
        self.inference_scope.sync_before_docking(state);
        self.precise_input.sync_before_docking(state);
    }

    pub(crate) fn open(&self, window: OperationWindow) {
        match window {
            OperationWindow::InferenceScope => self.inference_scope.open(),
            OperationWindow::PreciseInput => self.precise_input.open(),
        }
    }

    pub(crate) fn draw(
        &mut self,
        ui: &imgui::Ui,
        request: &GuiFrameRequest,
        look: &viewport_menu::ViewportMenuLook<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let state = &request.commands;
        constraint_dialog::draw_tool_aids(ui, request);
        self.section_view.draw(ui, state, actions);
        self.constraint.draw(ui, state, actions);
        self.drawing_prompt.draw(ui, state, actions);
        self.format_text.draw(ui, state, actions);
        self.sketch_move.draw(ui, state, actions);
        self.viewport_menu.draw(ui, state, look, actions);
        self.inference_scope.draw(ui, state, actions);
        self.precise_input.draw(ui, state, actions);
    }
}

pub(crate) fn frequency_label(frequency: PromptFrequency) -> &'static str {
    match frequency {
        PromptFrequency::AlwaysShow => "Always show this message",
        PromptFrequency::OncePerOperation => "Show once per operation",
        PromptFrequency::SuppressForSession => "Suppress for this session",
        PromptFrequency::SuppressPermanently => "Suppress permanently",
    }
}
