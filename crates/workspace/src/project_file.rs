// SPDX-License-Identifier: GPL-2.0-only
//! The `.opj` project file (schema 1): a name and folders that are relative to the file (#4439).

use crate::{project::DesignProject, types::WorkspaceError};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

const SCHEMA: u64 = 1;
const EXTENSION: &str = "opj";

/// The fields of the file. An unknown field is refused, because its meaning would be lost.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ProjectRecord {
    schema_version: u64,
    name: String,
    workspace: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    libraries: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    templates: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    design_data: String,
}

impl ProjectRecord {
    /// The text of each folder; a folder that the project does not have is empty.
    fn folders(&self) -> Vec<&String> {
        let single = [&self.workspace, &self.templates, &self.design_data];
        single.into_iter().chain(&self.libraries).collect()
    }
}

/// Read the project from the bytes of `file`, which is a path that the file access resolved.
pub(crate) fn decode_project(file: &Path, bytes: &[u8]) -> Result<DesignProject, WorkspaceError> {
    Ok(bind(file, &decode_record(file, bytes)?))
}

/// Read the text of the folders as the file has it, for a save that keeps it.
pub(crate) fn decode_record(file: &Path, bytes: &[u8]) -> Result<ProjectRecord, WorkspaceError> {
    let refuse = |cause: String| refusal(file, &cause);
    let record: ProjectRecord =
        serde_yaml_ng::from_slice(bytes).map_err(|cause| refuse(cause.to_string()))?;
    check_record(&record).map_err(refuse)?;
    Ok(record)
}

/// The bytes of `project` for `file`, and the project that a load of these bytes gives. A folder
/// that did not change keeps its text from `before`, so that a save changes only what the user did.
pub(crate) fn encode_project(
    file: &Path,
    project: &DesignProject,
    before: &ProjectRecord,
) -> Result<(Vec<u8>, DesignProject), WorkspaceError> {
    let refuse = |cause: String| refusal(file, &cause);
    let record = record_of(file, project, before).map_err(refuse)?;
    check_record(&record).map_err(refuse)?;
    let text = serde_yaml_ng::to_string(&record).map_err(|cause| refuse(cause.to_string()))?;
    Ok((text.into_bytes(), bind(file, &record)))
}

/// Refuse a name that the project window would not find again.
pub(crate) fn require_project_extension(file: &Path) -> Result<(), WorkspaceError> {
    let extension = file.extension().unwrap_or_default();
    if extension.eq_ignore_ascii_case(EXTENSION) {
        return Ok(());
    }
    Err(WorkspaceError::Invalid(format!(
        "project file {}: expected the extension .{EXTENSION}",
        file.display()
    )))
}

fn refusal(file: &Path, cause: &str) -> WorkspaceError {
    WorkspaceError::Codec(format!(
        "project {}: expected schema-1 YAML: {cause}",
        file.display()
    ))
}

fn record_of(
    file: &Path,
    project: &DesignProject,
    before: &ProjectRecord,
) -> Result<ProjectRecord, String> {
    require_storable(project)?;
    let known = before.folders();
    let recorded = |path: &Path| recorded_folder(file, path, &known);
    let text = |path: Option<&Path>| path.map_or(Ok(String::new()), recorded);
    let libraries = project.library_paths().iter();
    let libraries = libraries.map(|path| recorded(path));
    Ok(ProjectRecord {
        schema_version: SCHEMA,
        name: project.name().trim().to_owned(),
        workspace: text(project.root())?,
        libraries: libraries.collect::<Result<_, _>>()?,
        templates: text(project.template_paths().first().map(PathBuf::as_path))?,
        design_data: text(project.design_data())?,
    })
}

/// The file has one template folder and no search folders, thus a save would lose the others.
fn require_storable(project: &DesignProject) -> Result<(), String> {
    if let Some(extra) = project.template_paths().get(1) {
        return Err(format!("template folder {extra:?}: expected one at most"));
    }
    match project.search_paths().first() {
        Some(path) => Err(format!("search folder {path:?}: expected none")),
        None => Ok(()),
    }
}

/// The text of a folder. A folder below the file is relative, so that the project can move.
fn recorded_folder(file: &Path, path: &Path, known: &[&String]) -> Result<String, String> {
    let folder = file.parent().unwrap_or(file);
    let full = lexical_path(&folder.join(path));
    let is_same = |text: &&&String| !text.is_empty() && lexical_path(&folder.join(text)) == full;
    if let Some(text) = known.iter().find(is_same) {
        return Ok((**text).clone());
    }
    let shown = match full.strip_prefix(folder) {
        Ok(below) if below.as_os_str().is_empty() => Path::new("."),
        Ok(below) => below,
        Err(_) => &full,
    };
    let text = shown.to_str();
    text.map(str::to_owned)
        .ok_or_else(|| format!("folder {shown:?}: expected a path in Unicode"))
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
