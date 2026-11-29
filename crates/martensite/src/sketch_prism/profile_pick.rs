// SPDX-License-Identifier: GPL-2.0-only
//! Certified sketch profile picking (atomic region vs. closed authored loop) and fill meshing.
use super::intersecting::ResolvedRegionList;
use super::regions::{classify_region_list, input, resolved_region_list};
use super::*;
use crate::planar_curve::{PlanarPickOptionsV1, sketch::SketchPickQuery};
use martensite_tkbo::profile_extrusion::{
    PlanarRegion, ProfileCurve, ProfileCurveId, ProfileVertexId, SketchProfile,
    build_planar_regions,
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topexp,
    topods::{Face, edge},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{ShapeEnum, State},
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{brep_class::BRepClassFaceClassifier, brep_gprop::BRepGProp};
use oblikovati_model::{history::ResolvedDocumentSketch, sketch::SketchEntityId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Result of hovering or clicking a sketch during feature profile selection.
#[derive(Clone, Debug, PartialEq, Eq)]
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

impl SketchProfilePickTarget {
    /// Region indices targeted by this pick, in ascending order.
    /// Example: `target.region_indices()`.
    pub fn region_indices(&self) -> Vec<usize> {
        match self {
            Self::Region { index } => vec![*index],
            Self::Loop { regions, .. } => regions.clone(),
        }
    }
}

/// Pick either a closed authored loop (when the ray lands on its perimeter within
/// `perimeter_tolerance` in working units) or the single bounded atomic region under the ray.
/// Example: `pick_sketch_profile(sketch, policy, view_line, 0.05)?`.
pub fn pick_sketch_profile(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::PrismResolutionPolicy,
    [origin, direction]: [[f64; 3]; 2],
    perimeter_tolerance: f64,
) -> Result<Option<SketchProfilePickTarget>, EvaluationFailure> {
    let failed = |cause| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause);
    let Some(point_2d) = crate::sketch_projection(
        sketch.plane,
        origin,
        direction,
        crate::SKETCH_PROJECTION_MIN_NORMAL_COSINE,
    )
    .map_err(failed)?
    else {
        return Ok(None);
    };
    let [x, y, z] = sketch
        .plane
        .to_model(point_2d)
        .map_err(|cause| failed(cause.to_string()))?;
    let resolution = policy.for_sketch(&sketch)?;
    let geometry = sketch.sketch.geometry();
    let plane = sketch.plane;
    let Some(all_regions) = resolved_region_list(sketch, policy)? else {
        return Ok(None);
    };
    if perimeter_tolerance.is_finite()
        && perimeter_tolerance > 0.
        && let Some(loop_hit) = pick_perimeter_loop(
            geometry,
            plane,
            point_2d,
            perimeter_tolerance,
            resolution,
            &all_regions,
        )?
    {
        return Ok(Some(loop_hit));
    }
    classify_region_list(
        &all_regions,
        Point3::new(x, y, z),
        resolution.weld,
        |index, _| SketchProfilePickTarget::Region { index },
    )
}

/// Pick a profile target and triangulate its regions in a single arrangement pass.
/// Example: `pick_sketch_profile_with_triangles(sketch, policy, ray, 0.04, options)?`.
pub fn pick_sketch_profile_with_triangles(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::PrismResolutionPolicy,
    [origin, direction]: [[f64; 3]; 2],
    perimeter_tolerance: f64,
    options: crate::PrismMeshOptions,
) -> Result<Option<(SketchProfilePickTarget, Vec<crate::prism::DisplayTriangle>)>, EvaluationFailure>
{
    let failed = |cause| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause);
    let Some(point_2d) = crate::sketch_projection(
        sketch.plane,
        origin,
        direction,
        crate::SKETCH_PROJECTION_MIN_NORMAL_COSINE,
    )
    .map_err(failed)?
    else {
        return Ok(None);
    };
    let [x, y, z] = sketch
        .plane
        .to_model(point_2d)
        .map_err(|cause| failed(cause.to_string()))?;
    let resolution = policy.for_sketch(&sketch)?;
    let geometry = sketch.sketch.geometry();
    let plane = sketch.plane;
    let Some(all_regions) = resolved_region_list(sketch, policy)? else {
        return Ok(None);
    };
    let target = if perimeter_tolerance.is_finite() && perimeter_tolerance > 0. {
        pick_perimeter_loop(
            geometry,
            plane,
            point_2d,
            perimeter_tolerance,
            resolution,
            &all_regions,
        )?
    } else {
        None
    };
    let target = match target {
        Some(hit) => Some(hit),
        None => classify_region_list(
            &all_regions,
            Point3::new(x, y, z),
            resolution.weld,
            |index, _| SketchProfilePickTarget::Region { index },
        )?,
    };
    let Some(target) = target else {
        return Ok(None);
    };
    let triangles = triangulate_region_list(&all_regions, &target.region_indices(), options)?;
    Ok(Some((target, triangles)))
}

/// Triangulate the selected certified sketch regions for viewport prehighlight display.
/// Example: `sketch_profile_region_triangles(sketch, policy, &[0, 2], options)?`.
pub fn sketch_profile_region_triangles(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::PrismResolutionPolicy,
    region_indices: &[usize],
    options: crate::PrismMeshOptions,
) -> Result<Vec<crate::prism::DisplayTriangle>, EvaluationFailure> {
    let Some(regions) = resolved_region_list(sketch, policy)? else {
        return Ok(Vec::new());
    };
    triangulate_region_list(&regions, region_indices, options)
}

fn triangulate_region_list(
    regions: &ResolvedRegionList,
    region_indices: &[usize],
    options: crate::PrismMeshOptions,
) -> Result<Vec<crate::prism::DisplayTriangle>, EvaluationFailure> {
    let mut triangles = Vec::new();
    for &index in region_indices {
        let Some(region) = regions.region(index) else {
            return Err(Phase::Profile.refused(
                Kind::InvalidInput,
                Entity::Body,
                format!(
                    "sketch profile region index {index}: expected index in 0..{}",
                    regions.len()
                ),
            ));
        };
        let shape = region.face().clone().into_shape();
        let faces = crate::prism::mesh::body_face_display_triangles(&shape, options)
            .map_err(|cause| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause))?;
        for face in faces {
            triangles.extend(face);
        }
    }
    Ok(triangles)
}

fn pick_perimeter_loop(
    geometry: &oblikovati_model::sketch::Sketch2D,
    plane: oblikovati_model::sketch::SketchPlane,
    point_2d: [f64; 2],
    perimeter_tolerance: f64,
    resolution: crate::PrismResolution,
    all_regions: &ResolvedRegionList,
) -> Result<Option<SketchProfilePickTarget>, EvaluationFailure> {
    let Some(curve_id) = nearest_profile_curve(geometry, point_2d, perimeter_tolerance)? else {
        return Ok(None);
    };
    let (profile, _) = input::profile(geometry, plane)?;
    let Some(loop_curves) = find_closed_loop(&profile.curves, ProfileCurveId(curve_id.0)) else {
        return Ok(None);
    };
    let loop_profile = subset_profile(&profile, &loop_curves);
    let Ok(loop_regions) = build_planar_regions(&loop_profile, resolution.kernel()) else {
        return Ok(None);
    };
    let Some(loop_region) = loop_regions.regions().first() else {
        return Ok(None);
    };
    let normal = plane.normal();
    let mut enclosed = Vec::new();
    for (index, atomic) in all_regions.iter_regions().into_iter().enumerate() {
        if region_enclosed_by_face(atomic, loop_region.face(), normal, resolution.weld)? {
            enclosed.push(index);
        }
    }
    if enclosed.is_empty() {
        return Ok(None);
    }
    Ok(Some(SketchProfilePickTarget::Loop {
        curves: loop_curves
            .into_iter()
            .map(|id| SketchEntityId(id.0))
            .collect(),
        regions: enclosed,
    }))
}

fn nearest_profile_curve(
    geometry: &oblikovati_model::sketch::Sketch2D,
    point_2d: [f64; 2],
    tolerance: f64,
) -> Result<Option<SketchEntityId>, EvaluationFailure> {
    let options = PlanarPickOptionsV1::default();
    let Ok(query) = SketchPickQuery::new(geometry, point_2d, options) else {
        return Ok(None);
    };
    let mut best: Option<(SketchEntityId, f64)> = None;
    for entity in geometry.profile_curve_ids() {
        let Ok(witness) = query.candidate(entity) else {
            continue;
        };
        if witness.distance > tolerance {
            continue;
        }
        if best.is_none_or(|(_, dist)| witness.distance < dist) {
            best = Some((entity, witness.distance));
        }
    }
    Ok(best.map(|(id, _)| id))
}

fn find_closed_loop(
    curves: &[ProfileCurve],
    target: ProfileCurveId,
) -> Option<Vec<ProfileCurveId>> {
    let target_curve = curves.iter().find(|curve| curve_id(curve) == target)?;
    let Some((start, end)) = curve_endpoints(target_curve) else {
        return Some(vec![target]);
    };
    if start == end {
        return Some(vec![target]);
    }
    let mut adj: BTreeMap<ProfileVertexId, Vec<(ProfileVertexId, ProfileCurveId)>> =
        BTreeMap::new();
    for curve in curves {
        let id = curve_id(curve);
        if id == target {
            continue;
        }
        if let Some((u, v)) = curve_endpoints(curve) {
            adj.entry(u).or_default().push((v, id));
            adj.entry(v).or_default().push((u, id));
        }
    }
    let mut parent: BTreeMap<ProfileVertexId, (ProfileVertexId, ProfileCurveId)> = BTreeMap::new();
    let mut visited = BTreeSet::from([end]);
    let mut queue = VecDeque::from([end]);
    while let Some(node) = queue.pop_front() {
        if node == start {
            break;
        }
        if let Some(neighbors) = adj.get(&node) {
            for &(next, edge_id) in neighbors {
                if visited.insert(next) {
                    parent.insert(next, (node, edge_id));
                    queue.push_back(next);
                }
            }
        }
    }
    if !parent.contains_key(&start) {
        return None;
    }
    let mut loop_ids = vec![target];
    let mut cursor = start;
    while cursor != end {
        let &(prev, edge_id) = parent.get(&cursor)?;
        loop_ids.push(edge_id);
        cursor = prev;
    }
    Some(loop_ids)
}

fn curve_id(curve: &ProfileCurve) -> ProfileCurveId {
    match curve {
        ProfileCurve::Line { id, .. }
        | ProfileCurve::Circle { id, .. }
        | ProfileCurve::Arc { id, .. }
        | ProfileCurve::Ellipse { id, .. }
        | ProfileCurve::EllipticArc { id, .. }
        | ProfileCurve::Spline { id, .. } => *id,
    }
}

fn curve_endpoints(curve: &ProfileCurve) -> Option<(ProfileVertexId, ProfileVertexId)> {
    match curve {
        ProfileCurve::Line { start, end, .. }
        | ProfileCurve::Arc { start, end, .. }
        | ProfileCurve::EllipticArc { start, end, .. } => Some((*start, *end)),
        ProfileCurve::Circle { .. }
        | ProfileCurve::Ellipse { .. }
        | ProfileCurve::Spline { .. } => None,
    }
}

fn subset_profile(profile: &SketchProfile, ids: &[ProfileCurveId]) -> SketchProfile {
    let keep: BTreeSet<ProfileCurveId> = ids.iter().copied().collect();
    let curves: Vec<ProfileCurve> = profile
        .curves
        .iter()
        .filter(|curve| keep.contains(&curve_id(curve)))
        .cloned()
        .collect();
    let mut used_vertices = BTreeSet::new();
    for curve in &curves {
        if let Some((start, end)) = curve_endpoints(curve) {
            used_vertices.insert(start);
            used_vertices.insert(end);
        }
    }
    let vertices = profile
        .vertices
        .iter()
        .filter(|vertex| used_vertices.contains(&vertex.id))
        .cloned()
        .collect();
    SketchProfile {
        plane: profile.plane,
        vertices,
        curves,
    }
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

fn analytic_interior_point(
    face: &Face,
    normal: [f64; 3],
    tolerance: f64,
) -> Result<Option<Point3>, EvaluationFailure> {
    let mut props = GProps::default();
    if BRepGProp::surface_properties(face.as_ref(), &mut props, false, false).is_ok() {
        let center = props.centre_of_mass();
        if point_strictly_inside_face(face, &center, tolerance)? {
            return Ok(Some(center));
        }
    }
    let mut edges = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face.as_ref(), ShapeEnum::Edge, &mut edges).map_err(|cause| {
        Phase::Profile.native(Entity::Body, "map region boundary edges".into(), cause)
    })?;
    for index in 1..=edges.extent() {
        let Ok(shape) = edges.find_key(index) else {
            continue;
        };
        let Ok(native_edge) = edge(shape) else {
            continue;
        };
        let Ok(curve) = BRepAdaptorCurve::with_edge(&native_edge) else {
            continue;
        };
        let (Ok(first), Ok(last)) = (curve.first_parameter(), curve.last_parameter()) else {
            continue;
        };
        let span = last - first;
        if !span.is_finite() || span.abs() <= 1e-12 {
            continue;
        }
        let mid_u = 0.5 * (first + last);
        let du = (span * 1e-4).clamp(1e-7, 1e-2);
        let (Ok(mid), Ok(a), Ok(b)) = (
            curve.value(mid_u),
            curve.value((mid_u - du).max(first)),
            curve.value((mid_u + du).min(last)),
        ) else {
            continue;
        };
        let tan = [b.x() - a.x(), b.y() - a.y(), b.z() - a.z()];
        let perp = [
            normal[1] * tan[2] - normal[2] * tan[1],
            normal[2] * tan[0] - normal[0] * tan[2],
            normal[0] * tan[1] - normal[1] * tan[0],
        ];
        let len = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
        if !len.is_finite() || len <= 1e-12 {
            continue;
        }
        let unit = [perp[0] / len, perp[1] / len, perp[2] / len];
        for step in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
            for sign in [1., -1.] {
                let candidate = Point3::new(
                    mid.x() + sign * step * unit[0],
                    mid.y() + sign * step * unit[1],
                    mid.z() + sign * step * unit[2],
                );
                if point_strictly_inside_face(face, &candidate, tolerance)? {
                    return Ok(Some(candidate));
                }
            }
        }
    }
    Ok(None)
}

fn point_strictly_inside_face(
    face: &Face,
    point: &Point3,
    tolerance: f64,
) -> Result<bool, EvaluationFailure> {
    let classifier =
        BRepClassFaceClassifier::with_face_point3d(face, point, tolerance, false, tolerance)
            .map_err(|cause| {
                Phase::Profile.native(Entity::Body, "classify interior point".into(), cause)
            })?;
    Ok(classifier.state() == State::In)
}

#[cfg(test)]
#[path = "../../tests/unit/profile_pick.rs"]
mod tests;
