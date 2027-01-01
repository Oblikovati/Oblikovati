// SPDX-License-Identifier: GPL-2.0-only
//! Hidden Line: a wireframe in which the faces cover the lines behind them (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_api::types::{SHADED_WITH_EDGES_RENDERING, WIREFRAME_NO_HIDDEN_EDGES};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.HiddenLine";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The second call gives the window the mode that it had before.
    pub(super) fn toggle_hidden_line(&mut self) -> Result<(), String> {
        let window = self.front_window_id();
        let window = window.ok_or("Hidden Line: expected an open document")?;
        let shown = self.workspace.display_mode();
        let modes = &mut self.frame.studio_tools.modes;
        let (next, state) = if shown == WIREFRAME_NO_HIDDEN_EDGES {
            let before = modes.remove(&window);
            (before.unwrap_or(SHADED_WITH_EDGES_RENDERING), "off")
        } else {
            modes.insert(window, shown);
            (WIREFRAME_NO_HIDDEN_EDGES, "on")
        };
        self.workspace.set_display_mode(next);
        self.status_message = format!("Hidden Line is {state}");
        Ok(())
    }
}
