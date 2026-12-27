// SPDX-License-Identifier: GPL-2.0-only
//! Pan, Zoom, and Orbit as commands: the navigation bar runs them, and a key such as F2 runs
//! one only while the user holds it (#4395).

use super::super::DesktopRuntime;
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{GuiNavigationMode, GuiSheetDrag, GuiShellAction, GuiViewCommand};
use oblikovati_viewport::ViewportPhysicalKey;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Pan and Zoom on a sheet; `false` when the command is for the view of a model.
    pub(in crate::runtime) fn steer_sheet(&mut self, action: &GuiShellAction) -> bool {
        let GuiShellAction::ViewCommand(GuiViewCommand::Navigate(Some(mode))) = action else {
            return false;
        };
        let drag = match mode {
            GuiNavigationMode::Pan => GuiSheetDrag::Pan,
            GuiNavigationMode::Zoom => GuiSheetDrag::Zoom,
            _ => return false,
        };
        if self.workspace.active_document().map(|it| it.kind()) != Some(DocumentKind::Drawing) {
            return false;
        }
        self.frame.sheet_tool.drag = Some(drag);
        self.status_message = mode.prompt().to_owned();
        true
    }

    /// End Pan or Zoom on a sheet; the command that ran before continues with its clicks.
    pub(in crate::runtime) fn end_sheet_drag(&mut self) -> bool {
        if self.frame.sheet_tool.drag.take().is_none() {
            return false;
        }
        self.status_message = "Ready".into();
        self.show_sheet_prompt();
        true
    }

    /// Refuse a command of the navigation bar when no model view can follow it.
    pub(in crate::runtime) fn require_model_view(
        &self,
        action: &GuiShellAction,
    ) -> Result<(), String> {
        let GuiShellAction::ViewCommand(GuiViewCommand::Navigate(Some(mode))) = action else {
            return Ok(());
        };
        match self.workspace.active_document().map(|it| it.kind()) {
            None => Err(format!("{mode:?}: expected an open document, got none")),
            Some(DocumentKind::Drawing) => Err(format!(
                "{mode:?}: expected a model view, got a drawing; a sheet has Pan and Zoom"
            )),
            Some(_) => Ok(()),
        }
    }

    /// Remember the key that started a command which runs only while the user holds the key.
    pub(in crate::runtime) fn hold_view_command(&mut self, key: ViewportPhysicalKey) {
        self.frame.navigation.held_key = Some(key);
    }

    /// End the held command when its key goes up. The modifiers can be different by then, thus
    /// the router cannot find the binding again.
    pub(in crate::runtime) fn release_view_key(&mut self, key: ViewportPhysicalKey) -> bool {
        self.frame.navigation.held_key == Some(key) && self.end_held_view_command()
    }

    /// End the held command; a window that loses the focus gets no release of the key.
    pub(in crate::runtime) fn end_held_view_command(&mut self) -> bool {
        if self.frame.navigation.held_key.take().is_none() {
            return false;
        }
        self.end_sheet_drag();
        let end = GuiShellAction::ViewCommand(GuiViewCommand::Navigate(None));
        self.shell.request_action(end);
        true
    }
}
