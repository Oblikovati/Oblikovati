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
    let mut positive_solids = 0usize;
    for body in bodies {
        if body.is_surface() {
            continue;
        }
        if let Ok(volume) = body.volume(history, document)
            && volume.is_finite()
            && volume > MIN_SOLID_VOLUME_CM3
        {
            positive_solids += 1;
        }
    }
    match positive_solids {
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
    let Some(seed_idx) = all_faces
        .iter()
        .position(|(key, _)| key.as_slice() == seed_face)
    else {
        return Err("mark face chain: seed face not found on solid".into());
    };
    let mut face_edges = Vec::with_capacity(all_faces.len());
    for (_, face) in all_faces {
        face_edges.push(extract_face_edges(face)?);
    }
    let mut visited = vec![false; all_faces.len()];
    let mut queue = VecDeque::new();
    visited[seed_idx] = true;
    queue.push_back(seed_idx);
    let mut chain = Vec::new();
    while let Some(current) = queue.pop_front() {
        chain.push(all_faces[current].0.clone());
        let edges = &face_edges[current];
        for (neighbor, neighbor_edges) in face_edges.iter().enumerate() {
            if visited[neighbor] {
                continue;
            }
            let shares_edge = edges
                .iter()
                .any(|edge| neighbor_edges.iter().any(|other| edge.is_same(other)));
            if shares_edge {
                visited[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }
    Ok(chain)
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
        for polyline in &set.polylines_3d {
            if polyline.len() < 2 {
                continue;
            }
            let dense = densify_polyline(polyline, 0.25);
            let mut primary = Vec::with_capacity(dense.len());
            let mut opposite = Vec::new();
            for &point in &dense {
                primary.extend(closest_face_projection(point, target_faces)?);
                if set.mark_type == MarkType::MarkThrough {
                    opposite.extend(farthest_face_projection(point, target_faces)?);
                }
            }
            append_ribbon_triangles(&primary, &mut lines);
            if set.mark_type == MarkType::MarkThrough {
                append_ribbon_triangles(&opposite, &mut lines);
            }
        }
    }
    let lines = target_faces.iter().zip(lines);
    let lines = lines.filter(|(_, triangles)| !triangles.is_empty());
    Ok(lines
        .map(|((face, _), triangles)| FaceLines {
            face: face.to_vec(),
            triangles,
        })
        .collect())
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
        let a = pair[0];
        let b = pair[1];
        let len = dist3(a, b);
        let steps = ((len / max_step_cm).ceil() as usize).clamp(1, 32);
        if out.is_empty() {
            out.push(a);
        }
        for i in 1..=steps {
            let t = i as f64 / steps as f64;
            out.push([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]);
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
        let Some((distance, projected)) = project_point_to_face(point, face)? else {
            continue;
        };
        if best.is_none_or(|(found, _, _)| wins(distance, found)) {
            best = Some((distance, projected, number));
        }
    }
    let Some((_, projected, number)) = best else {
        return Ok(None);
    };
    Ok(Some((
        projected,
        face_normal_near(&faces[number].1)?,
        number,
    )))
}

fn project_point_to_face(point: [f64; 3], face: &Shape) -> Result<Option<(f64, [f64; 3])>, String> {
    crate::kernel::prism::named::face_geom_match::project_point_to_face(point, face)
}

fn face_normal_near(face: &Shape) -> Result<[f64; 3], String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, true).map_err(|cause| cause.to_string())?;
    let u0 = adaptor.first_u_parameter().map_err(|e| e.to_string())?;
    let u1 = adaptor.last_u_parameter().map_err(|e| e.to_string())?;
    let v0 = adaptor.first_v_parameter().map_err(|e| e.to_string())?;
    let v1 = adaptor.last_v_parameter().map_err(|e| e.to_string())?;
    let d1 = adaptor
        .d1(0.5 * (u0 + u1), 0.5 * (v0 + v1))
        .map_err(|e| e.to_string())?;
    let du = [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()];
    let dv = [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()];
    let mut n = cross3(du, dv);
    if face.orientation() == Orientation::Reversed {
        n = n.map(|c| -c);
    }
    Ok(normalize3(n))
}

/// A piece of a line belongs to the face at its start.
fn append_ribbon_triangles(samples: &[SurfaceHit], faces: &mut [Vec<DisplayTriangle>]) {
    for pair in samples.windows(2) {
        let (p0, n0, face) = pair[0];
        let (p1, n1, _) = pair[1];
        let out = &mut faces[face];
        let seg = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        if dot3(seg, seg) <= crate::tolerances::SINGULARITY_TOL {
            continue;
        }
        let n = normalize3([n0[0] + n1[0], n0[1] + n1[1], n0[2] + n1[2]]);
        let side = normalize3(cross3(n, seg));
        let lift = |p: [f64; 3], sign: f64| {
            [
                p[0] + n[0] * MARK_SURFACE_LIFT_CM + side[0] * MARK_RIBBON_HALF_WIDTH_CM * sign,
                p[1] + n[1] * MARK_SURFACE_LIFT_CM + side[1] * MARK_RIBBON_HALF_WIDTH_CM * sign,
                p[2] + n[2] * MARK_SURFACE_LIFT_CM + side[2] * MARK_RIBBON_HALF_WIDTH_CM * sign,
            ]
        };
        let a = lift(p0, -1.0);
        let b = lift(p0, 1.0);
        let c = lift(p1, 1.0);
        let d = lift(p1, -1.0);
        out.push(DisplayTriangle {
            positions: [a, b, c],
            normals: Some([n, n, n]),
        });
        out.push(DisplayTriangle {
            positions: [a, c, d],
            normals: Some([n, n, n]),
        });
    }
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
