// SPDX-License-Identifier: GPL-2.0-only
//! Eligibility queries, B-rep connected face chaining, and curve imprint overlays for Part Modify Mark (#3918).
use super::NamedSolid;
use crate::kernel::{DisplayTriangle, prism::FaceLines};
use crate::{
    feature::mark::{MarkType, ResolvedMark},
    history::DocumentEditHistory,
    identity::DocumentGuid,
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topexp,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, ShapeEnum},
};
use std::collections::VecDeque;

const MIN_SOLID_VOLUME_CM3: f64 = 1e-9;
const MARK_RIBBON_HALF_WIDTH_CM: f64 = 0.015;
const MARK_SURFACE_LIFT_CM: f64 = 0.004;

/// Mark command eligibility evaluated against the active part's live B-rep bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub enum MarkEligibility {
    /// Exactly one positive-volume solid body exists.
    Eligible,
    /// More than one solid body exists (`mark-01`).
    MultipleSolidBodies { count: usize },
    /// No positive-volume solid body exists (`mark-05`).
    NoVolume,
}

/// Evaluate Mark eligibility from exact B-rep solid counts and analytic volumes.
/// Example: `check_mark_eligibility(history, document, evaluation.ordered_bodies())`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn check_mark_eligibility<'a>(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    bodies: impl IntoIterator<Item = &'a NamedSolid>,
) -> MarkEligibility {
    let count = bodies
        .into_iter()
        .filter(|b| !b.is_surface())
        .filter(|b| {
            b.volume(history, document)
                .is_ok_and(|v| v.is_finite() && v > MIN_SOLID_VOLUME_CM3)
        })
        .count();
    match count {
        0 => MarkEligibility::NoVolume,
        1 => MarkEligibility::Eligible,
        count => MarkEligibility::MultipleSolidBodies { count },
    }
}

/// Traverse edge-adjacent faces starting from `seed_face` in deterministic BFS order.
pub(crate) fn connected_face_chain_shapes(
    all_faces: &[(Vec<u8>, Shape)],
    seed_face: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    let seed_idx = all_faces
        .iter()
        .position(|(key, _)| key.as_slice() == seed_face)
        .ok_or_else(|| "mark face chain: seed face not found on solid".to_string())?;
    let face_edges: Vec<_> = all_faces
        .iter()
        .map(|(_, f)| extract_face_edges(f))
        .collect::<Result<_, _>>()?;
    Ok(bfs_face_chain(all_faces, &face_edges, seed_idx))
}

fn bfs_face_chain(
    all_faces: &[(Vec<u8>, Shape)],
    face_edges: &[Vec<Shape>],
    seed_idx: usize,
) -> Vec<Vec<u8>> {
    let mut visited = vec![false; all_faces.len()];
    let mut queue = VecDeque::from([seed_idx]);
    visited[seed_idx] = true;
    let mut chain = Vec::new();
    while let Some(cur) = queue.pop_front() {
        chain.push(all_faces[cur].0.clone());
        enqueue_adjacent_faces(&face_edges[cur], face_edges, &mut visited, &mut queue);
    }
    chain
}

fn enqueue_adjacent_faces(
    edges: &[Shape],
    face_edges: &[Vec<Shape>],
    visited: &mut [bool],
    queue: &mut VecDeque<usize>,
) {
    for (neighbor, neighbor_edges) in face_edges.iter().enumerate() {
        if visited[neighbor] {
            continue;
        }
        if edges
            .iter()
            .any(|e| neighbor_edges.iter().any(|o| e.is_same(o)))
        {
            visited[neighbor] = true;
            queue.push_back(neighbor);
        }
    }
}

/// Project all sketch geometry sets onto target faces and generate crisp imprint ribbon triangles.
pub(crate) fn build_mark_overlay_triangles(
    target_faces: &[(&[u8], Shape)],
    input: &ResolvedMark,
) -> Result<Vec<FaceLines>, String> {
    if target_faces.is_empty() {
        return Err("mark target faces: expected at least one face on the solid body".into());
    }
    let mut lines = vec![Vec::new(); target_faces.len()];
    for set in &input.geometry_sets {
        for poly in set.polylines_3d.iter().filter(|p| p.len() >= 2) {
            project_mark_polyline(poly, set.mark_type, target_faces, &mut lines)?;
        }
    }
    Ok(collect_non_empty_face_lines(target_faces, lines))
}

fn collect_non_empty_face_lines(
    faces: &[(&[u8], Shape)],
    lines: Vec<Vec<DisplayTriangle>>,
) -> Vec<FaceLines> {
    faces
        .iter()
        .zip(lines)
        .filter(|(_, tris)| !tris.is_empty())
        .map(|((face, _), triangles)| FaceLines {
            face: face.to_vec(),
            triangles,
        })
        .collect()
}

fn project_mark_polyline(
    polyline: &[[f64; 3]],
    mark_type: MarkType,
    target_faces: &[(&[u8], Shape)],
    lines: &mut [Vec<DisplayTriangle>],
) -> Result<(), String> {
    let dense = densify_polyline(polyline, 0.25);
    let mut primary = Vec::with_capacity(dense.len());
    let mut opposite = Vec::new();
    for &point in &dense {
        primary.extend(closest_face_projection(point, target_faces)?);
        if mark_type == MarkType::MarkThrough {
            opposite.extend(farthest_face_projection(point, target_faces)?);
        }
    }
    append_ribbon_triangles(&primary, lines);
    append_ribbon_triangles(&opposite, lines);
    Ok(())
}

fn extract_face_edges(face: &Shape) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Edge, &mut map)
        .map_err(|cause| cause.to_string())?;
    let mut edges = Vec::with_capacity(map.extent());
    for i in 1..=map.extent() {
        edges.push(map.find_key(i).map_err(|cause| cause.to_string())?.clone());
    }
    Ok(edges)
}

fn densify_polyline(points: &[[f64; 3]], max_step_cm: f64) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let steps = ((dist3(a, b) / max_step_cm).ceil() as usize).clamp(1, 32);
        if out.is_empty() {
            out.push(a);
        }
        for i in 1..=steps {
            let t = i as f64 / steps as f64;
            out.push(crate::vec3::lerp(a, b, t));
        }
    }
    out
}

/// The point on the face, the normal there, and the number of the face.
type SurfaceHit = ([f64; 3], [f64; 3], usize);

fn closest_face_projection(
    point: [f64; 3],
    faces: &[(&[u8], Shape)],
) -> Result<Option<SurfaceHit>, String> {
    face_projection(point, faces, |distance, best| distance < best)
}

fn farthest_face_projection(
    point: [f64; 3],
    faces: &[(&[u8], Shape)],
) -> Result<Option<SurfaceHit>, String> {
    if faces.len() < 2 {
        return Ok(None);
    }
    face_projection(point, faces, |distance, best| distance > best)
}

/// The projection on the face that wins against all others.
fn face_projection(
    point: [f64; 3],
    faces: &[(&[u8], Shape)],
    wins: impl Fn(f64, f64) -> bool,
) -> Result<Option<SurfaceHit>, String> {
    let mut best: Option<(f64, [f64; 3], usize)> = None;
    for (number, (_, face)) in faces.iter().enumerate() {
        if let Some((d, proj)) = project_point_to_face(point, face)?
            && best.is_none_or(|(found, _, _)| wins(d, found))
        {
            best = Some((d, proj, number));
        }
    }
    let Some((_, proj, num)) = best else {
        return Ok(None);
    };
    Ok(Some((proj, face_normal_near(&faces[num].1)?, num)))
}

fn project_point_to_face(point: [f64; 3], face: &Shape) -> Result<Option<(f64, [f64; 3])>, String> {
    crate::kernel::prism::named::face_geom_match::project_point_to_face(point, face)
}

fn face_normal_near(face: &Shape) -> Result<[f64; 3], String> {
    let native = topods::face(face).map_err(|c| c.to_string())?;
    let adaptor = BRepAdaptorSurface::with_face(&native, true).map_err(|c| c.to_string())?;
    let um = 0.5
        * (adaptor.first_u_parameter().map_err(|e| e.to_string())?
            + adaptor.last_u_parameter().map_err(|e| e.to_string())?);
    let vm = 0.5
        * (adaptor.first_v_parameter().map_err(|e| e.to_string())?
            + adaptor.last_v_parameter().map_err(|e| e.to_string())?);
    let d1 = adaptor.d1(um, vm).map_err(|e| e.to_string())?;
    let mut n = cross3(
        [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()],
        [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()],
    );
    if face.orientation() == Orientation::Reversed {
        n = n.map(|c| -c);
    }
    Ok(normalize3(n))
}

/// A piece of a line belongs to the face at its start.
fn append_ribbon_triangles(samples: &[SurfaceHit], faces: &mut [Vec<DisplayTriangle>]) {
    for pair in samples.windows(2) {
        let ((p0, n0, face), (p1, n1, _)) = (pair[0], pair[1]);
        append_ribbon_segment((p0, n0), (p1, n1), &mut faces[face]);
    }
}

fn append_ribbon_segment(
    (p0, n0): ([f64; 3], [f64; 3]),
    (p1, n1): ([f64; 3], [f64; 3]),
    out: &mut Vec<DisplayTriangle>,
) {
    let seg = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    if dot3(seg, seg) <= crate::tolerances::SINGULARITY_TOL {
        return;
    }
    let n = normalize3([n0[0] + n1[0], n0[1] + n1[1], n0[2] + n1[2]]);
    let side = normalize3(cross3(n, seg));
    let [a, b] = [-1.0, 1.0].map(|s| lift_ribbon_pt(p0, n, side, s));
    let [c, d] = [1.0, -1.0].map(|s| lift_ribbon_pt(p1, n, side, s));
    let normals = Some([n, n, n]);
    out.extend([
        DisplayTriangle {
            positions: [a, b, c],
            normals,
        },
        DisplayTriangle {
            positions: [a, c, d],
            normals,
        },
    ]);
}

fn lift_ribbon_pt(p: [f64; 3], n: [f64; 3], side: [f64; 3], sign: f64) -> [f64; 3] {
    [
        p[0] + n[0] * MARK_SURFACE_LIFT_CM + side[0] * MARK_RIBBON_HALF_WIDTH_CM * sign,
        p[1] + n[1] * MARK_SURFACE_LIFT_CM + side[1] * MARK_RIBBON_HALF_WIDTH_CM * sign,
        p[2] + n[2] * MARK_SURFACE_LIFT_CM + side[2] * MARK_RIBBON_HALF_WIDTH_CM * sign,
    ]
}

use crate::vec3::dot as dot3;

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    dot3(d, d).sqrt()
}

use crate::vec3::cross as cross3;

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = dot3(v, v).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
