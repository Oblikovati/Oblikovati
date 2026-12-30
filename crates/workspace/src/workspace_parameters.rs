// SPDX-License-Identifier: GPL-2.0-only
//! One transaction path for all parameter edits, from the API and from the Parameters editor.

use crate::{
    DocumentFiles, OpenDocument, Workspace, session::DocumentSession,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, types::VariantValue};
use oblikovati_foundation::{
    Document, DocumentProperties, DomainError, PropertyError, StandardToleranceRow,
    ToleranceFormat, USER_DEFINED,
};
use oblikovati_parameters::{CollectionSettings, ParameterSheet};

impl<F: DocumentFiles> Workspace<F> {
    /// Change the parameters of the active document in one undo step. The second argument of
    /// `edit` is the last used identity; increase it by one for each new parameter.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = workspace.edit_parameters("Rename", |_, _| Ok(()));
    /// assert!(refused.unwrap_err().contains("no active document"));
    /// ```
    pub fn edit_parameters(
        &mut self,
        label: &str,
        edit: impl FnOnce(&mut ParameterSheet, &mut u64) -> Result<(), String>,
    ) -> Result<(), String> {
        self.state
            .edit_active_parameters(label, |sheet, last_id| edit(sheet, last_id).map_err(Error))
            .map_err(|cause| cause.0)
    }
}

impl WorkspaceState {
    pub(crate) fn edit_active_parameters<T>(
        &mut self,
        label: &str,
        edit: impl FnOnce(&mut ParameterSheet, &mut u64) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let id = self
            .active_document_id()
            .ok_or_else(|| Error(format!("{label}: no active document")))?;
        let shown = self.part_before_deferral(id);
        let document = self
            .document_mut(id)
            .ok_or_else(|| Error("active document missing".into()))?;
        let kind = document.kind();
        let (reply, generation) = edit_sheet(document, label, edit)?;
        self.defer_parameter_update(id, shown);
        self.after_document_mutated(id, kind, generation)
            .map_err(|cause| Error(cause.to_string()))?;
        Ok(reply)
    }
}

pub(crate) fn edit_sheet<T>(
    document: &mut OpenDocument,
    label: &str,
    edit: impl FnOnce(&mut ParameterSheet, &mut u64) -> Result<T, Error>,
) -> Result<(T, Option<u64>), Error> {
    let Some(mut sheet) = document.parameters().cloned() else {
        return Err(Error(format!("{label}: drawings do not own parameters")));
    };
    let mut last_id = last_identity(document);
    let before = sheet.settings().clone();
    let reply = edit(&mut sheet, &mut last_id)?;
    let exported = (before != *sheet.settings()).then(|| exported_tolerances(sheet.settings()));
    let generation = store_document_sheet(document, label, (last_id, exported), sheet)?;
    Ok((reply, generation))
}

fn store_document_sheet(
    document: &mut OpenDocument,
    label: &str,
    meta: (u64, Option<Vec<(String, String)>>),
    sheet: ParameterSheet,
) -> Result<Option<u64>, Error> {
    let generation = match document {
        OpenDocument::Part(s) => store(s, label, meta, |p| replace_part_params(p, sheet)),
        OpenDocument::Assembly(s) => store(s, label, meta, |a| {
            *a.parameters_mut() = sheet;
            Ok(())
        }),
        OpenDocument::Presentation(s) => store(s, label, meta, |p| {
            *p.parameters_mut() = sheet;
            Ok(())
        }),
        OpenDocument::Drawing(_) => Ok(None),
    };
    generation.map_err(|cause| Error(cause.to_string()))
}

fn replace_part_params(
    part: &mut oblikovati_part::PartDocument,
    sheet: ParameterSheet,
) -> Result<(), DomainError> {
    part.replace_parameters(sheet)?;
    part.edit_sketches(|sketches, _, _| {
        sketches
            .refresh_sketch_entity_projections(&std::collections::BTreeMap::new())
            .map(|_| ())
            .map_err(|cause| DomainError::Validation {
                subject: "refresh sketch projections".into(),
                expected: cause.to_string(),
            })
    })
}

fn last_identity(document: &OpenDocument) -> u64 {
    let base = match document {
        OpenDocument::Part(session) => session.document().base(),
        OpenDocument::Assembly(session) => session.document().base(),
        OpenDocument::Drawing(session) => session.document().base(),
        OpenDocument::Presentation(session) => session.document().base(),
    };
    base.reservations().high_water()
}

fn store<D: Document>(
    session: &mut DocumentSession<D>,
    label: &str,
    (last_id, exported): (u64, Option<ToleranceProperties>),
    replace: impl FnOnce(&mut D) -> Result<(), DomainError>,
) -> Result<Option<u64>, DomainError> {
    let ((), generation) = session.edit_atomic(label, |document| {
        while document.base().reservations().high_water() < last_id {
            document.base_mut().reservations_mut().allocate()?;
        }
        if let Some(exported) = exported {
            let properties = &mut document.base_mut().metadata_mut().properties;
            write_exported(properties, exported).map_err(|cause| invalid_property(&cause))?;
        }
        replace(document)
    })?;
    Ok(generation)
}

fn invalid_property(cause: &PropertyError) -> DomainError {
    DomainError::Validation {
        subject: "exported standard tolerance".into(),
        expected: cause.to_string(),
    }
}

/// The names and texts of the custom properties that have the standard tolerances.
type ToleranceProperties = Vec<(String, String)>;

const LINEAR_TOLERANCE: &str = "PartLinTol";
const ANGULAR_TOLERANCE: &str = "PartAngTol";

fn exported_tolerances(settings: &CollectionSettings) -> ToleranceProperties {
    if !settings.export_standard_tolerances {
        return Vec::new();
    }
    let tables = [
        (LINEAR_TOLERANCE, &settings.linear_standard_tolerance),
        (ANGULAR_TOLERANCE, &settings.angular_standard_tolerance),
    ];
    let rows = tables.into_iter().flat_map(|(prefix, table)| {
        let rows = ToleranceFormat::parse_standard_tolerance_rows(table);
        let named =
            move |row: StandardToleranceRow| (format!("{prefix}{}", row.precision), row.tolerance);
        rows.into_iter().map(named)
    });
    rows.collect()
}

/// The properties follow the tables, thus a deleted row also deletes its property.
fn write_exported(
    properties: &mut DocumentProperties,
    exported: ToleranceProperties,
) -> Result<(), PropertyError> {
    properties.retain_in_set(USER_DEFINED, |property| {
        !property.name.starts_with(LINEAR_TOLERANCE)
            && !property.name.starts_with(ANGULAR_TOLERANCE)
    });
    for (name, tolerance) in exported {
        properties.put(USER_DEFINED, &name, VariantValue::String(tolerance))?;
    }
    Ok(())
}
