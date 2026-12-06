// SPDX-License-Identifier: GPL-2.0-only
mod boundary;
pub(crate) mod intersecting;
mod intersecting_cells;
mod prefetch;
pub(crate) mod profile_decline;
mod profile_offset;
mod profile_pick;
mod region_cache;
pub(crate) mod regions;
pub use prefetch::with_prewarmed_sketch_regions;
pub use profile_offset::offset_sketch_profile;
pub use profile_pick::{
    SketchProfilePickTarget, pick_sketch_profile, pick_sketch_profile_with_triangles,
    sketch_profile_region_triangles,
};
pub use regions::{
    SketchRegionBoundary, SketchRegionCurveUse, SketchRegionMeasure,
    certified_sketch_region_measures, certified_sketch_regions,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy, pick_sketch_region,
    pick_sketch_region_index,
};
pub(crate) mod certified;
mod conditional_profile;
mod incidence;
pub use conditional_profile::{
    ConditionalProfileLine, ConditionalProfileMapping, ConditionalProfileVertex,
    conditional_profile_mapping,
};
pub(crate) mod profile_extent;
use crate::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismProbeDefinition, PrismProbeSnapshot,
};
pub use certified::retain_certified_sketch_prism;
pub use oblikovati_model::feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection};
use oblikovati_model::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumLength};
use oblikovati_model::{document_sketch::DocumentSketchId, history::DocumentSnapshot};
pub use profile_extent::{SketchProfileExtent, sketch_profile_extent};
/// Consume current converged geometry and placement before retaining a diagnostic prism.
/// Example: `retain_selected_sketch_prism(&snapshot, sketch_id, &selection, [0., 0., 2.])?`.
pub fn retain_selected_sketch_prism(
    snapshot: &DocumentSnapshot,
    sketch_id: DocumentSketchId,
    selection: &SketchPrismSelection,
    displacement: [f64; 3],
) -> Result<PrismProbeSnapshot, String> {
    let definition = SketchPrismDefinition::new(
        sketch_id,
        selection.clone(),
        displacement.map(DatumLength::Constant),
    )
    .map_err(|error| error.to_string())?;
    retain_sketch_prism_definition(snapshot, &definition)
}
/// Resolve authored scalar sources through the current document before kernel construction.
/// Example: `retain_sketch_prism_definition(&snapshot, &definition)?`.
pub fn retain_sketch_prism_definition(
    snapshot: &DocumentSnapshot,
    definition: &SketchPrismDefinition,
) -> Result<PrismProbeSnapshot, String> {
    let part_snap = snapshot.part_eval_snapshot();
    let resolved = definition
        .resolve(&part_snap)
        .map_err(|error| error.to_string())?;
    retain_resolved_sketch_prism(resolved)
}
/// Build a diagnostic result from the model's checked replay inputs.
/// Example: `retain_resolved_sketch_prism(input)?` does not read or replay the document again.
pub fn retain_resolved_sketch_prism(
    resolved: oblikovati_model::feature::sketch_prism::ResolvedSketchPrism<'_>,
) -> Result<PrismProbeSnapshot, String> {
    evaluate_resolved_prism(resolved).map_err(|cause| cause.to_string())
}
/// Preserve source context through the sole native construction path; example: `evaluate_resolved_prism(resolved)?`.
pub(crate) fn evaluate_resolved_prism(
    resolved: oblikovati_model::feature::sketch_prism::ResolvedSketchPrism<'_>,
) -> Result<PrismProbeSnapshot, EvaluationFailure> {
    let sketch_id = resolved.sketch.sketch.id();
    if !resolved.additional_outputs.is_empty() {
        return Err(Phase::Input
            .refused(
                Kind::InvalidInput,
                Entity::Body,
                "single-body extrusion: expected one output".into(),
            )
            .with_sketch_identity(sketch_id));
    }
    let native = selected_definition(
        resolved.sketch.sketch.geometry(),
        resolved.selection,
        resolved.displacement,
    )
    .map_err(|error| error.for_sketch(sketch_id, format!("document sketch {:?}", sketch_id)))?;
    crate::prism::build_prism(&native, resolved.sweep_start, resolved.taper_radians).map_err(
        |error| error.for_sketch(sketch_id, format!("document sketch {:?} prism", sketch_id)),
    )
}

fn selected_definition(
    geometry: &oblikovati_model::sketch::Sketch2D,
    selection: &SketchPrismSelection,
    displacement: [f64; 3],
) -> Result<PrismProbeDefinition, EvaluationFailure> {
    let outer = boundary::selected_loop(geometry, &selection.outer)?;
    let holes = selection
        .holes
        .iter()
        .map(|lines| boundary::selected_loop(geometry, lines))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PrismProbeDefinition {
        outer,
        holes,
        displacement,
    })
}
