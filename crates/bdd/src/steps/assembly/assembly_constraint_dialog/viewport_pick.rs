// SPDX-License-Identifier: GPL-2.0-only
//! Live 3D-to-screen projected geometry picking for assembly occurrences (#4433).

use crate::{
    steps::assembly::{
        component_copy_view::{pixel_of, uncover},
        helpers::{list_occurrences, record_wire, show_document},
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::BrepSurfaceDef,
    wire::{
        BodyEdgeEvaluateArgs, BodyEdgeGeometryArgs, BodyFaceGeometryArgs, BodyTopology, CameraView,
        DocumentInfo, FaceFacetsArgs, OccurrenceInfo, TopologyRef,
    },
};

const PLACE_TOLERANCE_CM: f64 = 0.05;

#[derive(Clone, Copy, Debug)]
pub(super) enum TargetGeom {
    PlanarFace,
    AlternatePlanarFace,
    CurvedFace,
    OpeningEdge,
    XEdge,
    YEdge,
}

/// Project a real live face or edge point of `occ_index` onto the viewport and click it.
pub(super) fn pick_occurrence_geometry(world: &mut BddWorld, occ_index: usize, target: TargetGeom) {
    let assembly = world
        .shell
        .active_document_id
        .expect("active assembly document");
    let camera = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let occurrences = list_occurrences(world);
    let occ = occurrences
        .get(occ_index)
        .or_else(|| occurrences.last())
        .expect("expected assembly occurrence")
        .clone();
    let (chosen_occ, local) = match target {
        TargetGeom::CurvedFace => {
            if let Some(pt) = try_curved_face_on(world, assembly, &occ, &camera) {
                (occ, pt)
            } else {
                let alt_idx = usize::from(occ_index == 0);
                let alt = occurrences
                    .get(alt_idx)
                    .expect("expected alternate occurrence")
                    .clone();
                let pt = try_curved_face_on(world, assembly, &alt, &camera)
                    .unwrap_or_else(|| pick_planar_on(world, assembly, &alt, &camera, 0));
                (alt, pt)
            }
        }
        TargetGeom::PlanarFace => (
            occ.clone(),
            pick_planar_on(world, assembly, &occ, &camera, 0),
        ),
        TargetGeom::AlternatePlanarFace => (
            occ.clone(),
            pick_planar_on(world, assembly, &occ, &camera, 1),
        ),
        TargetGeom::OpeningEdge | TargetGeom::XEdge | TargetGeom::YEdge => {
            let part = component_document(world, &occ);
            show_document(world, part);
            let pt = pick_edge_point(world, &occ, &camera, target);
            show_document(world, assembly);
            (occ, pt)
        }
    };
    let world_pt = transform_point(&chosen_occ.transform.cells, local);
    // Wait for the assembly dialog to reappear after switching back from the part document.
    if let Some(dlg) = world.assembly.active_dialog.clone() {
        crate::steps::assembly::helpers::wait_for_widget(world, &dlg);
    }
    let mut pt = pixel_of(world, world_pt);
    if is_outside_viewport(world, pt) {
        for _ in 0..10 {
            if !is_outside_viewport(world, pt) {
                break;
            }
            if let Some(win) = world.shell.os_window.as_ref() {
                let [left, top, width, height] = win.bounds;
                let _ = world.scroll_at(left + width * 5 / 10, top + height * 5 / 10, -2);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            pt = pixel_of(world, world_pt);
        }
    }
    uncover(world, pt);
    world.click_at(pt).unwrap_or_else(|e| {
        panic!(
            "click projected {target:?} on {:?} at {pt:?}: {e}",
            chosen_occ.name
        )
    });
}

fn is_outside_viewport(world: &BddWorld, pt: [i16; 2]) -> bool {
    let Some(win) = world.shell.os_window.as_ref() else {
        return false;
    };
    let [left, top, width, height] = win.bounds;
    pt[0] < left + width * 3 / 10
        || pt[0] > left + width - 20
        || pt[1] < top + 120
        || pt[1] > top + height - 40
}

/// Pick a planar face on the occurrence that does NOT have a curved face (fallback to `occ_index`).
pub(super) fn pick_planar_on_other_occurrence(world: &mut BddWorld, fallback_index: usize) {
    let assembly = world
        .shell
        .active_document_id
        .expect("active assembly document");
    let camera = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let occurrences = list_occurrences(world);
    let idx = occurrences
        .iter()
        .position(|occ| try_curved_face_on(world, assembly, occ, &camera).is_none())
        .unwrap_or(fallback_index);
    pick_occurrence_geometry(world, idx, TargetGeom::PlanarFace);
}

fn pick_planar_on(
    world: &mut BddWorld,
    assembly: u64,
    occ: &OccurrenceInfo,
    camera: &CameraView,
    nth: usize,
) -> [f64; 3] {
    let part = component_document(world, occ);
    show_document(world, part);
    let pt = pick_planar_face_point(world, occ, camera, nth);
    show_document(world, assembly);
    pt
}

fn try_curved_face_on(
    world: &mut BddWorld,
    assembly: u64,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> Option<[f64; 3]> {
    let part = component_document(world, occ);
    show_document(world, part);
    let pt = pick_curved_face_point(world, occ, camera);
    show_document(world, assembly);
    pt
}

struct BodyEntity {
    body_index: i64,
    key: String,
}

fn component_document(world: &BddWorld, occurrence: &OccurrenceInfo) -> u64 {
    let placed = list_occurrences(world);
    let index = placed.iter().position(|p| p.id == occurrence.id);
    let open = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents;
    let parts: Vec<DocumentInfo> = open
        .into_iter()
        .flatten()
        .filter(|d| d.type_ == "part")
        .collect();
    let index = index.unwrap_or(0).min(parts.len().saturating_sub(1));
    parts
        .get(index)
        .unwrap_or_else(|| panic!("{:?}: expected an open part document", occurrence.name))
        .id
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

fn pick_planar_face_point(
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

fn pick_curved_face_point(
    world: &mut BddWorld,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> Option<[f64; 3]> {
    let faces = topology(world, |b| b.faces.unwrap_or_default());
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let mut best: Option<(f64, [f64; 3])> = None;
    for face in &faces {
        let surf = face_surface(world, face);
        if surf.kind == "plane" {
            continue;
        }
        for tri in face_triangles(world, face) {
            let center = triangle_center(&tri);
            let w_pt = transform_point(&occ.transform.cells, center);
            let w_norm = transform_dir(&occ.transform.cells, triangle_normal(&tri));
            let to_eye = normalize(sub(eye, w_pt));
            let facing = dot(w_norm, to_eye);
            let front_bonus = if facing > 0.05 { 10.0 } else { 0.0 };
            let score = front_bonus + facing.abs() - length(sub(eye, w_pt)) * 1e-3;
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, center));
            }
        }
    }
    best.map(|(_, pt)| pt)
}

fn pick_edge_point(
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

fn transform_point(cells: &[f64], local: [f64; 3]) -> [f64; 3] {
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

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = length(v);
    if len > 1e-12 {
        v.map(|c| c / len)
    } else {
        [0.0, 0.0, 1.0]
    }
}
