// SPDX-License-Identifier: GPL-2.0-only
//! Direction resolution and edge-chain helpers for Ruled Surface (#3918).
use super::super::thicken_offset_chain::{collect_shapes, planar_outward_normal};
use crate::feature::ruled_surface::RuledSurfaceType;
use crate::vec3::{cross, dot};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::{bnd::BoundingBox3, geom_abs::SurfaceType, gp::Point3};
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use std::collections::{BTreeSet, VecDeque};

pub(super) struct DirectionInput<'a> {
    pub(super) ruled_type: RuledSurfaceType,
    pub(super) adjacent_face: Option<&'a Shape>,
    pub(super) mid: Point3,
    pub(super) tangent: [f64; 3],
    pub(super) sweep_vector: Option<[f64; 3]>,
    pub(super) flip: bool,
    pub(super) angle_deg: f64,
}

impl<'a> DirectionInput<'a> {
    pub(super) fn new(
        input: &crate::feature::ruled_surface::ResolvedRuledSurface,
        adjacent_face: Option<&'a Shape>,
        mid: Point3,
        tangent: [f64; 3],
        sweep_vector: Option<[f64; 3]>,
    ) -> Self {
        Self {
            ruled_type: input.ruled_type,
            adjacent_face,
            mid,
            tangent,
            sweep_vector,
            flip: input.flip,
            angle_deg: input.angle_deg,
        }
    }
}

pub(super) fn bfs_edge_chain(
    edge_keys: &[Vec<u8>],
    edges: &[Shape],
    face_edges: &[Vec<Shape>],
    endpoints: &[Vec<[f64; 3]>],
    seed: usize,
) -> Vec<Vec<u8>> {
    let bnd = incident_face_count(face_edges, &edges[seed]) <= 1;
    let ctx = (edges, face_edges, endpoints, bnd);
    let mut state = (
        BTreeSet::from([seed]),
        VecDeque::from([seed]),
        vec![edge_keys[seed].clone()],
    );
    while let Some(cur) = state.1.pop_front() {
        enqueue_chain_neighbors(ctx, edge_keys, cur, &mut state);
    }
    state.2
}

type ChainState = (BTreeSet<usize>, VecDeque<usize>, Vec<Vec<u8>>);

fn enqueue_chain_neighbors(
    ctx: EdgeChainCtx<'_>,
    edge_keys: &[Vec<u8>],
    cur: usize,
    (visited, queue, ordered): &mut ChainState,
) {
    for other in next_chain_edges(ctx, visited, cur) {
        if visited.insert(other) {
            queue.push_back(other);
            ordered.push(edge_keys[other].clone());
        }
    }
}

type EdgeChainCtx<'a> = (&'a [Shape], &'a [Vec<Shape>], &'a [Vec<[f64; 3]>], bool);

fn next_chain_edges(ctx: EdgeChainCtx<'_>, visited: &BTreeSet<usize>, cur: usize) -> Vec<usize> {
    (0..ctx.0.len())
        .filter(|&o| can_chain_edge(ctx, visited, cur, o))
        .collect()
}

fn can_chain_edge(
    (edges, face_edges, endpoints, seed_boundary): EdgeChainCtx<'_>,
    visited: &BTreeSet<usize>,
    cur: usize,
    other: usize,
) -> bool {
    !visited.contains(&other)
        && (!seed_boundary || incident_face_count(face_edges, &edges[other]) <= 1)
        && shares_endpoint(&endpoints[cur], &endpoints[other])
}

fn incident_face_count(face_edges: &[Vec<Shape>], edge: &Shape) -> usize {
    face_edges
        .iter()
        .filter(|fe| fe.iter().any(|candidate| candidate.is_same(edge)))
        .count()
}

pub(super) fn edge_endpoint_positions(edge: &Shape) -> Result<Vec<[f64; 3]>, String> {
    let native = topods::edge(edge).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&native).map_err(|cause| cause.to_string())?;
    let first = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let last = curve.last_parameter().map_err(|cause| cause.to_string())?;
    let p0 = curve.value(first).map_err(|cause| cause.to_string())?;
    let p1 = curve.value(last).map_err(|cause| cause.to_string())?;
    Ok(vec![[p0.x(), p0.y(), p0.z()], [p1.x(), p1.y(), p1.z()]])
}

fn shares_endpoint(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    const TOL_SQ: f64 = 1.0e-8;
    a.iter().any(|pa| {
        b.iter().any(|pb| {
            let (dx, dy, dz) = (pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2]);
            dx * dx + dy * dy + dz * dz <= TOL_SQ
        })
    })
}

pub(super) fn edge_midpoint_and_tangent(edge: &Shape) -> Result<(Point3, [f64; 3]), String> {
    let native = topods::edge(edge).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&native).map_err(|c| c.to_string())?;
    let first = curve.first_parameter().map_err(|c| c.to_string())?;
    let last = curve.last_parameter().map_err(|c| c.to_string())?;
    let mid_param = 0.5 * (first + last);
    let mid = curve.value(mid_param).map_err(|c| c.to_string())?;
    let tangent = curve_tangent_at(&curve, (first, last, mid_param), edge.orientation())?;
    Ok((mid, tangent))
}

fn curve_tangent_at(
    curve: &BRepAdaptorCurve,
    (first, last, mid): (f64, f64, f64),
    orientation: Orientation,
) -> Result<[f64; 3], String> {
    let dt = ((last - first) * 1.0e-4).max(crate::tolerances::CONFUSION_TOL);
    let p_a = curve
        .value((mid - dt).max(first))
        .map_err(|c| c.to_string())?;
    let p_b = curve
        .value((mid + dt).min(last))
        .map_err(|c| c.to_string())?;
    let s = if orientation == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    normalize(scaled_point_diff(p_a, p_b, s))
        .ok_or_else(|| "ruled surface edge: expected a non-degenerate curve tangent".into())
}

fn scaled_point_diff(a: Point3, b: Point3, s: f64) -> [f64; 3] {
    [
        (b.x() - a.x()) * s,
        (b.y() - a.y()) * s,
        (b.z() - a.z()) * s,
    ]
}

pub(super) fn adjacent_face_for_edge<'a>(
    faces: &'a [Shape],
    edge: &Shape,
) -> Result<Option<&'a Shape>, String> {
    for face in faces {
        if collect_shapes(face, ShapeEnum::Edge)?
            .iter()
            .any(|c| c.is_same(edge))
        {
            return Ok(Some(face));
        }
    }
    Ok(None)
}

pub(super) fn resolve_ruled_direction(
    input: &DirectionInput<'_>,
) -> Result<Option<[f64; 3]>, String> {
    let Some(base) = base_ruled_direction(input)? else {
        return Ok(None);
    };
    let oriented = if input.flip {
        [-base[0], -base[1], -base[2]]
    } else {
        base
    };
    let rotated = if input.angle_deg.abs() > crate::tolerances::SINGULARITY_TOL {
        rotate_about_axis(oriented, input.tangent, input.angle_deg.to_radians())
    } else {
        oriented
    };
    Ok(normalize(rotated))
}

fn base_ruled_direction(input: &DirectionInput<'_>) -> Result<Option<[f64; 3]>, String> {
    match input.ruled_type {
        RuledSurfaceType::Normal => {
            let face = input
                .adjacent_face
                .ok_or("ruled surface Normal: expected an edge with an adjacent face")?;
            Ok(Some(outward_face_normal(face, input.mid)?))
        }
        RuledSurfaceType::Tangent => {
            tangent_ruled_direction(input.adjacent_face, input.mid, input.tangent).map(Some)
        }
        RuledSurfaceType::Sweep => sweep_ruled_direction(input.sweep_vector, input.tangent),
    }
}

fn tangent_ruled_direction(
    adjacent_face: Option<&Shape>,
    mid: Point3,
    tangent: [f64; 3],
) -> Result<[f64; 3], String> {
    let face =
        adjacent_face.ok_or("ruled surface Tangent: expected an edge with an adjacent face")?;
    let normal = outward_face_normal(face, mid)?;
    let side = normalize(cross(normal, tangent))
        .ok_or("ruled surface Tangent: edge tangent is collinear with face normal")?;
    let c = shape_bounds_center(face)?;
    let away = [mid.x() - c[0], mid.y() - c[1], mid.z() - c[2]];
    Ok(if dot(side, away) < 0.0 {
        [-side[0], -side[1], -side[2]]
    } else {
        side
    })
}

fn sweep_ruled_direction(
    sweep_vector: Option<[f64; 3]>,
    tangent: [f64; 3],
) -> Result<Option<[f64; 3]>, String> {
    let Some(vec) = sweep_vector else {
        return Ok(None);
    };
    let perp = cross(vec, tangent);
    let perp_len = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    if perp_len <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(
            "ruled surface Sweep: vector direction is collinear with the selected edge".into(),
        );
    }
    Ok(Some(vec))
}

fn outward_face_normal(face: &Shape, point: Point3) -> Result<[f64; 3], String> {
    if let Some(normal) = planar_outward_normal(face)? {
        return Ok(normal);
    }
    let raw = curved_face_normal(face, point)?;
    let sign = if face.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    Ok([raw[0] * sign, raw[1] * sign, raw[2] * sign])
}

fn curved_face_normal(face: &Shape, point: Point3) -> Result<[f64; 3], String> {
    let native = topods::face(face).map_err(|c| c.to_string())?;
    let adaptor = BRepAdaptorSurface::with_face(&native, false).map_err(|c| c.to_string())?;
    match adaptor.get_type().map_err(|c| c.to_string())? {
        SurfaceType::Cylinder => cylinder_radial_normal(&adaptor, point),
        other => Err(format!(
            "ruled surface face type {other:?}: expected a planar or cylindrical face"
        )),
    }
}

fn cylinder_radial_normal(adaptor: &BRepAdaptorSurface, point: Point3) -> Result<[f64; 3], String> {
    let cyl = adaptor.cylinder().map_err(|c| c.to_string())?;
    let loc = *cyl.position().location().coordinates();
    let dir = *cyl.position().direction().coordinates();
    let rel = [point.x() - loc[0], point.y() - loc[1], point.z() - loc[2]];
    let along = dot(rel, dir);
    normalize([
        rel[0] - along * dir[0],
        rel[1] - along * dir[1],
        rel[2] - along * dir[2],
    ])
    .ok_or_else(|| "ruled surface: degenerate cylindrical face normal".to_string())
}

fn shape_bounds_center(shape: &Shape) -> Result<[f64; 3], String> {
    let mut bbox = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bbox, false, false).map_err(|cause| cause.to_string())?;
    let [xmin, ymin, zmin, xmax, ymax, zmax] = bbox.get().map_err(|cause| cause.to_string())?;
    Ok([
        0.5 * (xmin + xmax),
        0.5 * (ymin + ymax),
        0.5 * (zmin + zmax),
    ])
}

fn rotate_about_axis(v: [f64; 3], axis: [f64; 3], radians: f64) -> [f64; 3] {
    let (s, c) = radians.sin_cos();
    let k_cross_v = cross(axis, v);
    let k_dot_v = dot(axis, v);
    [
        v[0] * c + k_cross_v[0] * s + axis[0] * k_dot_v * (1.0 - c),
        v[1] * c + k_cross_v[1] * s + axis[1] * k_dot_v * (1.0 - c),
        v[2] * c + k_cross_v[2] * s + axis[2] * k_dot_v * (1.0 - c),
    ]
}

pub(super) fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len.is_finite() && len > crate::tolerances::SINGULARITY_TOL)
        .then(|| [v[0] / len, v[1] / len, v[2] / len])
}
