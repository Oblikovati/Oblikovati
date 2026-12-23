// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PlanarCurveDefinition, PlanarIntersectionOptions, PlanarIntersectionReport,
    intersect_planar_curves,
};
use crate::sketch::{Sketch2D, SketchEntityId};
mod natural_tangent;
pub use natural_tangent::natural_fit_tangent;
mod failure;
mod prepare;
pub mod shape;
mod spline;
pub use failure::{SketchCurveFailure, SketchCurveFailureCause};
pub use spline::SketchSplineConstructionReport;
/// Go trim uses finite lines; extension uses infinite supports for all line operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchLineDomain {
    Segment,
    Support,
}
/// Explicit tolerances for native intersections and conversion of authored endpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchIntersectionOptionsV1 {
    pub intersection: PlanarIntersectionOptions,
    pub maximum_endpoint_residual: f64,
}
/// Owned analytic curve in source coordinates, with measured authored endpoint errors.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSketchCurve {
    pub entity: SketchEntityId,
    pub definition: PlanarCurveDefinition,
    /// Native construction checks for an authored spline or its named parent.
    pub spline_construction: Option<SketchSplineConstructionReport>,
    /// Distances for authored line, arc, and spline endpoints; absent where no endpoints are authored.
    pub endpoint_residuals: Option<[f64; 2]>,
}
/// All reported incidences against one target; overlaps and empty results are retained.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchCurveIncidences {
    pub target: ResolvedSketchCurve,
    pub intersection: PlanarIntersectionReport,
}
/// A read-only query, not a trim decision or a proof of root completeness.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchLineIncidences {
    pub source: ResolvedSketchCurve,
    pub targets: Vec<SketchCurveIncidences>,
    pub line_domain: SketchLineDomain,
    pub options: SketchIntersectionOptionsV1,
}
/// Resolve every curve before querying the selected line; no unsupported curve is silently omitted.
/// Example: `intersect_sketch_line(&sketch, line, SketchLineDomain::Support, options)?;`.
pub fn intersect_sketch_line(
    sketch: &Sketch2D,
    line: SketchEntityId,
    domain: SketchLineDomain,
    options: SketchIntersectionOptionsV1,
) -> Result<SketchLineIncidences, SketchCurveFailure> {
    prepare::require_request(sketch, line, options)?;
    let index = sketch.read_index();
    let source = shape::resolve(&index, line, domain, options.maximum_endpoint_residual)?;
    let targets = prepare::targets(&index, line, domain, options.maximum_endpoint_residual)?;
    let targets = targets
        .into_iter()
        .map(|target| intersect_target(&source, target, options))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SketchLineIncidences {
        source,
        targets,
        line_domain: domain,
        options,
    })
}
fn intersect_target(
    source: &ResolvedSketchCurve,
    target: ResolvedSketchCurve,
    options: SketchIntersectionOptionsV1,
) -> Result<SketchCurveIncidences, SketchCurveFailure> {
    let intersection =
        intersect_planar_curves(&source.definition, &target.definition, options.intersection)
            .map_err(|cause| SketchCurveFailure::curve(target.entity, cause))?;
    Ok(SketchCurveIncidences {
        target,
        intersection,
    })
}

mod preview;
pub(crate) use preview::placement_geometry;
pub use preview::{
    PlacementPreviewMember, sample_placement_preview, sample_placement_preview_with_policy,
    sample_sketch_preview_members,
};
pub use sampling::SketchSamplingOptionsV1;
mod geometry_text;
pub use geometry_text::{pick_geometry_text, sample_geometry_text};
mod presentation;
pub mod sampling;
mod text_outline;
pub use presentation::{
    SketchDisplayDecline, SketchDisplayEntity, SketchDisplayPrimitive, SketchDisplayReport,
    sample_sketch_display, sample_sketch_entity,
};
pub use text_outline::{available_sketch_font_families, pick_sketch_text, sample_sketch_text};

mod measure;
pub use measure::{
    SketchConicMeasure, SketchCurveMeasure, SketchDistanceRange, SketchDistanceWitness,
    measure_sketch_curve, resolve_sketch_curve, sketch_curve_distance_range,
    sketch_point_curve_distance_range,
};
mod picking;
pub use picking::{SketchEntityPickWitness, SketchPickQuery, nearest_sketch_entity_candidate};
mod edit_support;
mod extend;
pub use extend::{default_extend_options, plan_sketch_extend};
mod split;
pub use split::{SketchSplitPlan, default_split_options, plan_sketch_split};
mod trim;
pub use trim::{default_trim_options, plan_sketch_trim};
