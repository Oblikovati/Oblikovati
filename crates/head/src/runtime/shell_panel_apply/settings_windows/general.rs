// SPDX-License-Identifier: GPL-2.0-only
//! General Preferences: how many edits the user can undo (#4405).

use super::{Changes, section, text_field};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Tools.GeneralPreferences";
const TITLE: &str = "General Preferences";
pub(super) const UNDO_DEPTH: &str = "Undo Depth";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn general_preferences_panel(&self) -> PropertyPanelSpec {
        let depth = self.workspace.preferences().options.undo_depth;
        let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
        let depth = text_field(UNDO_DEPTH, &depth.to_string());
        panel.sections = vec![section("Undo", vec![depth])];
        panel
    }

    /// The options file keeps the value for the next start.
    pub(super) fn store_general_preferences(&mut self, changes: &Changes) -> Result<(), String> {
        let Some(PanelValue::Text(text)) = changes.get(UNDO_DEPTH) else {
            return Ok(());
        };
        let depth = text.trim().parse();
        let depth = depth.map_err(|_| format!("{UNDO_DEPTH} {text:?}: expected a whole number"))?;
        self.workspace.set_undo_depth(depth)?;
        self.status_message = format!("{UNDO_DEPTH}: {depth}");
        Ok(())
    }
}
