// SPDX-License-Identifier: GPL-2.0-only
//! Exact B-rep orientation diagnostics, face normal arrow, and planar patch preview for Repair Bodies (#3918).
use super::thicken_offset_chain::collect_shapes;
use crate::kernel::prism::mesh::{DisplayTriangle, PrismMeshOptions, body_face_display_triangles};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::{geom_abs::SurfaceType, gp::Point3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon};
use std::collections::VecDeque;

const COEDGE_MATCH_TOL_CM: f64 = 1.0e-3;
const POINT_MATCH_TOL_CM: f64 = 1.0e-3;

/// Topological error diagnostic reported by Find Errors / Heal Errors in the Repair environment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepairBodyDiagnostic {
    pub face_orientation_issues: usize,
    pub is_closed_solid: bool,
    pub flipped_face_indices: Vec<usize>,
}

/// 3D anchor and unit normal vector for the Reverse Normal direction arrow preview.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RepairFaceNormalArrow {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
}

#[derive(Clone, Copy, Debug)]
struct DirectedCoedge {
    face_index: usize,
    start: [f64; 3],
    end: [f64; 3],
    mid: [f64; 3],
}

/// Analyze a repair body for manifold face-orientation mismatches and compute the minimal heal flip set.
/// Example: `let diag = diagnose_shape_orientation(&shape)?;`.
pub(crate) fn diagnose_shape_orientation(shape: &Shape) -> Result<RepairBodyDiagnostic, String> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    let is_closed_solid = matches!(shape.shape_type(), Ok(ShapeEnum::Solid));
    if faces.is_empty() {
        return Ok(RepairBodyDiagnostic {
            face_orientation_issues: 0,
            is_closed_solid,
            flipped_face_indices: Vec::new(),
        });
    }
    let mut coedges = Vec::new();
    for (face_index, face) in faces.iter().enumerate() {
        collect_face_coedges(face_index, face, &mut coedges)?;
    }

    let mut adjacency: Vec<Vec<(usize, bool)>> = vec![Vec::new(); faces.len()];
    let mut face_orientation_issues = 0usize;
    let mut matched = vec![false; coedges.len()];

    for i in 0..coedges.len() {
        if matched[i] {
            continue;
        }
        let a = coedges[i];
        let mut partner = None;
        for (j, b) in coedges.iter().enumerate().skip(i + 1) {
            if matched[j] || b.face_index == a.face_index {
                continue;
            }
            if let Some(opposite) = coedge_pair_relation(a, *b) {
                partner = Some((j, opposite));
                break;
            }
        }
        let Some((j, opposite)) = partner else {
            continue;
        };
        matched[i] = true;
        matched[j] = true;
        let fb = coedges[j].face_index;
        if !opposite {
            face_orientation_issues += 1;
        }
        adjacency[a.face_index].push((fb, opposite));
        adjacency[fb].push((a.face_index, opposite));
    }

    let flipped_face_indices = compute_minimal_flip_set(&adjacency);
    Ok(RepairBodyDiagnostic {
        face_orientation_issues,
        is_closed_solid,
        flipped_face_indices,
    })
}

fn collect_face_coedges(
    face_index: usize,
    face: &Shape,
    out: &mut Vec<DirectedCoedge>,
) -> Result<(), String> {
    let face_flipped = face.orientation() == Orientation::Reversed;
    let forward_face = face.oriented(Orientation::Forward);
    let mut explorer = Explorer::new(&forward_face, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| cause.to_string())?;
    while explorer.more() {
        let edge_shape = explorer.current();
        let edge_flipped = (edge_shape.orientation() == Orientation::Reversed) ^ face_flipped;
        if let Some([p0, p1, mid]) = sample_edge_points(edge_shape)? {
            let (start, end) = if edge_flipped { (p1, p0) } else { (p0, p1) };
            out.push(DirectedCoedge {
                face_index,
                start,
                end,
                mid,
            });
        }
        explorer.next().map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn sample_edge_points(edge_shape: &Shape) -> Result<Option<[[f64; 3]; 3]>, String> {
    let native = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    let Ok(curve) = BRepAdaptorCurve::with_edge(&native) else {
        return Ok(None);
    };
    let first = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let last = curve.last_parameter().map_err(|cause| cause.to_string())?;
    if !first.is_finite()
        || !last.is_finite()
        || (last - first).abs() <= crate::tolerances::SINGULARITY_TOL
    {
        return Ok(None);
    }
    let p0 = point_coords(curve.value(first).map_err(|cause| cause.to_string())?);
    let p1 = point_coords(curve.value(last).map_err(|cause| cause.to_string())?);
    let mid = point_coords(
        curve
            .value(0.5 * (first + last))
            .map_err(|cause| cause.to_string())?,
    );
    if dist3(p0, p1) <= crate::tolerances::DIRECTION_TOL
        && dist3(p0, mid) <= crate::tolerances::DIRECTION_TOL
    {
        return Ok(None);
    }
    Ok(Some([p0, p1, mid]))
}

fn coedge_pair_relation(a: DirectedCoedge, b: DirectedCoedge) -> Option<bool> {
    if dist3(a.mid, b.mid) > COEDGE_MATCH_TOL_CM {
        return None;
    }
    if dist3(a.start, b.end) <= COEDGE_MATCH_TOL_CM && dist3(a.end, b.start) <= COEDGE_MATCH_TOL_CM
    {
        return Some(true);
    }
    if dist3(a.start, b.start) <= COEDGE_MATCH_TOL_CM && dist3(a.end, b.end) <= COEDGE_MATCH_TOL_CM
    {
        return Some(false);
    }
    None
}

fn compute_minimal_flip_set(adjacency: &[Vec<(usize, bool)>]) -> Vec<usize> {
    let mut color: Vec<Option<bool>> = vec![None; adjacency.len()];
    let mut flips = Vec::new();
    for start in 0..adjacency.len() {
        if color[start].is_some() {
            continue;
        }
        let mut queue = VecDeque::new();
        let mut group_false = Vec::new();
        let mut group_true = Vec::new();
        color[start] = Some(false);
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            let cu = color[u].unwrap_or(false);
            if cu {
                group_true.push(u);
            } else {
                group_false.push(u);
            }
            for &(v, consistent) in &adjacency[u] {
                let desired = if consistent { cu } else { !cu };
                if color[v].is_none() {
                    color[v] = Some(desired);
                    queue.push_back(v);
                }
            }
        }
        if !group_true.is_empty() && !group_false.is_empty() {
            let minority = if group_true.len() <= group_false.len() {
                group_true
            } else {
                group_false
            };
            flips.extend(minority);
        }
    }
    flips.sort_unstable();
    flips
}

/// Compute a 3D face anchor point and outward unit normal respecting `face.orientation()`.
/// Example: `let arrow = face_centroid_and_normal(&face)?;`.
pub(crate) fn face_centroid_and_normal(face: &Shape) -> Result<RepairFaceNormalArrow, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    let sign = if face.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    let u_mid = 0.5
        * (adaptor.first_u_parameter().unwrap_or(0.0) + adaptor.last_u_parameter().unwrap_or(0.0));
    let v_mid = 0.5
        * (adaptor.first_v_parameter().unwrap_or(0.0) + adaptor.last_v_parameter().unwrap_or(0.0));
    let origin = face_vertex_centroid(face)?
        .or_else(|| adaptor.value(u_mid, v_mid).ok().map(point_coords))
        .unwrap_or([0.0; 3]);
    let raw_normal = match adaptor.get_type().map_err(|cause| cause.to_string())? {
        SurfaceType::Plane => *adaptor
            .plane()
            .map_err(|cause| cause.to_string())?
            .position()
            .direction()
            .coordinates(),
        _ => {
            let d1 = adaptor
                .d1(u_mid, v_mid)
                .map_err(|cause| cause.to_string())?;
            let du = d1.d1u;
            let dv = d1.d1v;
            let cross = [
                du.y() * dv.z() - du.z() * dv.y(),
                du.z() * dv.x() - du.x() * dv.z(),
                du.x() * dv.y() - du.y() * dv.x(),
            ];
            normalize(cross).unwrap_or([0.0, 0.0, 1.0])
        }
    };
    let unit = normalize(raw_normal).unwrap_or([0.0, 0.0, 1.0]);
    Ok(RepairFaceNormalArrow {
        origin,
        normal: [unit[0] * sign, unit[1] * sign, unit[2] * sign],
    })
}

fn face_vertex_centroid(face: &Shape) -> Result<Option<[f64; 3]>, String> {
    let edges = collect_shapes(face, ShapeEnum::Edge)?;
    let mut sum = [0.0_f64; 3];
    let mut count = 0usize;
    for edge in &edges {
        if let Some([p0, p1, _]) = sample_edge_points(edge)? {
            for axis in 0..3 {
                sum[axis] += 0.5 * (p0[axis] + p1[axis]);
            }
            count += 1;
        }
    }
    Ok((count > 0).then(|| sum.map(|v| v / count as f64)))
}

/// Construct a real planar B-rep patch face from two or more connected coplanar edges and mesh it.
pub(crate) fn preview_patch_triangles(
    edges: &[Shape],
    options: PrismMeshOptions,
) -> Result<Vec<DisplayTriangle>, String> {
    let shape = build_planar_patch_shape(edges)?;
    let faces = body_face_display_triangles(&shape, options)?;
    Ok(faces.into_iter().flatten().collect())
}

pub(crate) fn build_planar_patch_shape(edges: &[Shape]) -> Result<Shape, String> {
    if edges.len() < 2 {
        return Err("repair boundary patch: expected at least two connected boundary edges".into());
    }
    let mut segments = Vec::with_capacity(edges.len());
    for edge in edges {
        let Some([p0, p1, _]) = sample_edge_points(edge)? else {
            return Err("repair boundary patch: expected non-degenerate edges".into());
        };
        segments.push((p0, p1));
    }
    let chain = order_connected_chain(&segments)?;
    if chain.len() < 3 {
        return Err("repair boundary patch: expected at least three distinct corners".into());
    }
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for &[x, y, z] in &chain {
        poly.add_point(Point3::new(x, y, z))
            .map_err(|cause| format!("repair boundary patch vertex: {cause}"))?;
    }
    poly.close()
        .map_err(|cause| format!("repair boundary patch close: {cause}"))?;
    let wire = poly
        .wire()
        .map_err(|cause| format!("repair boundary patch wire: {cause}"))?;
    let face: Shape = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| format!("repair boundary patch face: {cause}"))?
        .face()
        .map_err(|cause| format!("repair boundary patch face extract: {cause}"))?
        .into();
    Ok(face)
}

fn order_connected_chain(segments: &[([f64; 3], [f64; 3])]) -> Result<Vec<[f64; 3]>, String> {
    let mut remaining: Vec<([f64; 3], [f64; 3])> = segments.to_vec();
    let (first_a, first_b) = remaining.remove(0);
    let mut chain = vec![first_a, first_b];
    while !remaining.is_empty() {
        let head = chain[0];
        let tail = *chain.last().unwrap_or(&head);
        let mut extended = false;
        for idx in 0..remaining.len() {
            let (a, b) = remaining[idx];
            if dist3(tail, a) <= POINT_MATCH_TOL_CM {
                chain.push(b);
                remaining.remove(idx);
                extended = true;
                break;
            }
            if dist3(tail, b) <= POINT_MATCH_TOL_CM {
                chain.push(a);
                remaining.remove(idx);
                extended = true;
                break;
            }
            if dist3(head, a) <= POINT_MATCH_TOL_CM {
                chain.insert(0, b);
                remaining.remove(idx);
                extended = true;
                break;
            }
            if dist3(head, b) <= POINT_MATCH_TOL_CM {
                chain.insert(0, a);
                remaining.remove(idx);
                extended = true;
                break;
            }
        }
        if !extended {
            return Err("repair boundary patch: selected edges must form a connected chain".into());
        }
    }
    if chain.len() > 2 && dist3(chain[0], *chain.last().unwrap_or(&chain[0])) <= POINT_MATCH_TOL_CM
    {
        chain.pop();
    }
    Ok(chain)
}

fn point_coords(pt: Point3) -> [f64; 3] {
    [pt.x(), pt.y(), pt.z()]
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len.is_finite() && len > crate::tolerances::SINGULARITY_TOL)
        .then(|| [v[0] / len, v[1] / len, v[2] / len])
}
