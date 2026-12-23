// SPDX-License-Identifier: GPL-2.0-only
//! Bring the add-in panels of the workspace to the window, and bring the answers back (#4411).

use super::DesktopRuntime;
use oblikovati_command_core::AddInPanelEvent;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give changed panels to the window before it draws, and open a requested help page.
    pub(super) fn refresh_addin_panels(&mut self) {
        if let Some(address) = self.workspace.take_help_address()
            && let Err(cause) = self.frame.opener.open(&address)
        {
            self.status_message = cause;
        }
        let Some((revision, specs)) = self.workspace.addin_panels(&self.frame.addin_panels) else {
            return;
        };
        self.frame.addin_panels = revision;
        if let Err(cause) = self.shell.set_addin_panels(specs) {
            self.status_message = cause;
        }
    }

    pub(super) fn answer_addin_panel(&mut self, event: &AddInPanelEvent) {
        if let Err(cause) = self.workspace.apply_addin_panel_event(event.clone()) {
            self.status_message = cause;
        }
    }
}
