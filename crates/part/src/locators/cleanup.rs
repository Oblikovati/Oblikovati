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

const ONLY_PICKED: &str = "Delete Active Locators";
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
pub(super) fn type_of(kind: LocatorKind) -> &'static str {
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
pub(super) fn is_on(fields: &[(String, PanelValue)], item: &str) -> bool {
    changed_to(fields, item).unwrap_or(true)
}

/// What the user chose for a switch after the last Reset; `None` for a switch without a change.
fn changed_to(fields: &[(String, PanelValue)], item: &str) -> Option<bool> {
    let last_reset = fields.iter().rposition(|(field, _)| field == RESET);
    let changed = &fields[last_reset.map_or(0, |at| at + 1)..];
    let (_, value) = changed.iter().rev().find(|(field, _)| field == item)?;
    match value {
        PanelValue::Toggle(on) => Some(*on),
        _ => None,
    }
}

fn takes_only_picked(fields: &[(String, PanelValue)]) -> bool {
    changed_to(fields, ONLY_PICKED).unwrap_or(false)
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
        let picked = switch(ONLY_PICKED, ONLY_PICKED, takes_only_picked(fields));
        let mut panel = PropertyPanelSpec::new(command, "Delete Locators Options");
        panel.sections = vec![
            section("types", "Locator Types", TYPES.map(shown).to_vec()),
            section(
                "scope",
                "Options",
                vec![picked, shown(EXCLUDE_HIDDEN), reset_button()],
            ),
        ];
        panel
    }

    /// Delete each locator that the `fields` of the panel do not exclude, and return their number.
    /// `picked` has the selected locators, for "Delete Active Locators". The geometry does not
    /// change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.delete_locators(&[], &[]).is_err(), "nothing to delete");
    /// ```
    pub fn delete_locators(
        &mut self,
        fields: &[(String, PanelValue)],
        picked: &[u64],
    ) -> Result<usize, DomainError> {
        let before = self.extras.locators.len();
        let is_in_scope = |id: &u64| !takes_only_picked(fields) || picked.contains(id);
        self.extras
            .locators
            .retain(|locator| !(is_in_scope(&locator.id) && is_deleted(locator, fields)));
        let deleted = before - self.extras.locators.len();
        if deleted == 0 {
            let subject = format!("Nothing to delete: {before} locators");
            return Err(refused(subject, "a visible locator of a chosen type"));
        }
        self.bump_generation();
        Ok(deleted)
    }
}
