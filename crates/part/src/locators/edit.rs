// SPDX-License-Identifier: GPL-2.0-only
//! Change the options of a locator that the document has (#4405).
//!
//! The changes go on the kept options, because the panel shows some of them with fewer digits.

use super::{
    Locator,
    angular::{NEXT, UNPICK},
    document::refused,
    list_field::PICK,
    pick::ShownLocator,
    surface_curve_panel::{POINT, UNPICK_ALL},
};
use crate::{document::PartDocument, eval::EvaluatedPart};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DomainError;

/// The command, the items, the fields of the panel, and the view direction of a new locator.
pub type LocatorDraft<'a> = (&'a str, &'a [String], &'a [(String, PanelValue)], [f64; 3]);
/// The locator, the changed fields of its panel, and the view direction.
pub type LocatorChange<'a> = (u64, &'a [(String, PanelValue)], [f64; 3]);

impl PartDocument {
    /// The command of the tool that made a locator.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.locator_command(7), None);
    /// ```
    pub fn locator_command(&self, id: u64) -> Option<&'static str> {
        Some(self.locator(id).ok()?.kind.tool().command)
    }

    /// The first item that the user selected for a locator, in the form that
    /// [`Self::add_locator`] takes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.first_locator_item(7), None);
    /// ```
    pub fn first_locator_item(&self, id: u64) -> Option<String> {
        let first = self.locator(id).ok()?.anchors.first()?;
        Some(first.to_string())
    }

    /// The panel of a locator with the `changes` of the user; `None` for a locator without options.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.changed_locator_panel(7, &[]), None);
    /// ```
    pub fn changed_locator_panel(
        &self,
        id: u64,
        changes: &[(String, PanelValue)],
    ) -> Option<PropertyPanelSpec> {
        let locator = self.locator(id).ok()?;
        let units = self.parameters().units();
        let options = locator.options.clone().with_correct(changes, units);
        let tool = locator.kind.tool();
        let mut panel = tool.panel_spec(&options, units, locator.anchors.len())?;
        // The items of a locator do not change here.
        for field in [PICK.id, UNPICK, UNPICK_ALL, POINT, NEXT] {
            panel.set_enabled(field, false);
        }
        Some(panel)
    }

    /// Keep the changed options of a locator. Its name, its items, and its moved labels stay.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.change_locator((7, &[], [0.0, 0.0, -1.0])).is_err());
    /// ```
    pub fn change_locator(&mut self, change: LocatorChange<'_>) -> Result<(), DomainError> {
        let changed = self.changed_locator(change)?;
        *self.locator_mut(change.0)? = changed;
        self.bump_generation();
        Ok(())
    }

    pub(super) fn locator(&self, id: u64) -> Result<&Locator, DomainError> {
        let found = self.extras.locators.iter().find(|locator| locator.id == id);
        found.ok_or_else(|| refused(format!("locator {id}"), "a locator of this part"))
    }

    fn changed_locator(
        &self,
        (id, changes, view): LocatorChange<'_>,
    ) -> Result<Locator, DomainError> {
        let mut locator = self.locator(id)?.clone();
        let units = self.parameters().units();
        locator.options = locator.options.with(changes, view, units)?;
        keep_wanted_items(&mut locator)?;
        Ok(locator)
    }
}

/// The changed options can want fewer items than the locator has, but not more.
pub(super) fn keep_wanted_items(locator: &mut Locator) -> Result<(), DomainError> {
    let tool = locator.kind.tool();
    let (wanted, count) = (
        tool.wanted_slots(&locator.options).len(),
        locator.anchors.len(),
    );
    if count < wanted {
        let subject = format!("{} with {count} selected items", locator.name);
        return Err(refused(subject, &format!("{wanted}; make a new locator")));
    }
    if wanted == 0 || !tool.takes_more(&locator.options) {
        locator.anchors.truncate(wanted);
    }
    Ok(())
}

impl EvaluatedPart {
    /// As `shown_locators_with`, with the changed options of one locator, and then the `new` one of
    /// the running tool. The document stays as it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let change = Some((7, [].as_slice(), [0.0; 3]));
    /// assert!(evaluated.shown_locators_during(&part, (change, None), None).is_err());
    /// ```
    pub fn shown_locators_during(
        &self,
        part: &PartDocument,
        (change, marker): (Option<LocatorChange<'_>>, Option<(u64, f64)>),
        new: Option<LocatorDraft<'_>>,
    ) -> Result<Vec<ShownLocator>, DomainError> {
        let mut shown = self.shown_with_change(part, change, marker)?;
        if let Some((command, anchors, options, view)) = new {
            shown.push(self.preview_locator(part, command, anchors, options, view)?);
        }
        Ok(shown)
    }

    fn shown_with_change(
        &self,
        part: &PartDocument,
        change: Option<LocatorChange<'_>>,
        marker: Option<(u64, f64)>,
    ) -> Result<Vec<ShownLocator>, DomainError> {
        let Some(change) = change else {
            return Ok(self.shown_locators_with(part, marker));
        };
        let changed = part.changed_locator(change)?;
        let is_changed = |locator: &Locator| locator.id == changed.id;
        Ok(self.shown_as(part, |it| is_changed(it).then(|| changed.clone())))
    }
}
