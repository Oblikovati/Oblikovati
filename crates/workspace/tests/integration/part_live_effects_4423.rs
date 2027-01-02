// SPDX-License-Identifier: GPL-2.0-only
//! Live desktop display effects for Part design view visibility, collections, freeform cages,
//! and symmetry (#4423).

use crate::{host_caller::call, seq_guids::SeqGuids};
use oblikovati_api::wire::*;
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::json;

fn part_with_box() -> (Workspace<MemoryDocumentFiles>, SeqGuids, String) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let key = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "LivePart"}),
        );
        let cube = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
        let handle = call(&host, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
        call(
            &host,
            METHOD_FEATURES_ADD,
            json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}}),
        );
        let bodies = call(&host, METHOD_BODY_LIST, json!({}));
        bodies["bodies"][0]["key"].as_str().unwrap().to_owned()
    };
    (ws, guids, key)
}

#[test]
fn design_view_body_visibility_hides_and_restores_displayed_faces() {
    let (mut ws, mut guids, key) = part_with_box();
    let baseline = ws.active_display_snapshot().unwrap().unwrap().faces.len();
    assert!(baseline > 0, "expected displayed box faces");

    let view_id = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        let views = call(&host, METHOD_PART_DESIGN_VIEWS_LIST, json!({}));
        let primary_id = views["views"][0]["id"].as_u64().unwrap();
        let copy = call(
            &host,
            METHOD_PART_DESIGN_VIEWS_COPY,
            json!({"sourceId": primary_id, "name": "Hidden"}),
        );
        let copy_id = copy["view"]["id"].as_u64().unwrap();
        call(
            &host,
            METHOD_PART_DESIGN_VIEWS_ACTIVATE,
            json!({"id": copy_id}),
        );
        call(
            &host,
            METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY,
            json!({"id": copy_id, "bodyKeys": [&key], "visible": false}),
        );
        primary_id
    };
    assert_eq!(
        ws.active_display_snapshot().unwrap().unwrap().faces.len(),
        0
    );

    // Switching back to Primary restores the hidden body in the live snapshot.
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_PART_DESIGN_VIEWS_ACTIVATE,
            json!({"id": view_id}),
        );
    }
    assert_eq!(
        ws.active_display_snapshot().unwrap().unwrap().faces.len(),
        baseline
    );
}

#[test]
fn collection_visibility_color_and_design_view_collection_visibility_affect_display() {
    let (mut ws, mut guids, key) = part_with_box();
    let baseline = ws.active_display_snapshot().unwrap().unwrap().faces.len();
    assert!(baseline > 0);

    let (col_id, primary_id, copy_id) = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        let created = call(
            &host,
            METHOD_COLLECTIONS_CREATE,
            json!({"name": "Layer1", "bodyKeys": [&key], "color": {"r": 51, "g": 102, "b": 204}}),
        );
        let col_id = created["collection"]["id"].as_str().unwrap().to_owned();
        let views = call(&host, METHOD_PART_DESIGN_VIEWS_LIST, json!({}));
        let primary_id = views["views"][0]["id"].as_u64().unwrap();
        let copy = call(
            &host,
            METHOD_PART_DESIGN_VIEWS_COPY,
            json!({"sourceId": primary_id, "name": "NoLayer"}),
        );
        let copy_id = copy["view"]["id"].as_u64().unwrap();
        (col_id, primary_id, copy_id)
    };

    // Collection color tints faces that have no explicit appearance override.
    let colored = ws.active_display_snapshot().unwrap().unwrap();
    assert_eq!(colored.faces.len(), baseline);
    let color = colored.faces[0].color.expect("collection tint color");
    assert!((color[0] - 51.0 / 255.0).abs() < 1e-4);
    assert!((color[1] - 102.0 / 255.0).abs() < 1e-4);
    assert!((color[2] - 204.0 / 255.0).abs() < 1e-4);

    // Hiding the collection hides its assigned bodies live.
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_COLLECTIONS_SET_PROPERTIES,
            json!({"id": &col_id, "visible": false}),
        );
    }
    assert_eq!(
        ws.active_display_snapshot().unwrap().unwrap().faces.len(),
        0
    );

    // Re-showing the collection, then hiding it only in the copied design view.
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_COLLECTIONS_SET_PROPERTIES,
            json!({"id": &col_id, "visible": true}),
        );
        call(
            &host,
            METHOD_PART_DESIGN_VIEWS_ACTIVATE,
            json!({"id": copy_id}),
        );
        call(
            &host,
            METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY,
            json!({"id": copy_id, "collectionIDs": [&col_id], "visible": false}),
        );
    }
    assert_eq!(
        ws.active_display_snapshot().unwrap().unwrap().faces.len(),
        0
    );

    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_PART_DESIGN_VIEWS_ACTIVATE,
            json!({"id": primary_id}),
        );
    }
    assert_eq!(
        ws.active_display_snapshot().unwrap().unwrap().faces.len(),
        baseline
    );
}

fn max_z(ws: &mut Workspace<MemoryDocumentFiles>) -> f64 {
    let snap = ws.active_display_snapshot().unwrap().unwrap();
    snap.faces
        .iter()
        .flat_map(|f| f.triangles.iter().flatten())
        .map(|p| p[2])
        .fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn freeform_cage_edits_change_live_evaluated_geometry() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let fid = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "FreeformLive"}),
        );
        let added = call(
            &host,
            METHOD_FEATURES_ADD,
            json!({
                "kind": featureargs::KIND_FREEFORM_BOX,
                "args": { "sizeX": "2 cm", "sizeY": "2 cm", "sizeZ": "2 cm" }
            }),
        );
        added["id"].as_u64().unwrap()
    };

    let before_z = max_z(&mut ws);
    assert!(before_z.is_finite(), "expected freeform box geometry");

    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_FREEFORM_SET_LEVEL,
            json!({"id": fid, "level": 1}),
        );
        let cage = call(&host, METHOD_FREEFORM_GET_CAGE, json!({"id": fid}));
        let count = cage["vertices"].as_array().unwrap().len();
        let all: Vec<i64> = (0..count as i64).collect();
        call(
            &host,
            METHOD_FREEFORM_MOVE_VERTICES,
            json!({"id": fid, "vertices": all, "translation": [0.0, 0.0, 5.0]}),
        );
    }

    let after_z = max_z(&mut ws);
    assert!(
        after_z > before_z + 2.0,
        "expected freeform cage vertex move to lift live geometry (before={before_z}, after={after_z})"
    );
}

fn min_y(ws: &mut Workspace<MemoryDocumentFiles>) -> f64 {
    let snap = ws.active_display_snapshot().unwrap().unwrap();
    snap.faces
        .iter()
        .flat_map(|f| f.triangles.iter().flatten())
        .map(|p| p[1])
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn symmetry_set_mirrors_live_faces_and_clears_when_disabled() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "SymLive"}),
        );
        let cube = json!({"kind": "block", "min": [0, 1, 0], "max": [2, 3, 2]});
        let handle = call(&host, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
        call(
            &host,
            METHOD_FEATURES_ADD,
            json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}}),
        );
    }

    let baseline = ws.active_display_snapshot().unwrap().unwrap().faces.len();
    assert!(baseline > 0);
    assert!(min_y(&mut ws) >= 0.99);

    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_SYMMETRY_SET,
            json!({"enabled": true, "workPlaneRef": "origin/plane/xz", "showZebra": false}),
        );
    }
    let mirrored = ws.active_display_snapshot().unwrap().unwrap().faces.len();
    assert_eq!(mirrored, baseline * 2);
    assert!(
        min_y(&mut ws) <= -2.99,
        "expected mirrored faces across XZ plane at y = -3"
    );

    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_SYMMETRY_SET,
            json!({"enabled": false, "workPlaneRef": "origin/plane/xz", "showZebra": false}),
        );
    }
    assert_eq!(
        ws.active_display_snapshot().unwrap().unwrap().faces.len(),
        baseline
    );
    assert!(min_y(&mut ws) >= 0.99);
}

#[test]
fn symmetry_set_mirrors_live_faces_across_custom_work_plane_ref_and_name() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let (plane_ref_id, plane_name, plane_index) = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
        call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "SymCustomPlane"}),
        );
        let cube = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
        let handle = call(&host, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
        call(
            &host,
            METHOD_FEATURES_ADD,
            json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}}),
        );
        let created = call(
            &host,
            METHOD_WORK_PLANES_CREATE,
            json!({
                "kind": oblikovati_api::types::WORK_PLANE_OFFSET.0,
                "refs": ["origin/plane/xy"],
                "offset": "5 cm",
            }),
        );
        let plane_ref = created["ref"].as_str().expect("work plane ref").to_owned();
        let feature_id: u64 = plane_ref
            .strip_prefix("plane/")
            .expect("plane/<id> ref")
            .parse()
            .expect("numeric plane id");
        call(
            &host,
            METHOD_FEATURES_RENAME,
            json!({"id": feature_id, "name": "Work Plane1"}),
        );
        let index = created["index"].as_i64().expect("work plane index");
        (plane_ref, "Work Plane1".to_owned(), index)
    };
    assert!(plane_ref_id.starts_with("plane/"), "{plane_ref_id}");
    assert_eq!(plane_name, "Work Plane1");

    let baseline = ws.active_display_snapshot().unwrap().unwrap().faces.len();
    assert!(baseline > 0);
    assert!(max_z(&mut ws) <= 2.01);

    for plane_ref in [plane_ref_id, plane_name, plane_index.to_string()] {
        {
            let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
            call(
                &host,
                METHOD_SYMMETRY_SET,
                json!({"enabled": true, "workPlaneRef": plane_ref, "showZebra": false}),
            );
        }
        let mirrored = ws.active_display_snapshot().unwrap().unwrap().faces.len();
        assert_eq!(
            mirrored,
            baseline * 2,
            "expected mirrored faces for {plane_ref:?}"
        );
        assert!(
            max_z(&mut ws) >= 9.99,
            "expected mirrored faces across z = 5 plane at z = 10 for {plane_ref:?}"
        );
    }
}
