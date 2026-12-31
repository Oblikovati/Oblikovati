// SPDX-License-Identifier: GPL-2.0-only
//! The reason why the values of a panel describe no feature (#4432).

use super::{GenericPropertyPanel, controls};
use oblikovati_foundation::{Diagnostic, Severity};

/// The code of the reason that [`GenericPropertyPanel::set_refusal`] gives.
const REFUSED_INPUT: &str = "panel.refused";

impl GenericPropertyPanel {
    /// Stop OK and Apply with the reason why the values make no feature; `None` permits them again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Surface.BoundaryPatch", "Boundary Patch"));
    /// panel.set_refusal(Some("two curves are no boundary"));
    /// assert!(!panel.active_spec().unwrap().is_valid());
    /// panel.set_refusal(None);
    /// assert!(panel.active_spec().unwrap().is_valid());
    /// ```
    pub fn set_refusal(&mut self, reason: Option<&str>) {
        let Some(spec) = self.spec.as_mut() else {
            return;
        };
        spec.diagnostics.retain(|told| told.code != REFUSED_INPUT);
        if let Some(reason) = reason {
            let refusal = Diagnostic::new(Severity::Error, REFUSED_INPUT, reason);
            controls::push_unique_diagnostic(spec, refusal);
        }
    }

    /// Let the user change the field `id` of the open panel, or only see it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Modify.Fillet", "Fillet"));
    /// panel.set_field_enabled("chain", false);
    /// assert!(panel.active_spec().unwrap().disabled_fields.contains("chain"));
    /// ```
    pub fn set_field_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(spec) = self.spec.as_mut() {
            spec.set_enabled(id, enabled);
        }
    }
}
