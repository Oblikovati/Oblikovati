// SPDX-License-Identifier: GPL-2.0-only
//! Export Objects: which objects of the part another document gets from it (#4424).
//!
//! The part stores only a status that is not the default of the category of the object.

mod editor;
mod objects;

use crate::{
    PartDocument,
    document_editor::{EditorTool, EditorValues},
    eval::EvaluatedPart,
};
use editor::ExportObjects;
use oblikovati_command_core::{InteractiveTool, PanelValue};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const COMMAND: &str = "Manage.ExportObjects";

impl PartDocument {
    pub(crate) fn export_objects_editor(
        &self,
        evaluated: &EvaluatedPart,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        let objects = self.exportable_objects(evaluated)?;
        Ok(Box::new(EditorTool(ExportObjects::new(objects))))
    }

    /// Replace the status of the objects that the editor showed; others keep their status.
    pub(crate) fn adopt_export_status(&mut self, values: &EditorValues) -> Result<(), DomainError> {
        let mut statuses = self.extras.export_objects.clone();
        for (key, value) in values {
            let (PanelValue::Toggle(exported), Some(standard)) =
                (value, objects::default_status(key))
            else {
                return Err(DomainError::Validation {
                    subject: format!("export status {key:?} {value:?}"),
                    expected: "an object key with a category, and true or false".into(),
                });
            };
            match *exported == standard {
                true => statuses.remove(key),
                false => statuses.insert(key.clone(), *exported),
            };
        }
        self.set_export_objects(statuses);
        Ok(())
    }

    /// The solids that a derived part must not get, by their reference key.
    pub(crate) fn withheld_solids(&self) -> BTreeSet<String> {
        let statuses = self.extras.export_objects.iter();
        let withheld = statuses.filter(|(_, exported)| !**exported);
        let keys = withheld.filter_map(|(key, _)| key.strip_prefix(objects::SOLID));
        keys.map(str::to_owned).collect()
    }

    pub(crate) fn export_objects(&self) -> &BTreeMap<String, bool> {
        &self.extras.export_objects
    }
}
