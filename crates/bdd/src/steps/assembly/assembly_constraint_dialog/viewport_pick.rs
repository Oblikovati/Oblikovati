// SPDX-License-Identifier: GPL-2.0-only
//! Live 3D-to-screen projected geometry picking for assembly occurrences (#4433).

use super::viewport_pick_geom::{
    length, normalize, pick_curved_face_points, pick_edge_point, pick_planar_face_point,
    pick_planar_face_points, sub, transform_point,
};
use crate::{
    steps::assembly::{
        component_copy_view::{pixel_of, uncover},
        helpers::{list_occurrences, show_document},
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::{CameraView, DocumentInfo, OccurrenceInfo, SetCameraArgs},
};

pub(super) struct CameraAim {
    pub(super) target: [f64; 3],
    pub(super) toward_eye: [f64; 3],
}

pub(super) struct CurvedPickResult {
    pub(super) points: Vec<[f64; 3]>,
    pub(super) re_aim: Option<CameraAim>,
}

pub(super) struct ReAimCandidate {
    pub(super) area: f64,
    pub(super) local: [f64; 3],
    pub(super) aim: CameraAim,
}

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
    let (chosen_occ, candidates) = match target {
        TargetGeom::CurvedFace => {
            let found = try_curved_face_points_on(world, assembly, &occ, &camera);
            if !found.points.is_empty() {
                if let Some(aim) = found.re_aim {
                    aim_camera_at(world, &camera, aim);
                }
                (occ, found.points)
            } else {
                let alt_idx = usize::from(occ_index == 0);
                let alt = occurrences
                    .get(alt_idx)
                    .expect("expected alternate occurrence")
                    .clone();
                let mut found = try_curved_face_points_on(world, assembly, &alt, &camera);
                if let Some(aim) = found.re_aim {
                    aim_camera_at(world, &camera, aim);
                }
                if found.points.is_empty() {
                    found
                        .points
                        .push(pick_planar_on(world, assembly, &alt, &camera, 0));
                }
                (alt, found.points)
            }
        }
        TargetGeom::PlanarFace => (
            occ.clone(),
            pick_planar_points_on(world, assembly, &occ, &camera),
        ),
        TargetGeom::AlternatePlanarFace => (
            occ.clone(),
            vec![pick_planar_on(world, assembly, &occ, &camera, 1)],
        ),
        TargetGeom::OpeningEdge | TargetGeom::XEdge | TargetGeom::YEdge => {
            let part = component_document(world, &occ);
            show_document(world, part);
            let pt = pick_edge_point(world, &occ, &camera, target);
            show_document(world, assembly);
            (occ, vec![pt])
        }
    };
    // Wait for the assembly dialog and viewport to settle after switching back from the part document.
    if let Some(dlg) = world.assembly.active_dialog.clone() {
        crate::steps::assembly::helpers::wait_for_widget(world, &dlg);
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    let before = dialog_pick_signature(world);
    for (idx, local) in candidates.iter().enumerate() {
        let world_pt = transform_point(&chosen_occ.transform.cells, *local);
        let mut pt = pixel_of(world, world_pt);
        if is_outside_viewport(world, pt) {
            for _ in 0..15 {
                if !is_outside_viewport(world, pt) {
                    break;
                }
                if let Some(win) = world.shell.os_window.as_ref() {
                    let [left, top, width, height] = win.bounds;
                    let scroll_pt = [left + width * 4 / 10, top + height * 4 / 10];
                    uncover(world, scroll_pt);
                    let _ = world.scroll_at(scroll_pt[0], scroll_pt[1], -2);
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
        if idx + 1 >= candidates.len() || wait_pick_changed(world, &before) {
            break;
        }
    }
}

fn dialog_pick_signature(world: &BddWorld) -> (String, usize, bool) {
    let status = world
        .client()
        .ok()
        .and_then(|c| c.status().text().ok())
        .map(|s| s.text)
        .unwrap_or_default();
    let (picks, ok_enabled) = world
        .query_widgets()
        .map(|nodes| {
            let picks = nodes
                .iter()
                .filter(|n| {
                    n.name.starts_with("Face (")
                        || n.name.starts_with("Edge (")
                        || n.name.starts_with("Geometry (")
                })
                .count();
            let ok = crate::a11y::find_widget_by_name(&nodes, "OK").is_some_and(|n| n.enabled);
            (picks, ok)
        })
        .unwrap_or((0, false));
    (status, picks, ok_enabled)
}

fn wait_pick_changed(world: &BddWorld, before: &(String, usize, bool)) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(300);
    while std::time::Instant::now() < deadline {
        if &dialog_pick_signature(world) != before {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    false
}

fn is_outside_viewport(world: &BddWorld, pt: [i16; 2]) -> bool {
    let Some(win) = world.shell.os_window.as_ref() else {
        return false;
    };
    let [left, top, width, height] = win.bounds;
    pt[0] < left + width * 3 / 10
        || pt[0] > left + width - 20
        || pt[1] < top + 200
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

fn pick_planar_points_on(
    world: &mut BddWorld,
    assembly: u64,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> Vec<[f64; 3]> {
    let part = component_document(world, occ);
    show_document(world, part);
    let pts = pick_planar_face_points(world, occ, camera);
    show_document(world, assembly);
    pts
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

fn try_curved_face_points_on(
    world: &mut BddWorld,
    assembly: u64,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> CurvedPickResult {
    let part = component_document(world, occ);
    show_document(world, part);
    let result = pick_curved_face_points(world, occ, camera);
    show_document(world, assembly);
    result
}

fn try_curved_face_on(
    world: &mut BddWorld,
    assembly: u64,
    occ: &OccurrenceInfo,
    camera: &CameraView,
) -> Option<[f64; 3]> {
    try_curved_face_points_on(world, assembly, occ, camera)
        .points
        .into_iter()
        .next()
}

fn aim_camera_at(world: &BddWorld, camera: &CameraView, aim: CameraAim) {
    let dir = normalize(aim.toward_eye);
    let target = aim.target;
    let eye_cur = [camera.eye.x, camera.eye.y, camera.eye.z];
    let tgt_cur = [camera.target.x, camera.target.y, camera.target.z];
    let distance = length(sub(eye_cur, tgt_cur)).max(12.0);
    let eye: [f64; 3] = std::array::from_fn(|i| target[i] + dir[i] * distance);
    let up = if dir[2].abs() > 0.95 {
        Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    } else {
        Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    };
    let args = SetCameraArgs {
        eye: Point {
            x: eye[0],
            y: eye[1],
            z: eye[2],
        },
        target: Point {
            x: target[0],
            y: target[1],
            z: target[2],
        },
        up,
        fov: camera.fov,
        projection: camera.projection,
        ..Default::default()
    };
    let _ = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&args);
    std::thread::sleep(std::time::Duration::from_millis(80));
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
