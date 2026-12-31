// SPDX-License-Identifier: GPL-2.0-only
//! Delete Locators: delete all locators of the chosen types in one step (#4405).

use super::{
    Locator, LocatorKind,
    document::refused,
    panel::{reset_button, section, switch},
};
use crate::document::PartDocument;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DomainError;

const EXCLUDE_HIDDEN: &str = "Exclude Invisible Locators";
const RESET: &str = "reset";
/// The types of the filter in the sequence of the panel.
const TYPES: [&str; 7] = [
    "Distance",
    "Angle",
    "Radius / Curvature",
    "Continuity",
    "Deviation",
    "Annotation",
    "Points",
];

/// The type of the filter that has the locators of a tool.
fn type_of(kind: LocatorKind) -> &'static str {
    match kind {
        LocatorKind::Distance | LocatorKind::ArcLength => "Distance",
        LocatorKind::Angle => "Angle",
        LocatorKind::Radius | LocatorKind::Diameter | LocatorKind::MinMaxCurvature => {
            "Radius / Curvature"
        }
        LocatorKind::SurfaceContinuity | LocatorKind::CurveContinuity => "Continuity",
        LocatorKind::Annotation => "Annotation",
        LocatorKind::ClosestPoint => "Points",
        LocatorKind::Deviation
        | LocatorKind::CurveDeviation
        | LocatorKind::CurveSurfaceDeviation
        | LocatorKind::SurfaceDeviation
        | LocatorKind::PlaneDeviation
        | LocatorKind::MeshDeviation
        | LocatorKind::GapCheck
        | LocatorKind::AngularDeviation => "Deviation",
    }
}

/// Each switch is on until the user changes it. Reset forgets the earlier changes.
fn is_on(fields: &[(String, PanelValue)], item: &str) -> bool {
    let last_reset = fields.iter().rposition(|(field, _)| field == RESET);
    let changed = &fields[last_reset.map_or(0, |at| at + 1)..];
    let value = changed.iter().rev().find(|(field, _)| field == item);
    !matches!(value, Some((_, PanelValue::Toggle(false))))
}

fn is_deleted(locator: &Locator, fields: &[(String, PanelValue)]) -> bool {
    let is_kept_hidden = locator.hidden && is_on(fields, EXCLUDE_HIDDEN);
    !is_kept_hidden && is_on(fields, type_of(locator.kind))
}

impl PartDocument {
    /// The panel of the tool that deletes locators, with the changed `fields`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let panel = doc.delete_locators_panel("Inspect.DeleteLocators", &[]);
    /// assert_eq!(panel.title, "Delete Locators Options");
    /// ```
    pub fn delete_locators_panel(
        &self,
        command: &str,
        fields: &[(String, PanelValue)],
    ) -> PropertyPanelSpec {
        let shown = |item: &str| switch(item, item, is_on(fields, item));
        let mut panel = PropertyPanelSpec::new(command, "Delete Locators Options");
        panel.sections = vec![
            section("types", "Locator Types", TYPES.map(shown).to_vec()),
            section(
                "scope",
                "Options",
                vec![shown(EXCLUDE_HIDDEN), reset_button()],
            ),
        ];
        panel
    }

    /// Delete each locator that the `fields` of the panel do not exclude, and return their number. The
    /// geometry does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.delete_locators(&[]).is_err(), "nothing to delete");
    /// ```
    pub fn delete_locators(
        &mut self,
        fields: &[(String, PanelValue)],
    ) -> Result<usize, DomainError> {
        let before = self.extras.locators.len();
        self.extras
            .locators
            .retain(|locator| !is_deleted(locator, fields));
        let deleted = before - self.extras.locators.len();
        if deleted == 0 {
            let subject = format!("Nothing to delete: {before} locators");
            return Err(refused(subject, "a visible locator of a chosen type"));
        }
        self.bump_generation();
        Ok(deleted)
    }
}
