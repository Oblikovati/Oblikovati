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
            is_closed_solid,
            ..RepairBodyDiagnostic::default()
        });
    }
    let coedges = collect_all_coedges(&faces)?;
    let (adjacency, face_orientation_issues) = build_coedge_adjacency(faces.len(), &coedges);
    let flipped_face_indices = compute_minimal_flip_set(&adjacency);
    Ok(RepairBodyDiagnostic {
        face_orientation_issues,
        is_closed_solid,
        flipped_face_indices,
    })
}

fn collect_all_coedges(faces: &[Shape]) -> Result<Vec<DirectedCoedge>, String> {
    let mut coedges = Vec::new();
    for (face_index, face) in faces.iter().enumerate() {
        collect_face_coedges(face_index, face, &mut coedges)?;
    }
    Ok(coedges)
}

fn build_coedge_adjacency(
    face_count: usize,
    coedges: &[DirectedCoedge],
) -> (Vec<Vec<(usize, bool)>>, usize) {
    let mut adjacency = vec![Vec::new(); face_count];
    let mut matched = vec![false; coedges.len()];
    let mut issues = 0usize;
    for i in 0..coedges.len() {
        let Some((j, opposite)) = find_coedge_partner(coedges, &matched, i) else {
            continue;
        };
        (matched[i], matched[j]) = (true, true);
        issues += usize::from(!opposite);
        let (fa, fb) = (coedges[i].face_index, coedges[j].face_index);
        adjacency[fa].push((fb, opposite));
        adjacency[fb].push((fa, opposite));
    }
    (adjacency, issues)
}

fn find_coedge_partner(
    coedges: &[DirectedCoedge],
    matched: &[bool],
    index: usize,
) -> Option<(usize, bool)> {
    if matched[index] {
        return None;
    }
    let a = coedges[index];
    coedges
        .iter()
        .enumerate()
        .skip(index + 1)
        .filter(|&(j, b)| !matched[j] && b.face_index != a.face_index)
        .find_map(|(j, b)| coedge_pair_relation(a, *b).map(|opp| (j, opp)))
}

fn collect_face_coedges(
    face_index: usize,
    face: &Shape,
    out: &mut Vec<DirectedCoedge>,
) -> Result<(), String> {
    let face_flipped = face.orientation() == Orientation::Reversed;
    let forward_face = face.oriented(Orientation::Forward);
    let mut exp = Explorer::new(&forward_face, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|c| c.to_string())?;
    while exp.more() {
        push_oriented_coedge(face_index, face_flipped, exp.current(), out)?;
        exp.next().map_err(|c| c.to_string())?;
    }
    Ok(())
}

fn push_oriented_coedge(
    face_index: usize,
    face_flipped: bool,
    edge: &Shape,
    out: &mut Vec<DirectedCoedge>,
) -> Result<(), String> {
    let flipped = (edge.orientation() == Orientation::Reversed) ^ face_flipped;
    if let Some([p0, p1, mid]) = sample_edge_points(edge)? {
        let (start, end) = if flipped { (p1, p0) } else { (p0, p1) };
        out.push(DirectedCoedge {
            face_index,
            start,
            end,
            mid,
        });
    }
    Ok(())
}

fn sample_edge_points(edge_shape: &Shape) -> Result<Option<[[f64; 3]; 3]>, String> {
    let native = topods::edge(edge_shape).map_err(|c| c.to_string())?;
    let Ok(curve) = BRepAdaptorCurve::with_edge(&native) else {
        return Ok(None);
    };
    let Some((first, last)) = valid_curve_range(&curve)? else {
        return Ok(None);
    };
    let p0 = point_coords(curve.value(first).map_err(|c| c.to_string())?);
    let p1 = point_coords(curve.value(last).map_err(|c| c.to_string())?);
    let mid = point_coords(
        curve
            .value(0.5 * (first + last))
            .map_err(|c| c.to_string())?,
    );
    let tol = crate::tolerances::DIRECTION_TOL;
    Ok((dist3(p0, p1) > tol || dist3(p0, mid) > tol).then_some([p0, p1, mid]))
}

fn valid_curve_range(curve: &BRepAdaptorCurve) -> Result<Option<(f64, f64)>, String> {
    let first = curve.first_parameter().map_err(|c| c.to_string())?;
    let last = curve.last_parameter().map_err(|c| c.to_string())?;
    let valid = first.is_finite()
        && last.is_finite()
        && (last - first).abs() > crate::tolerances::SINGULARITY_TOL;
    Ok(valid.then_some((first, last)))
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
        if color[start].is_none() {
            flips.extend(bfs_component_flips(adjacency, start, &mut color));
        }
    }
    flips.sort_unstable();
    flips
}

fn bfs_component_flips(
    adjacency: &[Vec<(usize, bool)>],
    start: usize,
    color: &mut [Option<bool>],
) -> Vec<usize> {
    let (mut queue, mut groups) = (VecDeque::from([start]), (Vec::new(), Vec::new()));
    color[start] = Some(false);
    while let Some(u) = queue.pop_front() {
        let cu = color[u].unwrap_or(false);
        if cu {
            groups.1.push(u);
        } else {
            groups.0.push(u);
        }
        enqueue_neighbors(&adjacency[u], cu, color, &mut queue);
    }
    select_minority_group(groups.0, groups.1)
}

fn select_minority_group(g_false: Vec<usize>, g_true: Vec<usize>) -> Vec<usize> {
    if g_true.is_empty() || g_false.is_empty() {
        return Vec::new();
    }
    if g_true.len() <= g_false.len() {
        g_true
    } else {
        g_false
    }
}

fn enqueue_neighbors(
    neighbors: &[(usize, bool)],
    cu: bool,
    color: &mut [Option<bool>],
    queue: &mut VecDeque<usize>,
) {
    for &(v, consistent) in neighbors {
        if color[v].is_none() {
            color[v] = Some(if consistent { cu } else { !cu });
            queue.push_back(v);
        }
    }
}

/// Compute a 3D face anchor point and outward unit normal respecting `face.orientation()`.
/// Example: `let arrow = face_centroid_and_normal(&face)?;`.
pub(crate) fn face_centroid_and_normal(face: &Shape) -> Result<RepairFaceNormalArrow, String> {
    let native = topods::face(face).map_err(|c| c.to_string())?;
    let adaptor = BRepAdaptorSurface::with_face(&native, false).map_err(|c| c.to_string())?;
    let sign = if face.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    let (u_mid, v_mid) = surface_mid_params(&adaptor);
    let origin = face_vertex_centroid(face)?
        .or_else(|| adaptor.value(u_mid, v_mid).ok().map(point_coords))
        .unwrap_or([0.0; 3]);
    let unit = normalize(surface_raw_normal(&adaptor, u_mid, v_mid)?).unwrap_or([0.0, 0.0, 1.0]);
    Ok(RepairFaceNormalArrow {
        origin,
        normal: [unit[0] * sign, unit[1] * sign, unit[2] * sign],
    })
}

fn surface_mid_params(adaptor: &BRepAdaptorSurface) -> (f64, f64) {
    let u = 0.5
        * (adaptor.first_u_parameter().unwrap_or(0.0) + adaptor.last_u_parameter().unwrap_or(0.0));
    let v = 0.5
        * (adaptor.first_v_parameter().unwrap_or(0.0) + adaptor.last_v_parameter().unwrap_or(0.0));
    (u, v)
}

fn surface_raw_normal(
    adaptor: &BRepAdaptorSurface,
    u_mid: f64,
    v_mid: f64,
) -> Result<[f64; 3], String> {
    if adaptor.get_type().map_err(|c| c.to_string())? == SurfaceType::Plane {
        let plane = adaptor.plane().map_err(|c| c.to_string())?;
        return Ok(*plane.position().direction().coordinates());
    }
    let d1 = adaptor.d1(u_mid, v_mid).map_err(|c| c.to_string())?;
    let (du, dv) = (d1.d1u, d1.d1v);
    let cross = [
        du.y() * dv.z() - du.z() * dv.y(),
        du.z() * dv.x() - du.x() * dv.z(),
        du.x() * dv.y() - du.y() * dv.x(),
    ];
    Ok(normalize(cross).unwrap_or([0.0, 0.0, 1.0]))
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
    let segments = edges
        .iter()
        .map(|e| {
            sample_edge_points(e)?
                .map(|[p0, p1, _]| (p0, p1))
                .ok_or_else(|| "repair boundary patch: expected non-degenerate edges".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let chain = order_connected_chain(&segments)?;
    if chain.len() < 3 {
        return Err("repair boundary patch: expected at least three distinct corners".into());
    }
    polygon_face_from_chain(&chain)
}

fn polygon_face_from_chain(chain: &[[f64; 3]]) -> Result<Shape, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for &[x, y, z] in chain {
        poly.add_point(Point3::new(x, y, z))
            .map_err(|c| format!("repair boundary patch vertex: {c}"))?;
    }
    poly.close()
        .map_err(|c| format!("repair boundary patch close: {c}"))?;
    let wire = poly
        .wire()
        .map_err(|c| format!("repair boundary patch wire: {c}"))?;
    let face = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|c| format!("repair boundary patch face: {c}"))?
        .face()
        .map_err(|c| format!("repair boundary patch face extract: {c}"))?;
    Ok(face.into())
}

fn order_connected_chain(segments: &[([f64; 3], [f64; 3])]) -> Result<Vec<[f64; 3]>, String> {
    let mut remaining: Vec<([f64; 3], [f64; 3])> = segments.to_vec();
    let (first_a, first_b) = remaining.remove(0);
    let mut chain = vec![first_a, first_b];
    while !remaining.is_empty() {
        if !try_extend_chain(&mut chain, &mut remaining) {
            return Err("repair boundary patch: selected edges must form a connected chain".into());
        }
    }
    if chain.len() > 2 && dist3(chain[0], *chain.last().unwrap_or(&chain[0])) <= POINT_MATCH_TOL_CM
    {
        chain.pop();
    }
    Ok(chain)
}

fn try_extend_chain(chain: &mut Vec<[f64; 3]>, remaining: &mut Vec<([f64; 3], [f64; 3])>) -> bool {
    let (head, tail) = (chain[0], *chain.last().unwrap_or(&chain[0]));
    for idx in 0..remaining.len() {
        let Some((at_head, point)) = match_chain_segment(head, tail, remaining[idx]) else {
            continue;
        };
        if at_head {
            chain.insert(0, point);
        } else {
            chain.push(point);
        }
        remaining.remove(idx);
        return true;
    }
    false
}

fn match_chain_segment(
    head: [f64; 3],
    tail: [f64; 3],
    (a, b): ([f64; 3], [f64; 3]),
) -> Option<(bool, [f64; 3])> {
    if dist3(tail, a) <= POINT_MATCH_TOL_CM {
        Some((false, b))
    } else if dist3(tail, b) <= POINT_MATCH_TOL_CM {
        Some((false, a))
    } else if dist3(head, a) <= POINT_MATCH_TOL_CM {
        Some((true, b))
    } else if dist3(head, b) <= POINT_MATCH_TOL_CM {
        Some((true, a))
    } else {
        None
    }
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
