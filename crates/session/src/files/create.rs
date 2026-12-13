// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::types::{
    DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
};
use oblikovati_model::{
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::FileIdentity,
};

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileWorkspace<O, W, F> {
    /// Create an unsaved active document from a validated recipe package, without writing a file.
    /// The package supplies content, not the new document's persisted identity.
    /// Example: `let created = host.create(path, package, observer, "alpha", source)?;`.
    pub fn create(
        &mut self,
        requested: &Path,
        package: DocumentPackage,
        observer: O,
        version: &str,
        source: &mut dyn GuidSource,
    ) -> Result<RegisteredDocument, FileWorkspaceError> {
        let destination = self.unowned_destination(requested)?;
        let registration = self.register_package(&package, observer, version, source)?;
        let _outcome = self.install_file(destination, package, registration);
        Ok(registration)
    }

    /// Retain a new document without inventing a save destination.
    /// Example: `host.create_unbound(package, observer, "alpha", source)?`.
    pub fn create_unbound(
        &mut self,
        package: DocumentPackage,
        observer: O,
        version: &str,
        source: &mut dyn GuidSource,
    ) -> Result<RegisteredDocument, FileWorkspaceError> {
        let registration = self.register_package(&package, observer, version, source)?;
        self.retained.insert(
            registration.session_id,
            RetainedFile {
                visible: true,
                display_override: Some(package.manifest().display_name.clone()),
                path: None,
                package,
                picture: None,
                saved_camera: None,
                drawing_views: None,
                assembly_view: None,
                express_view: None,
                deferred_views: None,
            },
        );
        self.refresh_display_name(registration.session_id);
        Ok(registration)
    }

    fn register_package(
        &mut self,
        package: &DocumentPackage,
        observer: O,
        version: &str,
        source: &mut dyn GuidSource,
    ) -> Result<RegisteredDocument, FileWorkspaceError> {
        let history = initial_history(package)?;
        let identity = new_package_identity(package, version, source)?;
        self.workspace
            .register_created(history, identity, observer, source)
            .map_err(FileWorkspaceError::Workspace)
    }
}

fn initial_history(package: &DocumentPackage) -> Result<DocumentEditHistory, FileWorkspaceError> {
    require_document_kind(package.manifest().document_type)?;
    if let Some(settings) = package
        .restore_sketch_settings()
        .map_err(FileWorkspaceError::Package)?
    {
        crate::sketch_policy::require_supported_sketch_policies(&settings)
            .map_err(FileWorkspaceError::UnsupportedSketchPolicy)?;
    }
    package
        .require_supported_assembly()
        .map_err(FileWorkspaceError::Package)?;
    let mut restored = package
        .restore_document_parameters()
        .map_err(FileWorkspaceError::Package)?;
    let part_design_views = package
        .restore_part_design_views(&mut restored.ids)
        .map_err(FileWorkspaceError::Package)?;
    let properties = package
        .restore_parameter_properties(&restored.parameters)
        .map_err(FileWorkspaceError::Package)?;
    let sketches = package
        .restore_sketches()
        .map_err(FileWorkspaceError::Package)?;
    let sketch_marks = oblikovati_model::history::SketchReservationMarks {
        sketch: sketches.sketch_ids.high_water(),
        entity: sketches.entity_ids.high_water(),
        constraints: sketches.constraint_ids.marks(),
        dimension_names: sketches.dimension_names.marks(),
    };
    let work_planes = package
        .restore_work_planes()
        .map_err(FileWorkspaceError::Package)?;
    let feature_mark = work_planes.ids.high_water();
    let snapshot = DocumentSnapshot {
        work_geometry: work_planes.program,
        sketches: sketches.sketches,
        attachments: package
            .restore_attachments()
            .map_err(FileWorkspaceError::Package)?,
        resources: package.resources().clone(),
        model_states: package
            .restore_model_states()
            .map_err(FileWorkspaceError::Package)?,
        ipart_factory: package
            .restore_ipart_factory()
            .map_err(FileWorkspaceError::Package)?,
        drawing: package
            .restore_drawing()
            .map_err(FileWorkspaceError::Package)?,
        assembly: package
            .assembly_occurrences()
            .map_err(FileWorkspaceError::Package)?,
        body_names: package
            .restore_body_names()
            .map_err(FileWorkspaceError::Package)?,
        origin_visibility: package
            .restore_origin_visibility()
            .map_err(FileWorkspaceError::Package)?,
        export_objects: package
            .restore_export_objects()
            .map_err(FileWorkspaceError::Package)?,
        design_views: if part_design_views.is_some() {
            Vec::new()
        } else {
            package
                .restore_design_views()
                .map_err(FileWorkspaceError::Package)?
        },
        part_design_views,
        assets: package
            .restore_assets()
            .map_err(FileWorkspaceError::Package)?,
        sketch_settings: package
            .restore_sketch_settings()
            .map_err(FileWorkspaceError::Package)?,
        interests: package
            .restore_interests()
            .map_err(FileWorkspaceError::Package)?,
        attributes: package
            .restore_attributes()
            .map_err(FileWorkspaceError::Package)?,
        parameters: restored.parameters,
        properties,
    };
    super::history_restore::restore_history(
        snapshot,
        restored.ids,
        feature_mark,
        sketch_marks,
        restored.derived_high_water,
        0,
    )
}

pub(super) fn require_document_kind(kind: u32) -> Result<(), FileWorkspaceError> {
    if !matches!(
        DocumentType(kind),
        DOCUMENT_PART | DOCUMENT_ASSEMBLY | DOCUMENT_DRAWING | DOCUMENT_PRESENTATION
    ) {
        return Err(FileWorkspaceError::DocumentType(kind));
    }
    Ok(())
}

fn new_package_identity(
    package: &DocumentPackage,
    version: &str,
    source: &mut dyn GuidSource,
) -> Result<FileIdentity, FileWorkspaceError> {
    let record = package
        .identity_record()
        .map_err(FileWorkspaceError::Package)?;
    let fresh = FileIdentity::new(version, source).map_err(FileWorkspaceError::Identity)?;
    if let Some(record) = record.filter(|record| !record.internal_name.is_empty()) {
        let prior = record
            .restore(&fresh)
            .map_err(|error| FileWorkspaceError::TemplateIdentity(error.to_string()))?;
        if prior.internal_name == fresh.internal_name {
            return Err(FileWorkspaceError::TemplateIdentity(
                prior.internal_name.to_string(),
            ));
        }
    }
    Ok(fresh)
}
