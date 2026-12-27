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
        let toolbars = specs.mini_toolbars.iter();
        let anchored = toolbars.filter_map(|toolbar| {
            let at = toolbar.anchor.as_deref()?;
            Some((toolbar.id.clone(), [at.x, at.y, at.z]))
        });
        self.frame.toolbar_anchors = anchored.collect();
        if let Err(cause) = self.shell.set_addin_panels(specs) {
            self.status_message = cause;
        }
    }

    /// A toolbar with a point of the model follows the camera.
    pub(super) fn place_mini_toolbars(&mut self) {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let anchors = self.frame.toolbar_anchors.iter();
        let pixels = anchors.filter_map(|(id, at)| {
            let pixel = self.current_camera.model_pixel(*at, extent).ok()??;
            Some((id.clone(), pixel))
        });
        self.shell.set_mini_toolbar_pixels(pixels.collect());
    }

    pub(super) fn answer_addin_panel(&mut self, event: &AddInPanelEvent) {
        if let Err(cause) = self.workspace.apply_addin_panel_event(event.clone()) {
            self.status_message = cause;
        }
    }
}
