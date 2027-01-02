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
    let plane = sketch.plane;
    sketch.plane = SketchPlane::xy();
    let pt = region_interior_xy(sketch, policy, index)?;
    let placed = plane.to_model(pt).map_err(|c| profile_err(c.to_string()))?;
    Ok([placed, plane.normal()])
}

fn region_interior_xy(
    sketch: ResolvedDocumentSketch<'_>,
    policy: PrismResolutionPolicy,
    index: usize,
) -> Result<[f64; 2], EvaluationFailure> {
    let weld = policy.for_sketch(&sketch)?.weld;
    let list = resolved_region_list(sketch, policy)?;
    let regions = list.as_ref().map(|l| l.iter_regions()).unwrap_or_default();
    let region = regions.get(index).ok_or_else(|| {
        let len = regions.len();
        profile_err(format!("profile {index}: expected one of {len} profiles"))
    })?;
    let pt = analytic_interior_point(region.face(), SketchPlane::xy().normal(), weld)?
        .ok_or_else(|| profile_err(format!("profile {index}: expected an area")))?;
    Ok([pt.x(), pt.y()])
}

fn profile_err(cause: String) -> EvaluationFailure {
    Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause)
}
