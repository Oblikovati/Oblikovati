// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/subdiv-extrude/subdiv-extrude.feature`.

use super::harness::{
    add_feature, assert_healthy, dist3, owner_commit_tool, owner_start_tool, owner_surfacing_ops,
};
use super::{ActiveOptionModal, SubdMeshWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::subd::{
    SubdCage, SubdExtrudeOptionWindowState, catmull_clark_subdivide, subd_extrude_face,
    subd_to_nurbs_patches,
};
use serde_json::json;

fn face_unit_normal(cage: &SubdCage, face_idx: usize) -> [f64; 3] {
    let face = &cage.faces[face_idx];
    let p0 = cage.vertices[face[0]];
    let p1 = cage.vertices[face[1]];
    let p2 = cage.vertices[face[2]];
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let c = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let len = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
    assert!(len > 1e-12, "non-degenerate face normal");
    [c[0] / len, c[1] / len, c[2] / len]
}

fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn assert_owner_and_part_subd(world: &SubdMeshWorld) -> SubdCage {
    let owner_op = owner_surfacing_ops(&world.owner)
        .into_iter()
        .rev()
        .find_map(|(_, op)| matches!(op, SurfacingOperation::SubdSurface { .. }).then_some(op))
        .expect("DesktopOwner must contain committed SubdSurface feature");
    let owner_body = owner_op
        .build_body_model()
        .expect("DesktopOwner SubdSurface body model");
    assert!(
        !owner_body.faces.is_empty(),
        "DesktopOwner SubdSurface body must contain >= 1 face"
    );

    let doc_id = world.doc_id.expect("active part doc_id");
    let snap = world.files.workspace().session(doc_id).unwrap().snapshot();
    let part_op = snap
        .work_geometry
        .features()
        .iter()
        .rev()
        .find_map(|f| match f.definition() {
            PartFeatureDefinition::Surfacing(def)
                if matches!(def.operation(), SurfacingOperation::SubdSurface { .. }) =>
            {
                Some(def.operation().clone())
            }
            _ => None,
        })
        .expect("PartDocument must contain committed SubdSurface feature");
    assert!(
        !part_op
            .build_body_model()
            .expect("PartDocument SubdSurface body model")
            .faces
            .is_empty(),
        "PartDocument SubdSurface body must contain >= 1 face"
    );
    match part_op {
        SurfacingOperation::SubdSurface {
            vertices, faces, ..
        } => SubdCage::new(vertices, faces).expect("committed SubdCage"),
        _ => unreachable!(),
    }
}

#[given("a subdivision plane with one face selected")]
fn given_subd_plane_with_face_selected(world: &mut SubdMeshWorld) {
    // 3x3 planar SubD grid on z = 0 with center face (idx 4) selected.
    let plane = SubdCage::plane_grid(3, 3, 30.0, 30.0).expect("3x3 SubD plane");
    let face_idx = 4;
    world.subd_extrude_normal = face_unit_normal(&plane, face_idx);
    world.subd_extrude_orig_face_verts = plane.faces[face_idx]
        .iter()
        .map(|&vi| plane.vertices[vi])
        .collect();
    world.subd_cage = Some(plane);
    world.subd_selected_face = Some(face_idx);
    world.selected_count = 1;
}

#[when("I extrude the face by 10 mm")]
fn when_extrude_face_by_10_mm(world: &mut SubdMeshWorld) {
    let cage = world.subd_cage.as_ref().expect("SubD cage");
    let face_idx = world.subd_selected_face.expect("selected face");
    let offset = scale3(world.subd_extrude_normal, 10.0);
    let extruded = subd_extrude_face(cage, face_idx, offset).expect("subd_extrude_face 10 mm");

    // Verify Catmull-Clark subdivision and SubD-to-NURBS conversion succeed on the extruded cage.
    // Level 2 isolates extraordinary valence-3/5 corners into regular valence-4 bicubic patches.
    let refined = catmull_clark_subdivide(&extruded, 2).expect("catmull-clark subdivide");
    assert!(refined.faces.len() > extruded.faces.len());
    let nurbs = subd_to_nurbs_patches(&extruded, 2).expect("subd_to_nurbs_patches");
    assert!(!nurbs.patches.is_empty());

    owner_commit_tool(
        &mut world.owner,
        Some(Act::CreateSubdSurface),
        &[("height", 10.0), ("subdiv_levels", 2.0)],
    )
    .expect("commit SubdSurface extrude via DesktopOwner");
    // Register a first-class SubdSurface feature in the active part document.
    let host = world.host();
    add_feature(
        &host,
        "subdSurface",
        json!({
            "vertices": extruded.vertices,
            "faces": extruded.faces,
            "subdivLevels": 2,
        }),
    );
    assert_healthy(&host);
    world.subd_extruded = Some(extruded);
}

#[then("a new box-like protrusion 10 mm high is created on that face")]
fn then_box_protrusion_10_mm_created(world: &mut SubdMeshWorld) {
    let orig = world.subd_cage.as_ref().expect("original cage");
    let extruded = assert_owner_and_part_subd(world);
    let face_idx = world.subd_selected_face.expect("selected face");

    // Extruding a quad adds exactly 4 manifold side quads and 4 new cap vertices.
    assert_eq!(extruded.faces.len(), orig.faces.len() + 4);
    assert_eq!(extruded.vertices.len(), orig.vertices.len() + 4);

    let cap_face = &extruded.faces[face_idx];
    assert_eq!(cap_face.len(), 4);
    for (&vi, &orig_p) in cap_face
        .iter()
        .zip(world.subd_extrude_orig_face_verts.iter())
    {
        let p = extruded.vertices[vi];
        assert!(
            (p[2] - 10.0).abs() < 1e-9,
            "protrusion cap vertex z expected 10.0, got {}",
            p[2]
        );
        assert!(
            (dist3(p, orig_p) - 10.0).abs() < 1e-9,
            "protrusion height expected 10.0 mm"
        );
    }

    // Verify all 4 newly created side faces span from z = 0 to z = 10 mm.
    for side in &extruded.faces[orig.faces.len()..] {
        assert_eq!(side.len(), 4);
        let zs: Vec<f64> = side.iter().map(|&vi| extruded.vertices[vi][2]).collect();
        let min_z = zs.iter().copied().fold(f64::INFINITY, f64::min);
        let max_z = zs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(min_z.abs() < 1e-9 && (max_z - 10.0).abs() < 1e-9);
    }
}

#[when("I open the Subdiv Extrude option window")]
fn when_open_subdiv_extrude_options(world: &mut SubdMeshWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::CreateSubdSurface,
        GuiSurfacingToolKind::SubdSurface,
    );
    world.subd_extrude_options = Some(SubdExtrudeOptionWindowState::default());
    world.active_modal = Some(ActiveOptionModal::SubdExtrude);
}

#[given("a picked face")]
fn given_a_picked_face(world: &mut SubdMeshWorld) {
    let box_cage = SubdCage::box_cage(20.0, 20.0, 20.0).expect("SubD box");
    let face_idx = 1; // +Z top face
    world.subd_extrude_normal = face_unit_normal(&box_cage, face_idx);
    world.subd_extrude_orig_face_verts = box_cage.faces[face_idx]
        .iter()
        .map(|&vi| box_cage.vertices[vi])
        .collect();
    world.subd_cage = Some(box_cage);
    world.subd_selected_face = Some(face_idx);
    world.selected_count = 1;
}

#[when("I extrude and type 10")]
fn when_extrude_and_type_10(world: &mut SubdMeshWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(Act::CreateSubdSurface),
        &[("height", 10.0), ("subdiv_levels", 2.0)],
    )
    .expect("commit SubdSurface extrude 10 via DesktopOwner");
    let cage = world.subd_cage.as_ref().expect("SubD cage");
    let face_idx = world.subd_selected_face.expect("picked face");
    let offset = scale3(world.subd_extrude_normal, 10.0);
    let extruded = subd_extrude_face(cage, face_idx, offset).expect("typed-distance extrude");
    let host = world.host();
    add_feature(
        &host,
        "subdSurface",
        json!({
            "vertices": extruded.vertices,
            "faces": extruded.faces,
            "subdivLevels": 2,
        }),
    );
    assert_healthy(&host);
    world.subd_extruded = Some(extruded);
}

#[then("the face moves 10 mm along its normal with new side faces")]
fn then_face_moves_10_mm_along_normal(world: &mut SubdMeshWorld) {
    let orig = world.subd_cage.as_ref().expect("original cage");
    let extruded = assert_owner_and_part_subd(world);
    let face_idx = world.subd_selected_face.expect("picked face");
    let n = world.subd_extrude_normal;

    assert_eq!(extruded.faces.len(), orig.faces.len() + 4);
    let cap_face = &extruded.faces[face_idx];
    for (&vi, &orig_p) in cap_face
        .iter()
        .zip(world.subd_extrude_orig_face_verts.iter())
    {
        let p = extruded.vertices[vi];
        let expected = [
            orig_p[0] + 10.0 * n[0],
            orig_p[1] + 10.0 * n[1],
            orig_p[2] + 10.0 * n[2],
        ];
        assert!(
            dist3(p, expected) < 1e-9,
            "extruded vertex expected {expected:?}, got {p:?}"
        );
    }
}
