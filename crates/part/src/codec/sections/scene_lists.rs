// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level sections for the folders of the layers, the selection sets and the
//! construction plane (#4405).
//!
//! The first files had these values as JSON text or as a word in attributes of the document. Such a
//! file is read one time: the value goes into its field, and the attribute goes away.

use super::*;
use crate::document::{LayerFolders, PartExtras, SelectionSets};
use oblikovati_api::types::VariantValue;
use oblikovati_foundation::{
    AttributeTarget, DocumentAttributes, ReferenceEnvelope, ReferenceScheme,
};
use serde::{Serialize, de::DeserializeOwned};

const FOLDERS: &str = "layerFolders";
const SETS: &str = "selectionSets";
const PLANE: &str = "constructionPlane";

/// The kind of a reference that means the document itself.
const DOCUMENT_KIND: u32 = 20;

/// The set and the name of an attribute.
type AttributeName = [&'static str; 2];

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

/// Move the values of an old file from the attributes into the fields. A field with a value wins.
pub(crate) fn adopt_scene_attributes(
    attributes: &mut DocumentAttributes,
    extras: &mut PartExtras,
) -> Result<(), PackageCodecError> {
    let folders = take_text(attributes, ["oblikovati.layers", "folders"])?;
    if let Some(text) = folders.filter(|_| extras.layer_folders.is_empty()) {
        extras.layer_folders = read_list::<LayerFolders>(FOLDERS, &text)?;
    }
    let sets = take_text(attributes, ["oblikovati.selection", "sets"])?;
    if let Some(text) = sets.filter(|_| extras.selection_sets.is_empty()) {
        extras.selection_sets = read_list::<SelectionSets>(SETS, &text)?;
    }
    let plane = take_text(attributes, ["oblikovati.view", "constructionPlane"])?;
    extras.construction_plane = extras.construction_plane.take().or(plane);
    Ok(())
}

fn read_list<T: DeserializeOwned>(name: &str, text: &str) -> Result<T, PackageCodecError> {
    serde_json::from_str(text).map_err(|cause| refused(name, text, cause))
}

/// Take an attribute of the document itself away. An attribute of a different type stays, because
/// it is not one of these values.
fn take_text(
    attributes: &mut DocumentAttributes,
    [set, name]: AttributeName,
) -> Result<Option<String>, PackageCodecError> {
    let document = document_target()?;
    let found = attributes
        .get(&document, set, name)
        .map(|it| it.value.clone());
    let Some(VariantValue::String(text)) = found else {
        return Ok(None);
    };
    attributes.remove(&document, set, name);
    let rest = attributes.set(&document, set);
    if rest.is_some_and(|rest| rest.attributes().is_empty()) {
        attributes.remove_set(&document, set);
    }
    Ok(Some(text))
}

fn document_target() -> Result<AttributeTarget, PackageCodecError> {
    let envelope = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 0,
        kind: DOCUMENT_KIND,
        payload: &[],
    };
    let encoded = envelope.encode_current();
    let encoded = encoded.map_err(|cause| refused("document target", DOCUMENT_KIND, cause))?;
    AttributeTarget::from_encoded(&encoded)
        .map_err(|cause| refused("document target", DOCUMENT_KIND, cause))
}

#[cfg(test)]
#[path = "scene_lists_tests.rs"]
mod tests;
