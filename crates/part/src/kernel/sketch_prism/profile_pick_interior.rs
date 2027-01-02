// SPDX-License-Identifier: GPL-2.0-only
//! Closed-loop traversal, profile subsetting, and analytic interior-point probing for profile picking.
use super::*;
use martensite_tkbo::profile_extrusion::{
    ProfileCurve, ProfileCurveId, ProfileVertexId, SketchProfile,
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topexp,
    topods::{Edge, Face, edge},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{ShapeEnum, State},
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{brep_class::BRepClassFaceClassifier, brep_gprop::BRepGProp};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type CurveAdjacency = BTreeMap<ProfileVertexId, Vec<(ProfileVertexId, ProfileCurveId)>>;
type ParentMap = BTreeMap<ProfileVertexId, (ProfileVertexId, ProfileCurveId)>;

pub(super) fn find_closed_loop(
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
    let adj = build_curve_adjacency(curves, target);
    let parent = bfs_vertex_path(&adj, end, start);
    reconstruct_loop(&parent, target, start, end)
}

fn build_curve_adjacency(curves: &[ProfileCurve], exclude: ProfileCurveId) -> CurveAdjacency {
    let mut adj: CurveAdjacency = BTreeMap::new();
    for curve in curves {
        let id = curve_id(curve);
        if id == exclude {
            continue;
        }
        if let Some((u, v)) = curve_endpoints(curve) {
            adj.entry(u).or_default().push((v, id));
            adj.entry(v).or_default().push((u, id));
        }
    }
    adj
}

fn bfs_vertex_path(
    adj: &CurveAdjacency,
    origin: ProfileVertexId,
    goal: ProfileVertexId,
) -> ParentMap {
    let mut parent = BTreeMap::new();
    let mut visited = BTreeSet::from([origin]);
    let mut queue = VecDeque::from([origin]);
    while let Some(node) = queue.pop_front() {
        if node == goal {
            break;
        }
        enqueue_neighbors(adj, node, &mut visited, &mut parent, &mut queue);
    }
    parent
}

fn enqueue_neighbors(
    adj: &CurveAdjacency,
    node: ProfileVertexId,
    visited: &mut BTreeSet<ProfileVertexId>,
    parent: &mut ParentMap,
    queue: &mut VecDeque<ProfileVertexId>,
) {
    for &(next, edge_id) in adj.get(&node).into_iter().flatten() {
        if visited.insert(next) {
            parent.insert(next, (node, edge_id));
            queue.push_back(next);
        }
    }
}

fn reconstruct_loop(
    parent: &ParentMap,
    target: ProfileCurveId,
    start: ProfileVertexId,
    end: ProfileVertexId,
) -> Option<Vec<ProfileCurveId>> {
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

pub(super) fn subset_profile(profile: &SketchProfile, ids: &[ProfileCurveId]) -> SketchProfile {
    let curves = filter_curves(profile, ids);
    let used = collect_used_vertices(&curves);
    let vertices = profile
        .vertices
        .iter()
        .filter(|v| used.contains(&v.id))
        .cloned()
        .collect();
    SketchProfile {
        plane: profile.plane,
        vertices,
        curves,
    }
}

fn filter_curves(profile: &SketchProfile, ids: &[ProfileCurveId]) -> Vec<ProfileCurve> {
    let keep: BTreeSet<ProfileCurveId> = ids.iter().copied().collect();
    profile
        .curves
        .iter()
        .filter(|c| keep.contains(&curve_id(c)))
        .cloned()
        .collect()
}

fn collect_used_vertices(curves: &[ProfileCurve]) -> BTreeSet<ProfileVertexId> {
    let mut used = BTreeSet::new();
    for curve in curves {
        if let Some((start, end)) = curve_endpoints(curve) {
            used.insert(start);
            used.insert(end);
        }
    }
    used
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

pub(super) fn analytic_interior_point(
    face: &Face,
    normal: [f64; 3],
    tolerance: f64,
) -> Result<Option<Point3>, EvaluationFailure> {
    if let Some(center) = face_centroid_if_inside(face, tolerance)? {
        return Ok(Some(center));
    }
    let edges = map_face_edges(face)?;
    for index in 1..=edges.extent() {
        let Ok(native_edge) = edges.find_key(index).and_then(edge) else {
            continue;
        };
        if let Some(pt) = probe_edge_interior(face, &native_edge, normal, tolerance)? {
            return Ok(Some(pt));
        }
    }
    Ok(None)
}

fn map_face_edges(face: &Face) -> Result<IndexedMapOfShape, EvaluationFailure> {
    let mut edges = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face.as_ref(), ShapeEnum::Edge, &mut edges).map_err(|cause| {
        Phase::Profile.native(Entity::Body, "map region boundary edges".into(), cause)
    })?;
    Ok(edges)
}

fn face_centroid_if_inside(
    face: &Face,
    tolerance: f64,
) -> Result<Option<Point3>, EvaluationFailure> {
    let mut props = GProps::default();
    if BRepGProp::surface_properties(face.as_ref(), &mut props, false, false).is_ok() {
        let center = props.centre_of_mass();
        if point_strictly_inside_face(face, &center, tolerance)? {
            return Ok(Some(center));
        }
    }
    Ok(None)
}

const INTERIOR_PROBE_STEPS: [f64; 5] = [
    1e-2,
    1e-3,
    1e-4,
    crate::tolerances::COARSE_SOLVER_TOL,
    crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
];

fn probe_edge_interior(
    face: &Face,
    native_edge: &Edge,
    normal: [f64; 3],
    tolerance: f64,
) -> Result<Option<Point3>, EvaluationFailure> {
    let Some((mid, unit)) = edge_midpoint_and_normal(native_edge, normal) else {
        return Ok(None);
    };
    for step in INTERIOR_PROBE_STEPS {
        if let Some(pt) = probe_at_step(face, &mid, unit, step, tolerance)? {
            return Ok(Some(pt));
        }
    }
    Ok(None)
}

fn probe_at_step(
    face: &Face,
    mid: &Point3,
    unit: [f64; 3],
    step: f64,
    tolerance: f64,
) -> Result<Option<Point3>, EvaluationFailure> {
    for sign in [1., -1.] {
        let candidate = offset_point(mid, unit, sign * step);
        if point_strictly_inside_face(face, &candidate, tolerance)? {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

fn edge_midpoint_and_normal(native_edge: &Edge, normal: [f64; 3]) -> Option<(Point3, [f64; 3])> {
    let curve = BRepAdaptorCurve::with_edge(native_edge).ok()?;
    let (first, last) = (curve.first_parameter().ok()?, curve.last_parameter().ok()?);
    let span = last - first;
    if !span.is_finite() || span.abs() <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    let mid_u = 0.5 * (first + last);
    let du = (span * 1e-4).clamp(crate::tolerances::CONFUSION_TOL, 1e-2);
    let mid = curve.value(mid_u).ok()?;
    let a = curve.value((mid_u - du).max(first)).ok()?;
    let b = curve.value((mid_u + du).min(last)).ok()?;
    let unit = unit_in_plane_normal(normal, [b.x() - a.x(), b.y() - a.y(), b.z() - a.z()])?;
    Some((mid, unit))
}

fn unit_in_plane_normal(normal: [f64; 3], tan: [f64; 3]) -> Option<[f64; 3]> {
    let perp = [
        normal[1] * tan[2] - normal[2] * tan[1],
        normal[2] * tan[0] - normal[0] * tan[2],
        normal[0] * tan[1] - normal[1] * tan[0],
    ];
    let len = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([perp[0] / len, perp[1] / len, perp[2] / len])
}

fn offset_point(mid: &Point3, unit: [f64; 3], delta: f64) -> Point3 {
    Point3::new(
        mid.x() + delta * unit[0],
        mid.y() + delta * unit[1],
        mid.z() + delta * unit[2],
    )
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
