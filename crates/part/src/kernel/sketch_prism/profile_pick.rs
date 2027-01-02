// SPDX-License-Identifier: GPL-2.0-only
//! Certified sketch profile picking (atomic region vs. closed authored loop) and fill meshing.
use super::intersecting::ResolvedRegionList;
use super::profile_decline::certify_planar_regions;
pub(super) use super::profile_pick_interior::analytic_interior_point;
use super::profile_pick_interior::{find_closed_loop, subset_profile};
use super::regions::{classify_region_list, input, resolved_region_list};
use super::*;
use crate::{history::ResolvedDocumentSketch, sketch::SketchEntityId};
use martensite_tkbo::profile_extrusion::{PlanarRegion, PlanarRegionSet, ProfileCurveId};
use martensite_tkbrep::topods::Face;
use martensite_tkg3d::top_abs::State;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::brep_class::BRepClassFaceClassifier;
use oblikovati_sketch::SketchKernelService;

/// Result of hovering or clicking a sketch during feature profile selection.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub enum SketchProfilePickTarget {
    /// Pointer is inside one bounded atomic region (index into the sketch's `PlanarRegionSet`).
    Region { index: usize },
    /// Pointer is on the perimeter of a closed authored loop; `curves` are the loop's
    /// authored sketch curves and `regions` are the sorted atomic region indices enclosed by it.
    Loop {
        curves: Vec<SketchEntityId>,
        regions: Vec<usize>,
    },
}

/// Pick either a closed authored loop (when the ray lands on its perimeter within
/// `perimeter_tolerance` in working units) or the single bounded atomic region under the ray.
/// Example: `pick_sketch_profile(sketch, policy, view_line, 0.05)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn pick_sketch_profile(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    ray: [[f64; 3]; 2],
    perimeter_tolerance: f64,
) -> Result<Option<SketchProfilePickTarget>, EvaluationFailure> {
    Ok(pick_profile_with_regions(sketch, policy, ray, perimeter_tolerance)?.map(|(t, _)| t))
}

struct PickContext<'a> {
    geometry: &'a crate::sketch::Sketch2D,
    plane: crate::sketch::SketchPlane,
    point_2d: [f64; 2],
    point_3d: Point3,
    perimeter_tolerance: f64,
    resolution: crate::kernel::PrismResolution,
}

impl<'a> PickContext<'a> {
    fn new(
        sketch: &ResolvedDocumentSketch<'a>,
        (point_2d, point_3d): ([f64; 2], Point3),
        perimeter_tolerance: f64,
        resolution: crate::kernel::PrismResolution,
    ) -> Self {
        Self {
            geometry: sketch.sketch.geometry(),
            plane: sketch.plane,
            point_2d,
            point_3d,
            perimeter_tolerance,
            resolution,
        }
    }
}

fn pick_profile_with_regions(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    [origin, direction]: [[f64; 3]; 2],
    perimeter_tolerance: f64,
) -> Result<Option<(SketchProfilePickTarget, std::sync::Arc<ResolvedRegionList>)>, EvaluationFailure>
{
    let Some(pts) = project_ray_to_sketch(sketch.plane, origin, direction)? else {
        return Ok(None);
    };
    let resolution = policy.for_sketch(&sketch)?;
    let ctx = PickContext::new(&sketch, pts, perimeter_tolerance, resolution);
    let Some(all_regions) = resolved_region_list(sketch, policy)? else {
        return Ok(None);
    };
    Ok(resolve_pick_target(&ctx, &all_regions)?.map(|hit| (hit, all_regions)))
}

fn project_ray_to_sketch(
    plane: crate::sketch::SketchPlane,
    origin: [f64; 3],
    direction: [f64; 3],
) -> Result<Option<([f64; 2], Point3)>, EvaluationFailure> {
    let failed = |cause| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause);
    let min_cos = crate::kernel::SKETCH_PROJECTION_MIN_NORMAL_COSINE;
    let Some(point_2d) =
        crate::kernel::sketch_projection(plane, origin, direction, min_cos).map_err(failed)?
    else {
        return Ok(None);
    };
    let [x, y, z] = plane
        .to_model(point_2d)
        .map_err(|cause| failed(cause.to_string()))?;
    Ok(Some((point_2d, Point3::new(x, y, z))))
}

fn resolve_pick_target(
    ctx: &PickContext<'_>,
    all_regions: &ResolvedRegionList,
) -> Result<Option<SketchProfilePickTarget>, EvaluationFailure> {
    if ctx.perimeter_tolerance.is_finite()
        && ctx.perimeter_tolerance > 0.
        && let Some(hit) = pick_perimeter_loop(ctx, all_regions)?
    {
        return Ok(Some(hit));
    }
    classify_region_list(
        all_regions,
        ctx.point_3d,
        ctx.resolution.weld,
        |index, _| SketchProfilePickTarget::Region { index },
    )
}

/// Triangulate the selected certified sketch regions for viewport prehighlight display.
/// Example: `sketch_profile_region_triangles(sketch, policy, &[0, 2], options)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn sketch_profile_region_triangles(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    region_indices: &[usize],
    options: crate::kernel::PrismMeshOptions,
) -> Result<Vec<crate::kernel::prism::DisplayTriangle>, EvaluationFailure> {
    let Some(regions) = resolved_region_list(sketch, policy)? else {
        return Ok(Vec::new());
    };
    triangulate_region_list(&regions, region_indices, options)
}

fn triangulate_region_list(
    regions: &ResolvedRegionList,
    region_indices: &[usize],
    options: crate::kernel::PrismMeshOptions,
) -> Result<Vec<crate::kernel::prism::DisplayTriangle>, EvaluationFailure> {
    let mut triangles = Vec::new();
    for &index in region_indices {
        extend_region_triangles(regions, index, options, &mut triangles)?;
    }
    Ok(triangles)
}

fn extend_region_triangles(
    regions: &ResolvedRegionList,
    index: usize,
    options: crate::kernel::PrismMeshOptions,
    triangles: &mut Vec<crate::kernel::prism::DisplayTriangle>,
) -> Result<(), EvaluationFailure> {
    let region = regions.region(index).ok_or_else(|| {
        let len = regions.len();
        let msg = format!("sketch profile region index {index}: expected index in 0..{len}");
        Phase::Profile.refused(Kind::InvalidInput, Entity::Body, msg)
    })?;
    let shape = region.face().clone().into_shape();
    let faces = crate::kernel::prism::mesh::body_face_display_triangles(&shape, options)
        .map_err(|cause| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause))?;
    triangles.extend(faces.into_iter().flatten());
    Ok(())
}

fn pick_perimeter_loop(
    ctx: &PickContext<'_>,
    all_regions: &ResolvedRegionList,
) -> Result<Option<SketchProfilePickTarget>, EvaluationFailure> {
    let Some(curve_id) =
        nearest_profile_curve(ctx.geometry, ctx.point_2d, ctx.perimeter_tolerance)?
    else {
        return Ok(None);
    };
    let Some((loop_curves, loop_regions)) =
        build_closed_loop_regions(ctx.geometry, ctx.plane, curve_id, ctx.resolution)?
    else {
        return Ok(None);
    };
    let Some(loop_region) = loop_regions.regions().first() else {
        return Ok(None);
    };
    loop_target_from_face(loop_curves, loop_region.face(), ctx, all_regions)
}

fn loop_target_from_face(
    loop_curves: Vec<ProfileCurveId>,
    loop_face: &Face,
    ctx: &PickContext<'_>,
    all_regions: &ResolvedRegionList,
) -> Result<Option<SketchProfilePickTarget>, EvaluationFailure> {
    let normal = ctx.plane.normal();
    let regions = enclosed_region_indices(all_regions, loop_face, normal, ctx.resolution.weld)?;
    if regions.is_empty() {
        return Ok(None);
    }
    let curves = loop_curves
        .into_iter()
        .map(|id| SketchEntityId(id.0))
        .collect();
    Ok(Some(SketchProfilePickTarget::Loop { curves, regions }))
}

fn build_closed_loop_regions(
    geometry: &crate::sketch::Sketch2D,
    plane: crate::sketch::SketchPlane,
    curve_id: SketchEntityId,
    resolution: crate::kernel::PrismResolution,
) -> Result<Option<(Vec<ProfileCurveId>, PlanarRegionSet)>, EvaluationFailure> {
    let (profile, _) = input::profile(geometry, plane)?;
    let Some(loop_curves) = find_closed_loop(&profile.curves, ProfileCurveId(curve_id.0)) else {
        return Ok(None);
    };
    let loop_profile = subset_profile(&profile, &loop_curves);
    let Ok(loop_regions) = certify_planar_regions(&loop_profile, resolution.kernel()) else {
        return Ok(None);
    };
    Ok(Some((loop_curves, loop_regions)))
}

fn enclosed_region_indices(
    all_regions: &ResolvedRegionList,
    loop_face: &Face,
    normal: [f64; 3],
    weld: f64,
) -> Result<Vec<usize>, EvaluationFailure> {
    let mut enclosed = Vec::new();
    for (index, atomic) in all_regions.iter_regions().into_iter().enumerate() {
        if region_enclosed_by_face(atomic, loop_face, normal, weld)? {
            enclosed.push(index);
        }
    }
    Ok(enclosed)
}

fn nearest_profile_curve(
    geometry: &crate::sketch::Sketch2D,
    point_2d: [f64; 2],
    tolerance: f64,
) -> Result<Option<SketchEntityId>, EvaluationFailure> {
    let mut best: Option<(SketchEntityId, f64)> = None;
    for entity in geometry.profile_curve_ids() {
        let Ok(distance) = SketchKernelService::pick_entity_distance(geometry, entity, point_2d)
        else {
            continue;
        };
        if distance > tolerance {
            continue;
        }
        if best.is_none_or(|(_, best_dist)| distance < best_dist) {
            best = Some((entity, distance));
        }
    }
    Ok(best.map(|(id, _)| id))
}

fn region_enclosed_by_face(
    atomic: &PlanarRegion,
    loop_face: &Face,
    normal: [f64; 3],
    tolerance: f64,
) -> Result<bool, EvaluationFailure> {
    let Some(interior) = analytic_interior_point(atomic.face(), normal, tolerance)? else {
        return Ok(false);
    };
    let classifier = BRepClassFaceClassifier::with_face_point3d(
        loop_face, &interior, tolerance, false, tolerance,
    )
    .map_err(|cause| {
        Phase::Profile.native(Entity::Body, "classify region in loop".into(), cause)
    })?;
    Ok(classifier.state() == State::In)
}

#[cfg(test)]
#[path = "profile_pick_tests.rs"]
mod tests;
