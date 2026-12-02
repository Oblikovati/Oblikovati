// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::package::RestoredParameters;

/// A registered package with typed parameters, placed sketches and document properties.
/// Other retained model domains are not executed by this loader.
#[must_use]
#[derive(Debug)]
pub struct LoadedParameterPackage {
    pub loaded: LoadedPackage,
    pub restored: RestoredParameters,
    pub work_geometry: crate::package::RestoredWorkGeometry,
    pub sketches: crate::package::RestoredDocumentSketches,
    pub attributes: oblikovati_model::attribute::DocumentAttributes,
    pub attachments: oblikovati_model::attachment::DocumentAttachments,
    pub interests: oblikovati_model::interest::DocumentInterests,
    pub resources: std::collections::BTreeMap<String, oblikovati_model::resource::DocumentResource>,
    pub body_names: std::collections::BTreeMap<String, String>,
    pub origin_visibility: oblikovati_model::origin_visibility::OriginVisibility,
    pub export_objects: std::collections::BTreeMap<String, bool>,
    pub design_views: Vec<String>,
    pub part_design_views: Option<oblikovati_model::part_design_view::PartDesignViews>,
    pub model_states: Option<oblikovati_model::model_state::ModelStateMembers>,
    pub ipart_factory: Option<oblikovati_model::ipart_factory::IpartFactory>,
    pub drawing: Option<oblikovati_model::drawing::DrawingDocument>,
    pub assembly: Option<Vec<oblikovati_model::assembly::AssemblyOccurrenceRecipe>>,
    pub occurrence_high_water: u64,
    pub assets: oblikovati_model::assets::DocumentAssets,
    pub sketch_settings: Option<oblikovati_model::sketch_settings::SketchSettings>,
    pub properties: oblikovati_model::property::DocumentProperties,
}

/// Reconstruct typed recipe state before claiming an open-document identity.
/// Example: `load_parameter_package(path, 1, "alpha", &mut index, &mut source, &mut reader)?;`.
pub fn load_parameter_package(
    path: &Path,
    session_id: u64,
    version: &str,
    index: &mut DocumentIdentityIndex,
    source: &mut dyn GuidSource,
    reader: &mut dyn PackageFileReader,
) -> Result<LoadedParameterPackage, PackageLoadError> {
    let prepared = read_parameter_package(path, version, source, reader)?;
    let registration = index
        .register(session_id, prepared.identity, source)
        .map_err(|error| load_error(path, LoadFailure::Registration(error)))?;
    Ok(LoadedParameterPackage {
        loaded: LoadedPackage {
            package: prepared.package,
            registration,
        },
        restored: prepared.restored,
        work_geometry: prepared.work_geometry,
        sketches: prepared.sketches,
        properties: prepared.properties,
        attributes: prepared.attributes,
        attachments: prepared.attachments,
        interests: prepared.interests,
        resources: prepared.resources,
        body_names: prepared.body_names,
        origin_visibility: prepared.origin_visibility,
        export_objects: prepared.export_objects,
        design_views: prepared.design_views,
        part_design_views: prepared.part_design_views,
        model_states: prepared.model_states,
        ipart_factory: prepared.ipart_factory,
        drawing: prepared.drawing,
        assembly: prepared.assembly,
        occurrence_high_water: prepared.occurrence_high_water,
        assets: prepared.assets,
        sketch_settings: prepared.sketch_settings,
    })
}

/// Reconstructed state without an open-document identity claim.
#[must_use]
#[derive(Debug)]
pub struct PreparedParameterPackage {
    pub package: DocumentPackage,
    pub restored: RestoredParameters,
    pub work_geometry: crate::package::RestoredWorkGeometry,
    pub sketches: crate::package::RestoredDocumentSketches,
    pub attributes: oblikovati_model::attribute::DocumentAttributes,
    pub attachments: oblikovati_model::attachment::DocumentAttachments,
    pub interests: oblikovati_model::interest::DocumentInterests,
    pub resources: std::collections::BTreeMap<String, oblikovati_model::resource::DocumentResource>,
    pub body_names: std::collections::BTreeMap<String, String>,
    pub origin_visibility: oblikovati_model::origin_visibility::OriginVisibility,
    pub export_objects: std::collections::BTreeMap<String, bool>,
    pub design_views: Vec<String>,
    pub part_design_views: Option<oblikovati_model::part_design_view::PartDesignViews>,
    pub model_states: Option<oblikovati_model::model_state::ModelStateMembers>,
    pub ipart_factory: Option<oblikovati_model::ipart_factory::IpartFactory>,
    pub drawing: Option<oblikovati_model::drawing::DrawingDocument>,
    pub assembly: Option<Vec<oblikovati_model::assembly::AssemblyOccurrenceRecipe>>,
    pub occurrence_high_water: u64,
    pub assets: oblikovati_model::assets::DocumentAssets,
    pub sketch_settings: Option<oblikovati_model::sketch_settings::SketchSettings>,
    pub properties: oblikovati_model::property::DocumentProperties,
    pub identity: FileIdentity,
}

/// Validate typed recipe state before a workspace takes ownership.
/// Example: `let prepared = read_parameter_package(path, "alpha", source, reader)?;`.
pub fn read_parameter_package(
    path: &Path,
    version: &str,
    source: &mut dyn GuidSource,
    reader: &mut dyn PackageFileReader,
) -> Result<PreparedParameterPackage, PackageLoadError> {
    let package = read_package(path, reader)?;
    package
        .require_loadable_assembly()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let model_states = package
        .restore_model_states()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let ipart_factory = package
        .restore_ipart_factory()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let drawing = package
        .restore_drawing()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let (assembly, occurrence_high_water) = match package
        .assembly_occurrences_for_open()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?
    {
        Some((records, mark)) => (Some(records), mark),
        None => (None, 0),
    };
    let origin_visibility = package
        .restore_origin_visibility()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let body_names = package
        .restore_body_names()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let export_objects = package
        .restore_export_objects()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let design_views = package
        .restore_design_views()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let assets = package
        .restore_assets()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let work_geometry = package
        .restore_work_geometry()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let sketches = package
        .restore_sketches()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let attachments = package
        .restore_attachments()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let interests = package
        .restore_interests()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let attributes = package
        .restore_attributes()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let mut restored = package
        .restore_document_parameters()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let part_design_views = package
        .restore_part_design_views(&mut restored.ids)
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let design_views = if part_design_views.is_some() {
        Vec::new()
    } else {
        design_views
    };
    work_geometry
        .program
        .validate_scalar_parameters(&restored.parameters)
        .map_err(|error| load_error(path, LoadFailure::ScalarOwnership(error)))?;
    let properties = package
        .restore_parameter_properties(&restored.parameters)
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let sketch_settings = package
        .restore_sketch_settings()
        .map_err(|error| load_error(path, LoadFailure::Codec(error)))?;
    let identity =
        restore_identity(&package, version, source).map_err(|cause| load_error(path, cause))?;
    let resources = package.resources().clone();
    Ok(PreparedParameterPackage {
        package,
        restored,
        work_geometry,
        sketches,
        attributes,
        attachments,
        interests,
        resources,
        assets,
        body_names,
        origin_visibility,
        export_objects,
        design_views,
        part_design_views,
        model_states,
        ipart_factory,
        drawing,
        assembly,
        occurrence_high_water,
        sketch_settings,
        properties,
        identity,
    })
}
