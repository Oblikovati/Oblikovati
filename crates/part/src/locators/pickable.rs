// SPDX-License-Identifier: GPL-2.0-only
//! Pick Locator: which locators a click in the view can take (#4405).

use super::{
    LocatorKind,
    cleanup::{is_on, type_of},
    panel::{reset_button, section, switch},
};
use crate::document::PartDocument;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};

const DEVIATION: &str = "Deviation";
const MEASUREMENT: &str = "Measurement";
const OTHERS: &str = "Others";

/// The switch of the panel for the locators of a tool.
fn group_of(kind: LocatorKind) -> &'static str {
    match type_of(kind) {
        "Continuity" | "Deviation" => DEVIATION,
        "Points" => OTHERS,
        _ => MEASUREMENT,
    }
}

impl PartDocument {
    /// The panel that comes before the picks of the tool `command`, with the changed `fields`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let panel = doc.pick_locator_panel("Select.PickLocator", &[]);
    /// assert_eq!(panel.title, "Pick Locator Options");
    /// ```
    pub fn pick_locator_panel(
        &self,
        command: &str,
        fields: &[(String, PanelValue)],
    ) -> PropertyPanelSpec {
        let shown = |group: &str| switch(group, group, is_on(fields, group));
        let mut controls = [MEASUREMENT, OTHERS, DEVIATION].map(shown).to_vec();
        controls.push(reset_button());
        let mut panel = PropertyPanelSpec::new(command, "Pick Locator Options");
        panel.sections = vec![section("types", "Locator Types", controls)];
        panel
    }

    /// The locators that the `fields` of the panel do not exclude.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.pickable_locators(&[]).is_empty());
    /// ```
    pub fn pickable_locators(&self, fields: &[(String, PanelValue)]) -> Vec<u64> {
        let locators = self.extras.locators.iter();
        let taken = locators.filter(|locator| is_on(fields, group_of(locator.kind)));
        taken.map(|locator| locator.id).collect()
    }
}
