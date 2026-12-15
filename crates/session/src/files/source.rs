// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART, DocumentType};

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileWorkspace<O, W, F> {
    /// Locate a document reference without opening it; example: `host.reference_path(id, Path::new("parts/a.opd"))?`.
    pub fn reference_path(
        &self,
        owner: u64,
        reference: &Path,
    ) -> Result<PathBuf, FileWorkspaceError> {
        let file = self.retained_file(owner)?;
        if reference.as_os_str().is_empty() {
            return Err(FileWorkspaceError::ReferencePath {
                document: owner,
                reference: reference.to_owned(),
            });
        }
        if reference.is_absolute() {
            return Ok(reference.to_owned());
        }
        file.path
            .as_deref()
            .and_then(Path::parent)
            .map(|folder| folder.join(reference))
            .ok_or_else(|| FileWorkspaceError::ReferencePath {
                document: owner,
                reference: reference.to_owned(),
            })
    }
    /// Read the exact source identifier accepted by derived-link commands; example: `host.parameter_source_name(id)?`.
    pub fn parameter_source_name(&self, id: u64) -> Result<String, FileWorkspaceError> {
        let file = self
            .retained
            .get(&id)
            .ok_or(FileWorkspaceError::MissingFile(id))?;
        match &file.path {
            Some(path) => path.to_str().map(str::to_owned).ok_or_else(|| {
                FileWorkspaceError::DerivedRefresh(format!(
                    "source path {path:?}: expected UTF-8 text"
                ))
            }),
            None => file.display_override.clone().ok_or_else(|| {
                FileWorkspaceError::DerivedRefresh(format!(
                    "source document {id}: expected an unsaved display name"
                ))
            }),
        }
    }
    /// Resolve an open parameter source without I/O or activation; ambiguous names are errors.
    /// Example: `host.resolve_parameter_source("/parts/gear.opd")?`.
    pub fn resolve_parameter_source(&self, name: &str) -> Result<Option<u64>, FileWorkspaceError> {
        if name.is_empty() {
            return Ok(None);
        }
        let mut matching = self
            .retained
            .iter()
            .filter(|(_, file)| source_matches(file, name));
        let Some((&id, file)) = matching.next() else {
            return Ok(None);
        };
        if matching.next().is_some() {
            return Err(FileWorkspaceError::AmbiguousSource(name.into()));
        }
        let kind = DocumentType(file.package.manifest().document_type);
        Ok(matches!(kind, DOCUMENT_PART | DOCUMENT_ASSEMBLY).then_some(id))
    }
}

fn source_matches(file: &RetainedFile, name: &str) -> bool {
    match &file.path {
        Some(path) => {
            path == Path::new(name)
                || std::fs::canonicalize(path)
                    .ok()
                    .is_some_and(|a| std::fs::canonicalize(name).ok().as_ref() == Some(&a))
        }
        None => file.display_override.as_deref() == Some(name),
    }
}

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileWorkspace<O, W, F> {
    /// Read healthy numeric user values in the target's working units, without changing either owner.
    /// Example: `host.derived_source_values("/parts/gear.opd", target_id)?` before linking or refreshing.
    pub fn derived_source_values(
        &self,
        name: &str,
        target: u64,
    ) -> Result<Option<BTreeMap<String, oblikovati_model::quantity::Quantity>>, FileWorkspaceError>
    {
        let target = self
            .workspace
            .session(target)
            .map_err(FileWorkspaceError::Workspace)?;
        let Some(source) = self.resolve_parameter_source(name)? else {
            return Ok(None);
        };
        let source = self
            .workspace
            .session(source)
            .map_err(FileWorkspaceError::Workspace)?;
        source_values(
            name,
            &source.snapshot().parameters,
            target.snapshot().parameters.units(),
        )
        .map(Some)
    }
}

pub(super) fn source_values(
    name: &str,
    parameters: &oblikovati_model::parameter::ParameterCollection<u64>,
    target: &oblikovati_model::units::UnitsOfMeasure,
) -> Result<BTreeMap<String, oblikovati_model::quantity::Quantity>, FileWorkspaceError> {
    parameters
        .ids()
        .iter()
        .filter_map(|id| {
            let parameter = parameters.get(*id)?;
            if parameter.kind != oblikovati_api::types::USER_PARAM {
                return None;
            }
            let quantity = parameter.current_value()?;
            Some(
                parameters
                    .units()
                    .transfer_quantity(quantity, target)
                    .map(|quantity| (parameter.name.clone(), quantity))
                    .map_err(|error| FileWorkspaceError::SourceValue {
                        source: name.into(),
                        parameter: parameter.name.clone(),
                        reason: error.to_string(),
                    }),
            )
        })
        .collect()
}
