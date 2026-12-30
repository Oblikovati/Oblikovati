// SPDX-License-Identifier: GPL-2.0-only
//! The values that the user accepted before in the fields of a feature (#4432). The menu of a
//! field shows them again.

use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use std::collections::BTreeMap;

/// The menu must stay short enough to read.
const MOST_VALUES: usize = 5;

/// The accepted values of each field of one panel, the last one first.
pub(super) type FieldValues = BTreeMap<String, Vec<String>>;

/// The accepted values in the panels of all features, until the application closes.
#[derive(Default)]
pub(super) struct RecentValues {
    panels: BTreeMap<String, FieldValues>,
}

impl super::GenericPropertyPanel {
    /// Keep the values of the panel for the menus of its fields. A click in the view can finish a
    /// command without OK.
    ///
    /// # Example
    /// ```
    /// let mut panel = oblikovati_gui::GenericPropertyPanel::default();
    /// panel.keep_recent_values();
    /// assert!(!panel.is_open());
    /// ```
    pub fn keep_recent_values(&mut self) {
        if let Some(spec) = self.spec.as_ref() {
            self.recent.keep(spec);
        }
    }
}

impl RecentValues {
    pub(super) fn of(&self, spec: &PropertyPanelSpec) -> Option<&FieldValues> {
        self.panels.get(&spec.command_id)
    }

    /// Keep the values of an accepted panel. A field without a menu cannot show them again.
    pub(super) fn keep(&mut self, spec: &PropertyPanelSpec) {
        let fields = self.panels.entry(spec.command_id.clone()).or_default();
        for control in spec.sections.iter().flat_map(|section| &section.controls) {
            if let PanelControlSpec::QuantityInput {
                id,
                expression,
                parameter_menu: true,
                ..
            } = control
                && !spec.refused_fields.contains(id)
            {
                put_first(fields.entry(id.clone()).or_default(), expression.trim());
            }
        }
    }
}

fn put_first(values: &mut Vec<String>, value: &str) {
    if value.is_empty() {
        return;
    }
    values.retain(|it| it != value);
    values.insert(0, value.to_owned());
    values.truncate(MOST_VALUES);
}

#[cfg(test)]
mod tests;
