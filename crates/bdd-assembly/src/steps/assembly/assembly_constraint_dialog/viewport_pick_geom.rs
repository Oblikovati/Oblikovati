// SPDX-License-Identifier: GPL-2.0-only
//! Geometry sampling, ray-triangle occlusion, and vector helpers for live assembly viewport picking (#4433).

use super::viewport_pick::{CameraAim, CurvedPickResult, ReAimCandidate, TargetGeom};
use crate::{steps::assembly::helpers::record_wire, world::BddWorld};
use oblikovati_api::{
    types::BrepSurfaceDef,
    wire::{
        BodyEdgeEvaluateArgs, BodyEdgeGeometryArgs, BodyFaceGeometryArgs, BodyTopology, CameraView,
        FaceFacetsArgs, OccurrenceInfo, TopologyRef,
    },
};

const PLACE_TOLERANCE_CM: f64 = 0.05;

struct BodyEntity {
    body_index: i64,
    key: String,
}

fn topology(world: &mut BddWorld, select: fn(BodyTopology) -> Vec<TopologyRef>) -> Vec<BodyEntity> {
    record_wire(world, "model.referenceKeys");
    let bodies = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default();
    bodies
        .into_iter()
        .enumerate()
        .flat_map(|(idx, body)| {
            let body_index = i64::try_from(idx).expect("body index");
            select(body).into_iter().map(move |e| BodyEntity {
                body_index,
                key: e.key,
            })
        })
        .collect()
}

fn face_surface(world: &BddWorld, face: &BodyEntity) -> BrepSurfaceDef {
    world
        .client()
        .expect("wire client")
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: face.body_index,
            face_key: face.key.clone(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("body.faceGeometry {:?}: {e}", face.key))
        .surface
}

fn face_triangles(world: &BddWorld, face: &BodyEntity) -> Vec<[[f64; 3]; 3]> {
    let facets = world
        .client()
        .expect("wire client")
        .body()
        .face_calculate_facets(&FaceFacetsArgs {
            body_index: face.body_index,
            face_key: face.key.clone(),
            tolerance: PLACE_TOLERANCE_CM,
        })
        .unwrap_or_else(|e| panic!("face.calculateFacets {:?}: {e}", face.key));
    let verts: Vec<[f64; 3]> = facets
        .vertex_coordinates
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .to_vec();
    facets
        .vertex_indices
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| tri.map(|i| verts[usize::try_from(i).expect("vertex index")]))
        .collect()
}

pub(super) fn pick_planar_face_points(
    world: &mut BddWorld,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> Vec<[f64; 3]> {
    let faces = topology(world, |b| b.faces.unwrap_or_default());
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let mut candidates: Vec<(f64, [f64; 3], Vec<[f64; 3]>)> = Vec::new();
    for face in &faces {
        let surf = face_surface(world, face);
        if surf.kind != "plane" {
            continue;
        }
        let tris = face_triangles(world, face);
        if tris.is_empty() {
            continue;
        }
        let center = average_triangle_centers(&tris);
        let normal = triangle_normal(&tris[0]);
        let w_pt = transform_point(&occ.transform.cells, center);
        let w_norm = transform_dir(&occ.transform.cells, normal);
        let to_eye = normalize(sub(eye, w_pt));
        let facing = dot(w_norm, to_eye);
        if facing > 0.05 {
            let mut extras = Vec::new();
            for tri in tris.iter().take(2) {
                let c = triangle_center(tri);
                let inset = std::array::from_fn(|i| c[i] * 0.65 + center[i] * 0.35);
                extras.push(inset);
            }
            candidates.push((facing, center, extras));
        }
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out = Vec::new();
    for (_, center, _) in candidates.iter().take(3) {
        out.push(*center);
    }
    for (_, _, extras) in candidates.iter().take(2) {
        out.extend(extras.iter().copied());
    }
    if out.is_empty() {
        out.push([0.0, 0.0, 0.0]);
    }
    out
}

pub(super) fn pick_planar_face_point(
    world: &mut BddWorld,
    occ: &OccurrenceInfo,
    camera: &CameraView,
    nth: usize,
) -> [f64; 3] {
    let faces = topology(world, |b| b.faces.unwrap_or_default());
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let mut candidates: Vec<(f64, [f64; 3], [f64; 3])> = Vec::new();
    for face in &faces {
        let surf = face_surface(world, face);
        if surf.kind != "plane" {
            continue;
        }
        let tris = face_triangles(world, face);
        if tris.is_empty() {
            continue;
        }
        let center = average_triangle_centers(&tris);
        let normal = triangle_normal(&tris[0]);
        let w_pt = transform_point(&occ.transform.cells, center);
        let w_norm = transform_dir(&occ.transform.cells, normal);
        let to_eye = normalize(sub(eye, w_pt));
        let facing = dot(w_norm, to_eye);
        if facing > 0.05 {
            candidates.push((facing, center, w_norm));
        }
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    if nth > 0
        && let Some((_, _, first_n)) = candidates.first()
        && let Some((_, pt, _)) = candidates
            .iter()
            .skip(1)
            .find(|(_, _, n)| dot(*first_n, *n).abs() < 0.9)
    {
        return *pt;
    }
    candidates
        .get(nth)
        .or_else(|| candidates.first())
        .map(|(_, pt, _)| *pt)
        .unwrap_or([0.0, 0.0, 0.0])
}

pub(super) fn pick_curved_face_points(
    world: &mut BddWorld,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> CurvedPickResult {
    let faces = topology(world, |b| b.faces.unwrap_or_default());
    let win_bounds = world
        .shell
        .os_window
        .as_ref()
        .map_or([0, 0, 1280, 720], |w| w.bounds);
    let screen_cam = crate::steps::camera_view::ScreenCamera::new(camera, win_bounds).ok();
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let mut all_world_tris: Vec<[[f64; 3]; 3]> = Vec::new();
    let mut curved_tris: Vec<(usize, usize, [[f64; 3]; 3])> = Vec::new();
    for (face_idx, face) in faces.iter().enumerate() {
        let surf = face_surface(world, face);
        let is_curved = matches!(surf.kind.as_str(), "cylinder" | "sphere");
        let tris = face_triangles(world, face);
        for tri in tris {
            let tri_id = all_world_tris.len();
            let w_tri = [
                transform_point(&occ.transform.cells, tri[0]),
                transform_point(&occ.transform.cells, tri[1]),
                transform_point(&occ.transform.cells, tri[2]),
            ];
            all_world_tris.push(w_tri);
            if is_curved {
                curved_tris.push((face_idx, tri_id, tri));
            }
        }
    }
    let mut best_per_face: std::collections::BTreeMap<usize, (f64, [f64; 3])> =
        std::collections::BTreeMap::new();
    let mut re_aim: Option<ReAimCandidate> = None;
    for (face_idx, tri_id, tri) in &curved_tris {
        let center = triangle_center(tri);
        let w_pt = transform_point(&occ.transform.cells, center);
        let (ray_origin, dir, dist) = if let Some(ref sc) = screen_cam {
            let [origin, vec] = sc.sight(w_pt);
            let dir = normalize(vec);
            let d = length(sub(w_pt, origin));
            if d < 1e-6 {
                continue;
            }
            (origin, dir, d)
        } else {
            let to_pt = sub(w_pt, eye);
            let d = length(to_pt);
            if d < 1e-6 {
                continue;
            }
            (eye, to_pt.map(|c| c / d), d)
        };
        let occluded = all_world_tris
            .iter()
            .enumerate()
            .any(|(other_id, other_tri)| {
                other_id != *tri_id
                    && ray_hits_triangle(ray_origin, dir, other_tri)
                        .is_some_and(|t| t < dist - 1e-4)
            });
        let w_norm = transform_dir(&occ.transform.cells, triangle_normal(tri));
        let facing = dot(w_norm, dir.map(|c| -c)).abs();
        let area = triangle_area(tri).sqrt().min(2.0);
        let clear_bonus = if occluded { 0.0 } else { 100.0 };
        let score = clear_bonus + facing * 2.0 + area * 2.0 - dist * 1e-3;
        let entry = best_per_face
            .entry(*face_idx)
            .or_insert((f64::NEG_INFINITY, center));
        if score > entry.0 {
            *entry = (score, center);
        }
        if occluded {
            for sign in [1.0_f64, -1.0_f64] {
                for z_tilt in [0.0_f64, 0.4, 1.0, 2.0, -1.0, -2.0] {
                    let probe = normalize([
                        w_norm[0] * sign,
                        w_norm[1] * sign,
                        w_norm[2] * sign + z_tilt,
                    ]);
                    let far = std::array::from_fn(|i| w_pt[i] + probe[i] * 50.0);
                    let in_dir = probe.map(|c| -c);
                    let blocked = all_world_tris
                        .iter()
                        .enumerate()
                        .any(|(other_id, other_tri)| {
                            other_id != *tri_id
                                && ray_hits_triangle(far, in_dir, other_tri)
                                    .is_some_and(|t| t < 50.0 - 1e-4)
                        });
                    if !blocked && re_aim.as_ref().is_none_or(|c| area > c.area) {
                        re_aim = Some(ReAimCandidate {
                            area,
                            local: center,
                            aim: CameraAim {
                                target: w_pt,
                                toward_eye: probe,
                            },
                        });
                    }
                }
            }
        }
    }
    let mut ranked: Vec<(f64, [f64; 3])> = best_per_face.into_values().collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    if ranked.first().is_some_and(|(s, _)| *s < 100.0)
        && let Some(candidate) = re_aim
    {
        return CurvedPickResult {
            points: vec![candidate.local],
            re_aim: Some(candidate.aim),
        };
    }
    CurvedPickResult {
        points: ranked.into_iter().take(4).map(|(_, pt)| pt).collect(),
        re_aim: None,
    }
}

fn ray_hits_triangle(origin: [f64; 3], dir: [f64; 3], tri: &[[f64; 3]; 3]) -> Option<f64> {
    let e1 = sub(tri[1], tri[0]);
    let e2 = sub(tri[2], tri[0]);
    let h = cross(dir, e2);
    let a = dot(e1, h);
    if a.abs() < 1e-9 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub(origin, tri[0]);
    let u = f * dot(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = f * dot(dir, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * dot(e2, q);
    (t > 1e-5).then_some(t)
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn pick_edge_point(
    world: &mut BddWorld,
    occ: &OccurrenceInfo,
    camera: &CameraView,
    target: TargetGeom,
) -> [f64; 3] {
    let edges = topology(world, |b| b.edges.unwrap_or_default());
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let mut best: Option<(f64, [f64; 3])> = None;
    for edge in &edges {
        let geom = world
            .client()
            .expect("wire client")
            .body()
            .edge_geometry(&BodyEdgeGeometryArgs {
                body_index: edge.body_index,
                edge_key: edge.key.clone(),
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("body.edgeGeometry {:?}: {e}", edge.key));
        let turns = geom.curve.sweep_angle.abs() / std::f64::consts::TAU;
        let closed = turns > 0.99;
        let pts = geom.curve.points.unwrap_or_default();
        let matches = match target {
            TargetGeom::OpeningEdge => closed,
            TargetGeom::XEdge => !closed && edge_axis(&pts) == Some(0),
            TargetGeom::YEdge => !closed && edge_axis(&pts) == Some(1),
            _ => false,
        };
        if !matches {
            continue;
        }
        for local in evaluate_edge_samples(world, edge, closed) {
            let w_pt = transform_point(&occ.transform.cells, local);
            let dist = length(sub(eye, w_pt));
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, local));
            }
        }
    }
    best.map(|(_, pt)| pt)
        .unwrap_or_else(|| panic!("expected {target:?} on occurrence {:?}", occ.name))
}

fn edge_axis(pts: &[f64]) -> Option<usize> {
    if pts.len() < 6 {
        return None;
    }
    let dx = (pts[3] - pts[0]).abs();
    let dy = (pts[4] - pts[1]).abs();
    let dz = (pts[5] - pts[2]).abs();
    if dx > dy && dx > dz && dx > 1e-4 {
        Some(0)
    } else if dy > dx && dy > dz && dy > 1e-4 {
        Some(1)
    } else {
        None
    }
}

fn evaluate_edge_samples(world: &BddWorld, edge: &BodyEntity, closed: bool) -> Vec<[f64; 3]> {
    let eval = |inputs: Option<Vec<f64>>| {
        world
            .client()
            .expect("wire client")
            .body()
            .edge_evaluate(&BodyEdgeEvaluateArgs {
                body_index: edge.body_index,
                edge_key: edge.key.clone(),
                inputs,
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("body.edgeEvaluate {:?}: {e}", edge.key))
    };
    let [start, end] = eval(None).param_range;
    let shares: &[f64] = if closed {
        &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]
    } else {
        &[0.5]
    };
    let params: Vec<f64> = shares.iter().map(|s| start + (end - start) * s).collect();
    eval(Some(params))
        .points
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .to_vec()
}

pub(super) fn transform_point(cells: &[f64], local: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| {
        (0..3)
            .map(|col| cells[row * 4 + col] * local[col])
            .sum::<f64>()
            + cells[row * 4 + 3]
    })
}

fn transform_dir(cells: &[f64], local: [f64; 3]) -> [f64; 3] {
    normalize(std::array::from_fn(|row| {
        (0..3)
            .map(|col| cells[row * 4 + col] * local[col])
            .sum::<f64>()
    }))
}

fn average_triangle_centers(tris: &[[[f64; 3]; 3]]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    let mut total_area = 0.0;
    for tri in tris {
        let c = triangle_center(tri);
        let a = triangle_area(tri).max(1e-9);
        for i in 0..3 {
            sum[i] += c[i] * a;
        }
        total_area += a;
    }
    sum.map(|v| v / total_area)
}

fn triangle_center([a, b, c]: &[[f64; 3]; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.0)
}

fn triangle_normal([a, b, c]: &[[f64; 3]; 3]) -> [f64; 3] {
    let u = sub(*b, *a);
    let v = sub(*c, *a);
    normalize([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])
}

fn triangle_area([a, b, c]: &[[f64; 3]; 3]) -> f64 {
    let u = sub(*b, *a);
    let v = sub(*c, *a);
    let cr = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    0.5 * length(cr)
}

pub(super) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn length(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

pub(super) fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = length(v);
    if len > 1e-12 {
        v.map(|c| c / len)
    } else {
        [0.0, 0.0, 1.0]
    }
}
