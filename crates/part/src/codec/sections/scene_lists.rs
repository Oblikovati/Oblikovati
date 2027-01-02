// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level sections for the folders of the layers, the selection sets and the
//! construction plane (#4405).
//!
//! The first files had these values as JSON text or as a word in attributes of the document. Such a
//! file is read one time: the value goes into its field, and the attribute goes away.

use super::*;
use crate::document::{
    OpenedFileNote, PartExtras,
    old_attributes::{OLD_CONSTRUCTION_PLANE, OLD_LAYER_FOLDERS, OLD_SELECTION_SETS, OldAttribute},
};
use oblikovati_api::types::VariantValue;
use oblikovati_foundation::DocumentAttributes;
use serde::{Serialize, de::DeserializeOwned};

const FOLDERS: &str = "layerFolders";
const SETS: &str = "selectionSets";
const PLANE: &str = "constructionPlane";

fn refused(
    name: &str,
    value: impl std::fmt::Debug,
    cause: impl std::fmt::Display,
) -> PackageCodecError {
    PackageCodecError(format!(
        "{name} {value:?}: expected its saved form: {cause}"
    ))
}

impl DocumentPackage {
    fn scene_section<T: DeserializeOwned>(
        &self,
        name: &str,
    ) -> Result<Option<T>, PackageCodecError> {
        let Some(section) = self.root().get(name).filter(|it| !it.is_null()) else {
            return Ok(None);
        };
        let read = serde_yaml_ng::from_value(section.clone());
        read.map(Some)
            .map_err(|cause| refused(name, section, cause))
    }

    fn set_scene_section<T: Serialize>(
        &mut self,
        name: &str,
        value: Option<&T>,
    ) -> Result<(), PackageCodecError> {
        let Some(value) = value else {
            self.root_mut().remove(name);
            return Ok(());
        };
        let value =
            serde_yaml_ng::to_value(value).map_err(|cause| refused(name, "value", cause))?;
        self.root_mut().insert(name.into(), value);
        Ok(())
    }

    /// Read the three sections. A file without them has no folder, no set and no plane.
    pub(crate) fn restore_scene_lists(
        &self,
        extras: &mut PartExtras,
    ) -> Result<(), PackageCodecError> {
        extras.layer_folders = self.scene_section(FOLDERS)?.unwrap_or_default();
        extras.selection_sets = self.scene_section(SETS)?.unwrap_or_default();
        extras.construction_plane = self.scene_section(PLANE)?;
        Ok(())
    }

    /// Write the three sections, or remove those without a value.
    pub(crate) fn with_scene_lists(
        mut self,
        extras: &PartExtras,
    ) -> Result<Self, PackageCodecError> {
        let (folders, sets) = (&extras.layer_folders, &extras.selection_sets);
        self.set_scene_section(FOLDERS, (!folders.is_empty()).then_some(folders))?;
        self.set_scene_section(SETS, (!sets.is_empty()).then_some(sets))?;
        self.set_scene_section(PLANE, extras.construction_plane.as_ref())?;
        Ok(self)
    }
}

/// Move the values of an old file from the attributes into the fields. A field with a value wins. A
/// damaged text stays in its attribute, and the user gets a note: the part must open also without
/// this value.
pub(crate) fn adopt_scene_attributes(attributes: &mut DocumentAttributes, extras: &mut PartExtras) {
    let notes = &mut extras.opened_file_notes;
    let mut old = OldValues { attributes, notes };
    let is_empty = extras.layer_folders.is_empty();
    if let Some(folders) = old.take(OLD_LAYER_FOLDERS, is_empty, from_json) {
        extras.layer_folders = folders;
    }
    let is_empty = extras.selection_sets.is_empty();
    if let Some(sets) = old.take(OLD_SELECTION_SETS, is_empty, from_json) {
        extras.selection_sets = sets;
    }
    let is_empty = extras.construction_plane.is_none();
    if let Some(plane) = old.take(OLD_CONSTRUCTION_PLANE, is_empty, |it| Ok(it.to_owned())) {
        extras.construction_plane = Some(plane);
    }
}

fn from_json<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|cause| cause.to_string())
}

struct OldValues<'a> {
    attributes: &'a mut DocumentAttributes,
    notes: &'a mut Vec<OpenedFileNote>,
}

impl OldValues<'_> {
    /// The value of `attribute`, which then goes away. Nothing when the file does not have it, when
    /// it is damaged, or when the field has a value, thus `is_empty` is false.
    fn take<T>(
        &mut self,
        attribute: OldAttribute,
        is_empty: bool,
        read: impl FnOnce(&str) -> Result<T, String>,
    ) -> Option<T> {
        let stored = attribute.read(self.attributes)?;
        let found = is_empty.then(|| read_text(&stored, read));
        let (text, cause) = match found.transpose() {
            Ok(value) => {
                attribute.remove(self.attributes);
                return value;
            }
            Err(damage) => damage,
        };
        let note = OpenedFileNote::unread_value(attribute.value, text, cause);
        self.notes.push(note);
        None
    }
}

/// The error has the stored text and the cause.
fn read_text<T>(
    stored: &VariantValue,
    read: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, (String, String)> {
    match stored {
        VariantValue::String(text) => read(text).map_err(|cause| (text.clone(), cause)),
        other => Err((format!("{other:?}"), "expected a text".into())),
    }
}

#[cfg(test)]
#[path = "scene_lists_tests.rs"]
mod tests;
