// SPDX-License-Identifier: GPL-2.0-only
//! Native analytic bounds for the same authored curves as region discovery.
use super::*;
use crate::sketch::SketchEntityId;
use martensite_tkmath::{bnd::BoundingBox2, gp::Point2};
use oblikovati_sketch::SketchKernelService;

/// Axis-aligned sketch bounds and their diagonal in document working units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchProfileExtent {
    pub minimum: [f64; 2],
    pub maximum: [f64; 2],
    pub diagonal: f64,
}
/// Measure the current profile without a mesh; example: `sketch_profile_extent(&document, sketch)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn sketch_profile_extent<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    sketch_id: DocumentSketchId,
) -> Result<SketchProfileExtent, EvaluationFailure> {
    let document = document.to_part_eval_snapshot();
    let sketch = document
        .require_converged_resolved_sketch(sketch_id)
        .map_err(|cause| {
            Phase::Input
                .refused(Kind::InvalidInput, Entity::Body, cause.to_string())
                .with_sketch_identity(sketch_id)
        })?;
    resolved_profile_extent(&sketch)
}
pub(crate) fn resolved_profile_extent(
    sketch: &crate::history::ResolvedDocumentSketch<'_>,
) -> Result<SketchProfileExtent, EvaluationFailure> {
    let sketch_id = sketch.sketch.id();
    let geometry = sketch.sketch.geometry();
    let (profile, _) = super::regions::input::profile(geometry, sketch.plane)
        .map_err(|cause| cause.with_sketch_identity(sketch_id))?;
    let mut bounds = BoundingBox2::default();
    for curve in &profile.curves {
        let id = SketchEntityId(curve.id().0);
        let (min, max) = SketchKernelService::curve_bounds_2d(geometry, id)
            .map_err(|cause| extent_failure(sketch_id, cause))?;
        bounds.add_point(Point2::new(min[0], min[1]));
        bounds.add_point(Point2::new(max[0], max[1]));
    }
    for vertex in &profile.vertices {
        bounds.add_point(Point2::new(vertex.point[0], vertex.point[1]));
    }
    finish_bounds(&bounds).map_err(|cause| extent_failure(sketch_id, cause))
}
fn finish_bounds(bounds: &BoundingBox2) -> Result<SketchProfileExtent, String> {
    let [xmin, ymin, xmax, ymax] = bounds.get().map_err(|cause| cause.to_string())?;
    let minimum = [xmin, ymin];
    let maximum = [xmax, ymax];
    let diagonal = (xmax - xmin).hypot(ymax - ymin);
    if !diagonal.is_finite() || diagonal <= 0. {
        return Err(format!(
            "profile bounds {minimum:?}..{maximum:?}, diagonal {diagonal}: expected finite nonzero extent"
        ));
    }
    Ok(SketchProfileExtent {
        minimum,
        maximum,
        diagonal,
    })
}
fn extent_failure(sketch: DocumentSketchId, cause: impl std::fmt::Display) -> EvaluationFailure {
    Phase::Input
        .refused(Kind::InvalidGeometry, Entity::Body, cause.to_string())
        .with_sketch_identity(sketch)
}
#[cfg(test)]
#[path = "profile_extent_tests.rs"]
mod tests;
