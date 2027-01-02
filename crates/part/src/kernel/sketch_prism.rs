// SPDX-License-Identifier: GPL-2.0-only
mod boundary;
mod bounding_curves;
mod curve_pieces;
mod distinct_curves;
pub(crate) mod intersecting;
mod intersecting_arrange;
mod intersecting_cells;
mod open_chains;
mod prefetch;
pub(crate) mod profile_decline;
mod profile_offset;
mod profile_pick;
mod profile_pick_interior;
mod region_cache;
mod region_outline;
mod region_point;
mod region_properties;
pub mod regions;
pub(crate) use region_outline::{sketch_region_count, sketch_region_outline};
pub(crate) use region_point::sketch_region_point;
pub(crate) mod thin_profile;
mod thin_profile_emit;
mod thin_profile_geom;
mod thin_profile_intersect;
mod thin_profile_offset;
mod thin_profile_spline;
pub use open_chains::discover_open_sketch_chains;
#[cfg(test)]
pub use profile_offset::offset_sketch_profile;

pub use region_properties::{SketchRegionProperties, certified_sketch_region_properties};
pub use regions::{
    SketchRegionBoundary, certified_sketch_regions_with_policy, pick_sketch_region_index,
};
#[cfg(test)]
pub use regions::{SketchRegionCurveUse, certified_sketch_regions, pick_sketch_region};
pub(crate) mod certified;
mod incidence;
pub(crate) mod profile_extent;
pub use crate::feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection};
use crate::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumLength};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismProbeDefinition, PrismProbeSnapshot,
};
use crate::{document_sketch::DocumentSketchId, history::DocumentSnapshot};
#[cfg(test)]
pub use certified::retain_certified_sketch_prism;
#[cfg(test)]
pub use profile_extent::sketch_profile_extent;
/// Consume current converged geometry and placement before retaining a diagnostic prism.
/// Example: `retain_selected_sketch_prism(&snapshot, sketch_id, &selection, [0., 0., 2.])?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_selected_sketch_prism<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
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
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_sketch_prism_definition<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    definition: &SketchPrismDefinition,
) -> Result<PrismProbeSnapshot, String> {
    let snapshot = snapshot.to_part_eval_snapshot();
    let resolved = definition
        .resolve(&snapshot)
        .map_err(|error| error.to_string())?;
    retain_resolved_sketch_prism(resolved)
}
/// Build a diagnostic result from the model's checked replay inputs.
/// Example: `retain_resolved_sketch_prism(input)?` does not read or replay the document again.
pub fn retain_resolved_sketch_prism(
    resolved: crate::feature::sketch_prism::ResolvedSketchPrism<'_>,
) -> Result<PrismProbeSnapshot, String> {
    evaluate_resolved_prism(resolved).map_err(|cause| cause.to_string())
}
/// Preserve source context through the sole native construction path; example: `evaluate_resolved_prism(resolved)?`.
pub(crate) fn evaluate_resolved_prism(
    resolved: crate::feature::sketch_prism::ResolvedSketchPrism<'_>,
) -> Result<PrismProbeSnapshot, EvaluationFailure> {
    let sketch_id = resolved.sketch.sketch.id();
    require_single_output(resolved.additional_outputs.is_empty(), sketch_id)?;
    let native = selected_definition(
        resolved.sketch.sketch.geometry(),
        resolved.selection,
        resolved.displacement,
    )
    .map_err(|error| error.for_sketch(sketch_id, format!("document sketch {sketch_id:?}")))?;
    crate::kernel::prism::build_prism(&native, resolved.sweep_start, resolved.taper_radians)
        .map_err(|error| {
            error.for_sketch(sketch_id, format!("document sketch {sketch_id:?} prism"))
        })
}

fn require_single_output(
    is_single: bool,
    sketch_id: DocumentSketchId,
) -> Result<(), EvaluationFailure> {
    if is_single {
        return Ok(());
    }
    Err(Phase::Input
        .refused(
            Kind::InvalidInput,
            Entity::Body,
            "single-body extrusion: expected one output".into(),
        )
        .with_sketch_identity(sketch_id))
}

fn selected_definition(
    geometry: &crate::sketch::Sketch2D,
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
