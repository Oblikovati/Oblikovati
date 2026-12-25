// SPDX-License-Identifier: GPL-2.0-only
//! The parameters of the active document in the menu of each quantity field (#4424).

use super::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the open panel the parameters that a field can name, with their current values. A
    /// parameter without a value cannot give a size, thus the menu does not have it.
    pub(super) fn offer_panel_parameters(&mut self) {
        if !self.shell.property_panel().is_open() {
            return;
        }
        let document = self.workspace.active_document();
        let Some(sheet) = document.and_then(|document| document.parameters()) else {
            return;
        };
        let states = sheet.ids().iter().filter_map(|id| sheet.get(*id));
        let named = states.filter_map(|state| {
            let value = state.current_value()?;
            let text = sheet.units().format_precise(value).ok()?;
            Some((state.name.clone(), value.dimension, text))
        });
        let named = named.collect();
        self.shell.property_panel_mut().offer_parameters(named);
    }
}
