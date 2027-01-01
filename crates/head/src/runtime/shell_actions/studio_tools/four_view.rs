// SPDX-License-Identifier: GPL-2.0-only
//! Four View: the top, the front, the right, and the perspective of one document (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiShellAction, GuiWindowArrangement};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.FourView";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The GUI owns the arrangement of the windows, and takes it with its next frame.
    pub(super) fn show_four_views(&mut self) -> Result<(), String> {
        self.change_window(|workspace| {
            let opened = workspace.open_four_views();
            opened.map_err(|cause| cause.to_string())
        })?;
        let arrangement = GuiWindowArrangement::FourView;
        self.shell
            .request_action(GuiShellAction::ArrangeWindows(arrangement));
        self.status_message = "Four View is on. Restore All shows one window again.".into();
        Ok(())
    }
}
