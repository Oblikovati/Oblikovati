// SPDX-License-Identifier: GPL-2.0-only
//! A point in the material area of one certified profile (#4424).
use super::{
    Entity, Kind, Phase, profile_pick::analytic_interior_point, regions::resolved_region_list,
};
use crate::{
    history::ResolvedDocumentSketch,
    kernel::{EvaluationFailure, PrismResolutionPolicy},
    sketch::SketchPlane,
};

/// A point (cm) of the model in the profile that has `index`, not in one of its holes, and the
/// unit normal of the sketch.
pub(crate) fn sketch_region_point(
    mut sketch: ResolvedDocumentSketch<'_>,
    policy: PrismResolutionPolicy,
    index: usize,
) -> Result<[[f64; 3]; 2], EvaluationFailure> {
    let failed = |cause: String| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause);
    let plane = sketch.plane;
    // The regions are certified in the XY plane (#3918); the point goes back to the real plane.
    sketch.plane = SketchPlane::xy();
    let flat = sketch.plane.normal();
    let weld = policy.for_sketch(&sketch)?.weld;
    let list = resolved_region_list(sketch, policy)?;
    let regions = list.as_ref().map(|list| list.iter_regions());
    let regions = regions.unwrap_or_default();
    let count = regions.len();
    let region = regions.get(index);
    let region = region
        .ok_or_else(|| failed(format!("profile {index}: expected one of {count} profiles")))?;
    let point = analytic_interior_point(region.face(), flat, weld)?;
    let point = point.ok_or_else(|| failed(format!("profile {index}: expected an area")))?;
    let placed = plane.to_model([point.x(), point.y()]);
    let placed = placed.map_err(|cause| failed(cause.to_string()))?;
    Ok([placed, plane.normal()])
}
