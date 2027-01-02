// SPDX-License-Identifier: GPL-2.0-only
//! The locators of a part document: add, change, and delete (#4405).

use super::{
    Locator, LocatorAnchor, LocatorOptions, LocatorSlot, LocatorTool,
    continuity::{PERSISTENCE, keep_limits},
    list_field::PICK,
    surface_curve_panel::POINT,
    tool_of_command,
};
use crate::document::PartDocument;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;

impl PartDocument {
    /// Add the locator of the tool `command` on `anchors`, such as `vertex:<key>` or
    /// `edge:<key>@0.5`, and return its ID. `view` is the direction in which the user looks; a
    /// locator with projected values keeps it. Each option is a field of the panel of the tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let ends = ["origin/point/center", "point/6"].map(String::from);
    /// let down = [0.0, 0.0, -1.0];
    /// let id = doc.add_locator("Inspect.MeasureDistance", &ends, &[], down).unwrap();
    /// assert_eq!(doc.locator_names(), [(id, "Distance1".to_owned())]);
    /// ```
    pub fn add_locator(
        &mut self,
        command: &str,
        anchors: &[String],
        options: &[(String, PanelValue)],
        view: [f64; 3],
    ) -> Result<u64, DomainError> {
        let locator = self.draft_locator(command, anchors, options, view)?;
        Ok(self.keep_locator(locator))
    }

    /// Add a locator that is complete, and return its ID.
    pub(super) fn keep_locator(&mut self, locator: Locator) -> u64 {
        let id = locator.id;
        self.extras.locators.push(locator);
        self.bump_generation();
        id
    }

    /// Whether the user wants a locator of the tool `command` in the document. The other ones go when
    /// the tool ends.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let off = ("Locator Persistence".to_owned(), PanelValue::Toggle(false));
    /// assert!(doc.keeps_locator("Inspect.SurfaceContinuity", &[]));
    /// assert!(!doc.keeps_locator("Inspect.SurfaceContinuity", &[off]));
    /// ```
    pub fn keeps_locator(&self, command: &str, options: &[(String, PanelValue)]) -> bool {
        let options = LocatorOptions::shown(options, self.parameters().units());
        tool_of_command(command).is_some_and(|tool| tool.kind.shows(&options, PERSISTENCE))
    }

    /// Whether the item `index` of the tool `command` can be the `item` of a row in the browser: a work
    /// feature, or a body such as `body:<key>`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.locator_takes_row(("Inspect.PlaneDeviation", 0), "origin/plane/xy"));
    /// assert!(!doc.locator_takes_row(("Inspect.CurveDeviation", 0), "origin/plane/xy"));
    /// ```
    pub fn locator_takes_row(&self, (command, index): (&str, usize), item: &str) -> bool {
        let options = LocatorOptions::default();
        let slot = tool_of_command(command).and_then(|tool| tool.slot(index, &options));
        match slot.map(|(slot, _)| *slot) {
            Some(LocatorSlot::PlaneOrObject) => {
                item.starts_with("plane/") || item.starts_with("origin/plane/")
            }
            Some(LocatorSlot::SurfaceOrMesh | LocatorSlot::Body) => item.starts_with("body:"),
            _ => false,
        }
    }

    /// The locator that [`Self::add_locator`] adds.
    pub(super) fn draft_locator(
        &self,
        command: &str,
        anchors: &[String],
        options: &[(String, PanelValue)],
        view: [f64; 3],
    ) -> Result<Locator, DomainError> {
        let options = self.kept_options(command, options, view)?;
        let (tool, anchors) = read_request((command, &options), anchors)?;
        Ok(Locator {
            id: self.next_locator_id(),
            name: self.free_locator_name(tool.name),
            kind: tool.kind,
            anchors,
            options,
            hidden: false,
            label_offsets: Default::default(),
        })
    }

    fn kept_options(
        &self,
        command: &str,
        options: &[(String, PanelValue)],
        view: [f64; 3],
    ) -> Result<LocatorOptions, DomainError> {
        let mut options = LocatorOptions::chosen(options, view, self.parameters().units())?;
        if tool_of_command(command).is_some_and(|tool| tool.kind.is_continuity()) {
            keep_limits(&mut options);
        }
        options.choices.remove(PICK.id);
        options.switched.remove(POINT);
        Ok(options)
    }

    pub(super) fn next_locator_id(&self) -> u64 {
        let ids = self.extras.locators.iter().map(|locator| locator.id);
        ids.max().unwrap_or(0) + 1
    }

    pub(super) fn free_locator_name(&self, tool: &str) -> String {
        let locators = &self.extras.locators;
        let is_free = |name: &String| locators.iter().all(|locator| locator.name != *name);
        let mut names = (1..).map(|number| format!("{}{number}", tool.replace(' ', "")));
        names.find(is_free).unwrap_or_default()
    }

    /// The ID and the name of each locator, in the sequence of their creation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.locator_names().is_empty());
    /// ```
    pub fn locator_names(&self) -> Vec<(u64, String)> {
        let locators = self.extras.locators.iter();
        locators
            .map(|locator| (locator.id, locator.name.clone()))
            .collect()
    }

    /// Give the locator a new name. An empty name, or the name of a different locator, is refused.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.rename_locator(7, "wheelbase").is_err());
    /// ```
    pub fn rename_locator(&mut self, id: u64, name: &str) -> Result<(), DomainError> {
        let name = name.trim();
        let mut others = self.extras.locators.iter().filter(|other| other.id != id);
        if name.is_empty() || others.any(|other| other.name == name) {
            let subject = format!("locator name {name:?}");
            return Err(refused(subject, "a name that no other locator has"));
        }
        self.locator_mut(id)?.name = name.to_owned();
        self.bump_generation();
        Ok(())
    }

    /// Move the label `value`, such as "Distance", of a locator `by` a vector in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.move_locator_label(7, "Distance", [1.0, 0.0, 0.0]).is_err());
    /// ```
    pub fn move_locator_label(
        &mut self,
        id: u64,
        value: &str,
        by: [f64; 3],
    ) -> Result<(), DomainError> {
        let offsets = &mut self.locator_mut(id)?.label_offsets;
        let offset = offsets.entry(value.to_owned()).or_default();
        *offset = crate::vec3::add(*offset, by);
        self.bump_generation();
        Ok(())
    }

    /// Show or hide a locator. A hidden one stays in the document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.show_locator(7, false).is_err());
    /// ```
    pub fn show_locator(&mut self, id: u64, shown: bool) -> Result<(), DomainError> {
        self.locator_mut(id)?.hidden = !shown;
        self.bump_generation();
        Ok(())
    }

    /// Delete a locator. The geometry that it measures does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.delete_locator(7).is_err());
    /// ```
    pub fn delete_locator(&mut self, id: u64) -> Result<(), DomainError> {
        self.locator_mut(id)?;
        self.extras.locators.retain(|locator| locator.id != id);
        self.bump_generation();
        Ok(())
    }

    pub(super) fn locator_mut(&mut self, id: u64) -> Result<&mut Locator, DomainError> {
        let mut locators = self.extras.locators.iter_mut();
        let found = locators.find(|locator| locator.id == id);
        found.ok_or_else(|| refused(format!("locator {id}"), "a locator of this part"))
    }
}

fn read_request(
    (command, options): (&str, &LocatorOptions),
    anchors: &[String],
) -> Result<(&'static LocatorTool, Vec<LocatorAnchor>), DomainError> {
    let tool = tool_of_command(command)
        .ok_or_else(|| refused(format!("command {command:?}"), "a tool that measures"))?;
    check_item_count(tool, options, anchors.len())?;
    let anchors = anchors.iter().map(|anchor| anchor.parse());
    Ok((tool, anchors.collect::<Result<_, _>>()?))
}

/// Refuse fewer items than the `tool` needs, and more than it takes.
pub(super) fn check_item_count(
    tool: &LocatorTool,
    options: &LocatorOptions,
    count: usize,
) -> Result<(), DomainError> {
    let wanted = tool.wanted_slots(options).len();
    let is_enough = count == wanted || (wanted > 0 && tool.takes_more(options));
    if !is_enough || count < wanted {
        let subject = format!("{} with {count} selected items", tool.command);
        return Err(refused(subject, &wanted.to_string()));
    }
    Ok(())
}

pub(super) fn refused(subject: String, expected: &str) -> DomainError {
    DomainError::Validation {
        subject,
        expected: expected.into(),
    }
}
