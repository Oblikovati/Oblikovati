// SPDX-License-Identifier: GPL-2.0-only
//! The components of an assembly whose folder moved. The `references` section of the file has the
//! path of each component from the folder of the assembly, beside the full path. When the assembly
//! opens in a different folder, its components come from there. The Go application writes and reads
//! the same section (#750).

use crate::{
    session::OpenDocument,
    types::{CameraState, WorkspaceError},
    workspace::Workspace,
    workspace_io::{decode_document, decode_raw_or_ipt},
};
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::{DocumentFiles, RawDocumentPackage};
use serde_yaml_ng::{Mapping, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

pub(crate) const REFERENCES: &str = "references";
const FULL: &str = "fullFileName";
const RELATIVE: &str = "relativeFileName";
const LOCATION: &str = "locationType";
const OWNER_DIRECTORY: &str = "ownerDirectory";
/// The bill of materials puts this between the components of a row on a deeper level.
const LEVELS: &str = " | ";

/// What a file tells of one component.
pub(crate) struct Reference {
    name: String,
    relative: Option<String>,
    is_missing: bool,
}

impl Reference {
    /// The row for the file, with what the `old` row tells of the same component.
    fn row(self, mut old: Mapping) -> Mapping {
        old.insert(FULL.into(), self.name.into());
        // A missing component can come to the folder later, thus its path from the folder stays.
        if !self.is_missing {
            old.remove(RELATIVE);
            old.remove(LOCATION);
        }
        if let Some(relative) = self.relative {
            old.insert(RELATIVE.into(), relative.into());
            old.insert(LOCATION.into(), OWNER_DIRECTORY.into());
        }
        old
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The document with the content `bytes` of the file at `path`. The components of a moved
    /// assembly have their new paths.
    pub(crate) fn decode_file(
        &mut self,
        id: DocumentId,
        (path, bytes): (&Path, &[u8]),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<(OpenDocument, Option<(CameraState, ProjectionTypeEnum)>), WorkspaceError> {
        let mut package = decode_raw_or_ipt(bytes)?;
        if let Some(folder) = path.parent() {
            follow_folder(&mut package, folder, &mut self.files);
        }
        let undo = self.state.preferences.options.undo_depth;
        let content = (bytes, &package);
        decode_document(id, content, path.to_path_buf(), version, guids, undo)
    }

    /// The rows of the `references` section for a file in the folder of `destination`.
    pub(crate) fn component_references(
        &mut self,
        id: DocumentId,
        destination: &Path,
    ) -> Result<Option<Vec<Reference>>, WorkspaceError> {
        let Some(assembly) = self.state.require_document(id)?.as_assembly() else {
            return Ok(None);
        };
        let saved = self.files.save_path(destination).ok();
        let folder = saved.as_deref().and_then(Path::parent);
        let rows = assembly.document().occurrences().iter();
        let names: BTreeSet<&str> = rows.filter_map(|row| row.component_reference()).collect();
        let files = &mut self.files;
        let rows = names.into_iter().map(|name| reference(name, folder, files));
        Ok(Some(rows.collect()))
    }
}

fn reference<F: DocumentFiles>(name: &str, folder: Option<&Path>, files: &mut F) -> Reference {
    // One file can have several spellings of its path; the folder has the canonical one.
    let rooted = Path::new(name).has_root();
    let known = rooted.then(|| files.canonical_path(name.as_ref()).ok());
    let found = known.flatten();
    let inside = folder.zip(found.as_deref());
    Reference {
        name: name.to_owned(),
        relative: inside.and_then(|(folder, file)| path_from_folder(file, folder)),
        is_missing: found.is_none(),
    }
}

fn path_from_folder(file: &Path, folder: &Path) -> Option<String> {
    let inside = file.strip_prefix(folder).ok()?;
    let parts = inside.components().map(|part| match part {
        Component::Normal(name) => name.to_str(),
        _ => None,
    });
    let parts: Vec<&str> = parts.collect::<Option<_>>()?;
    // All systems read a slash, but only Windows reads a backslash.
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Replace the section. What a row of the old section tells of the same file stays.
pub(crate) fn write_references(package: &mut RawDocumentPackage, components: Vec<Reference>) {
    let old = package.root_mut().remove(REFERENCES);
    let old = old.as_ref().and_then(Value::as_sequence);
    let rows = components.into_iter().map(|component| {
        let mut old = old.into_iter().flatten().filter_map(Value::as_mapping);
        let known = old.find(|row| text_of(row, FULL) == Some(component.name.as_str()));
        component.row(known.cloned().unwrap_or_default())
    });
    let rows: Vec<Value> = rows.map(Value::Mapping).collect();
    if !rows.is_empty() {
        package.root_mut().insert(REFERENCES.into(), rows.into());
    }
}

fn text_of<'a>(row: &'a Mapping, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str)
}

/// Give each component that moved with the assembly its path in `folder`. A component that is not
/// in `folder` keeps its path. A part also has records, but its features name their sources too, thus
/// a change of the records alone would break the link between them.
pub(crate) fn follow_folder<F: DocumentFiles>(
    package: &mut RawDocumentPackage,
    folder: &Path,
    files: &mut F,
) {
    if !matches!(
        package.manifest().document_kind(),
        Ok(DocumentKind::Assembly)
    ) {
        return;
    }
    let places = SavedPlaces::read(package);
    if !places.is_only(&comparable(&folder.to_string_lossy())) {
        rename_moved(package, |name| places.moved(name, folder, files));
    }
}

fn rename_moved(package: &mut RawDocumentPackage, mut find: impl FnMut(&str) -> Option<String>) {
    // A component can have many copies, and a file on a network is slow to find.
    let mut known = BTreeMap::new();
    let mut moved = |name: &str| {
        let new = known.entry(name.to_owned());
        new.or_insert_with_key(|name| find(name)).clone()
    };
    if let Some(model) = package.root_mut().get_mut("model") {
        rename_all(model.get_mut("occurrences"), "component", &mut moved);
        rename_bill_rows(model, &mut moved);
    }
    rename_all(package.root_mut().get_mut(REFERENCES), FULL, &mut moved);
}

/// The places of the components when the assembly was saved.
struct SavedPlaces {
    /// The path from the folder of the assembly, by the full path.
    relative: BTreeMap<String, String>,
    /// The folders of the assembly, as the full paths of its components spell them.
    folders: BTreeSet<String>,
}

impl SavedPlaces {
    fn read(package: &RawDocumentPackage) -> Self {
        let rows = package.section(REFERENCES).and_then(Value::as_sequence);
        let rows = rows.into_iter().flatten().filter_map(Value::as_mapping);
        let pairs = rows.filter_map(|row| Some((text_of(row, FULL)?, text_of(row, RELATIVE)?)));
        let named = pairs.filter(|(_, relative)| !relative.trim().is_empty());
        let relative: BTreeMap<_, _> = named
            .map(|(full, relative)| (comparable(full), comparable(relative)))
            .collect();
        let folder = |(full, relative): (&String, &String)| {
            let folder = full.strip_suffix(relative.as_str())?;
            folder.strip_suffix('/').map(str::to_owned)
        };
        let folders = relative.iter().filter_map(folder).collect();
        Self { relative, folders }
    }

    fn is_only(&self, folder: &str) -> bool {
        self.folders.iter().all(|known| known == folder) && self.folders.len() == 1
            || self.relative.is_empty()
    }

    /// The file in `folder` for a component. When the file at the old place is a different
    /// document, the component keeps that one.
    fn moved<F: DocumentFiles>(&self, name: &str, folder: &Path, files: &mut F) -> Option<String> {
        let full = comparable(name);
        let below = |old: &String| full.strip_prefix(old.as_str())?.strip_prefix('/');
        let known = self.relative.get(&full).map(String::as_str);
        let inside = known.or_else(|| self.folders.iter().find_map(below))?;
        let new = files.canonical_path(&folder.join(inside)).ok()?;
        let is_same = match files.canonical_path(name.as_ref()) {
            Ok(old) => old != new && is_same_document(&old, &new, files),
            Err(_) => true,
        };
        is_same.then(|| new.to_str().map(str::to_owned)).flatten()
    }
}

/// A copy of a file keeps the identity of the document, also after a change of the copy.
fn is_same_document<F: DocumentFiles>(old: &Path, new: &Path, files: &mut F) -> bool {
    let (Ok(old), Ok(new)) = (files.read(old), files.read(new)) else {
        return false;
    };
    let identity = |bytes: &[u8]| {
        let package = RawDocumentPackage::decode(bytes).ok()?;
        let name = package.section("identity")?.get("internalName")?;
        name.as_str().map(str::to_owned)
    };
    old == new || identity(&old).is_some_and(|name| identity(&new) == Some(name))
}

/// A path with one spelling on all systems: a file from Windows can open on a different system.
fn comparable(path: &str) -> String {
    let path = path.trim().replace('\\', "/");
    let network = path
        .strip_prefix("//?/UNC/")
        .map(|rest| format!("//{rest}"));
    network.unwrap_or_else(|| path.strip_prefix("//?/").unwrap_or(&path).to_owned())
}

fn rename_all(rows: Option<&mut Value>, key: &str, moved: &mut impl FnMut(&str) -> Option<String>) {
    let rows = rows.and_then(Value::as_sequence_mut);
    for row in rows.into_iter().flatten() {
        if let Some(file) = row.get_mut(key)
            && let Some(name) = file.as_str().and_then(&mut *moved)
        {
            *file = name.into();
        }
    }
}

/// The item numbers of the bill of materials have the components as their keys.
fn rename_bill_rows(model: &mut Value, moved: &mut impl FnMut(&str) -> Option<String>) {
    let state = model.get_mut("assemblyState");
    let Some(bill) = state.and_then(|state| state.get_mut("bill")) else {
        return;
    };
    for view in ["structuredNumbers", "partsOnlyNumbers"] {
        if let Some(numbers) = bill.get_mut(view).and_then(Value::as_mapping_mut) {
            *numbers = renamed_rows(std::mem::take(numbers), moved);
        }
    }
}

fn renamed_rows(numbers: Mapping, moved: &mut impl FnMut(&str) -> Option<String>) -> Mapping {
    let rows = numbers.into_iter().map(|(key, number)| {
        let row = key.as_str().map(|row| {
            let levels = row.split(LEVELS).map(|level| renamed_level(level, moved));
            levels.collect::<Vec<_>>().join(LEVELS)
        });
        (row.map_or(key, Value::from), number)
    });
    rows.collect()
}

/// One level is a component, with its structure in parentheses when that is not the usual one.
fn renamed_level(level: &str, moved: &mut impl FnMut(&str) -> Option<String>) -> String {
    if let Some(name) = moved(level) {
        return name;
    }
    let parts = level.rsplit_once(" (");
    let renamed = parts.and_then(|(name, kind)| Some(format!("{} ({kind}", moved(name)?)));
    renamed.unwrap_or_else(|| level.to_owned())
}

#[cfg(test)]
#[path = "component_paths_tests.rs"]
mod tests;
