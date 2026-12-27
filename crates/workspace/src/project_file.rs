// SPDX-License-Identifier: GPL-2.0-only
//! The `.opj` project file (schema 1): a name and folders that are relative to the file (#4439).

use crate::{project::DesignProject, types::WorkspaceError};
use serde::Deserialize;
use std::path::{Component, Path, PathBuf};

const SCHEMA: u64 = 1;

/// The fields of the file. An unknown field is refused, because its meaning would be lost.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct ProjectRecord {
    schema_version: u64,
    name: String,
    workspace: String,
    libraries: Vec<String>,
    templates: String,
    design_data: String,
}

/// Read the project from the bytes of `file`, which is a path that the file access resolved.
pub(crate) fn decode_project(file: &Path, bytes: &[u8]) -> Result<DesignProject, WorkspaceError> {
    let refuse = |cause: String| {
        WorkspaceError::Codec(format!(
            "project {}: expected schema-1 YAML: {cause}",
            file.display()
        ))
    };
    let record: ProjectRecord =
        serde_yaml_ng::from_slice(bytes).map_err(|cause| refuse(cause.to_string()))?;
    check_record(&record).map_err(refuse)?;
    Ok(bind(file, &record))
}

fn check_record(record: &ProjectRecord) -> Result<(), String> {
    if record.schema_version != SCHEMA {
        let found = record.schema_version;
        return Err(format!("schemaVersion {found}: expected {SCHEMA}"));
    }
    if record.libraries.iter().any(String::is_empty) {
        return Err("library folder \"\": expected a path".into());
    }
    let single = [&record.workspace, &record.templates, &record.design_data];
    let mut folders = single.into_iter().chain(&record.libraries);
    match folders.find(|path| path.contains('\0')) {
        Some(path) => Err(format!("folder {path:?}: expected a path without NUL")),
        None => Ok(()),
    }
}

fn bind(file: &Path, record: &ProjectRecord) -> DesignProject {
    let folder = file.parent().unwrap_or(file);
    let name = match record.name.trim() {
        "" => file.file_stem().unwrap_or_default().to_string_lossy(),
        name => name.into(),
    };
    let at = |recorded: &str| lexical_path(&folder.join(recorded));
    let mut project = DesignProject::new(name, at(&record.workspace));
    project.set_file(file);
    for library in &record.libraries {
        project.add_library_path(at(library));
    }
    if !record.templates.is_empty() {
        project.add_template_path(at(&record.templates));
    }
    if !record.design_data.is_empty() {
        project.set_design_data(at(&record.design_data));
    }
    project
}

/// Remove `.` and `..` without a look at the disk: a folder can be missing now and exist later.
fn lexical_path(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => drop(clean.pop()),
            other => clean.push(other),
        }
    }
    clean
}
