// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for bridge Chamfer scenarios (chamfer-13, #4237).
use super::super::super::*;
use super::setup::{open_chamfer_fixture, solid_volume};
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use serde_json::json;
use std::cell::Cell;
use std::f64::consts::PI;

thread_local! {
    static CYLINDER_BASE_VOLUME: Cell<f64> = const { Cell::new(0.0) };
}

fn hex_key(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn total_solid_volume(world: &mut ApplicationWorld) -> f64 {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).expect("session");
    let guid = ws.identity(doc).expect("id").internal_name;
    let eval = app.owner.part_scenes_current(doc).expect("part evaluation");
    eval.ordered_bodies()
        .map(|body| body.volume(session.history(), guid).expect("body volume"))
        .sum()
}

fn find_cylinder_end_edge_hex(world: &mut ApplicationWorld, center_x_cm: f64, z_cm: f64) -> String {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).expect("session");
    let guid = ws.identity(doc).expect("id").internal_name;
    let eval = app.owner.part_scenes_current(doc).expect("part evaluation");
    for body in eval.ordered_bodies() {
        for key in body
            .edge_reference_keys(session.history(), guid)
            .expect("edges")
        {
            let Ok(segs) = body.edge_display_segments(session.history(), guid, &key, 0.02) else {
                continue;
            };
            if segs.is_empty() {
                continue;
            }
            let at_z = segs
                .iter()
                .all(|[a, b]| (a[2] - z_cm).abs() < 1e-2 && (b[2] - z_cm).abs() < 1e-2);
            let near_x = segs.iter().all(|[a, _]| (a[0] - center_x_cm).abs() < 0.75);
            if at_z && near_x {
                return hex_key(&key);
            }
        }
    }
    panic!("expected circular end edge at x={center_x_cm}, z={z_cm}");
}

fn add_cylinder_body(world: &mut ApplicationWorld, center_x_mm: f64) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create cylinder sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![center_x_mm, 0.0])]),
            radius: "5.8 mm".into(),
            ..Default::default()
        })
        .expect("add 11.6 mm diameter circle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": "57 mm",
                "operation": "new"
            }))),
        })
        .expect("extrude 57 mm cylinder");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("a cylinder 11.6 mm in diameter and 57 mm long")]
fn cylinder_11_6mm_by_57mm(world: &mut ApplicationWorld) {
    open_chamfer_fixture(world, "fixtures/cad/blank-metric-part.opd");
    add_cylinder_body(world, 0.0);
    CYLINDER_BASE_VOLUME.with(|cell| cell.set(solid_volume(world)));
}

#[when(
    "a chamfer is added through the bridge on one end circle with `chamferType` two-distance, distance 7 mm and distance2 2.5 mm"
)]
fn add_two_distance_chamfer_via_bridge(world: &mut ApplicationWorld) {
    let top_edge = find_cylinder_end_edge_hex(world, 0.0, 5.7);
    let client = Client::new(world.app().owner.document_host());
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "edgeRefs": [top_edge],
                "chamferType": "two-distance",
                "distance": "7 mm",
                "distance2": "2.5 mm",
                "referenceFaceGeom": {
                    "point": [5.8, 0.0, 28.5],
                    "normal": [1.0, 0.0, 0.0]
                }
            }))),
        })
        .expect("two-distance chamfer through bridge should succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(
    "the feature is created with 7 mm along one face and 2.5 mm along the other, matching the SolidWorks Chamfer (distance-distance type)"
)]
fn verify_two_distance_chamfer_volume(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Chamfer1"),
        "expected Chamfer1 in browser"
    );
    let base_vol = CYLINDER_BASE_VOLUME.with(Cell::get);
    let after_vol = solid_volume(world);
    let removed = base_vol - after_vol;
    let expected = PI * 0.7 * (0.58 * 0.25 - 0.25 * 0.25 / 3.0);
    assert!(
        (removed - expected).abs() < 2e-3,
        "chamfer-13 removed {removed:.5} cm^3, expected {expected:.5} cm^3"
    );
}

#[then("swapping the two distances mirrors the bevel")]
fn verify_swapping_two_distances_mirrors_bevel(world: &mut ApplicationWorld) {
    let before_a = total_solid_volume(world);
    let bottom_edge_a = find_cylinder_end_edge_hex(world, 0.0, 0.0);
    {
        let client = Client::new(world.app().owner.document_host());
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "chamfer".into(),
                args: JsonValue(Some(json!({
                    "edgeRefs": [bottom_edge_a],
                    "chamferType": "two-distance",
                    "distance": "4 mm",
                    "distance2": "2 mm",
                    "referenceFaceGeom": {
                        "point": [5.8, 0.0, 28.5],
                        "normal": [1.0, 0.0, 0.0]
                    }
                }))),
            })
            .expect("4 mm x 2 mm chamfer on bottom end");
    }
    world.pump(Vec::new());
    let delta_a = before_a - total_solid_volume(world);
    let expected_a = PI * 0.4 * (0.58 * 0.2 - 0.2 * 0.2 / 3.0);
    assert!(
        (delta_a - expected_a).abs() < 2e-3,
        "4x2 removed {delta_a:.5}, expected {expected_a:.5}"
    );

    // Add a second identical cylinder offset in +X and apply swapped distances (2 mm wall, 4 mm cap).
    add_cylinder_body(world, 40.0);
    let before_b = total_solid_volume(world);
    let bottom_edge_b = find_cylinder_end_edge_hex(world, 4.0, 0.0);
    {
        let client = Client::new(world.app().owner.document_host());
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "chamfer".into(),
                args: JsonValue(Some(json!({
                    "edgeRefs": [bottom_edge_b],
                    "chamferType": "two-distance",
                    "distance": "2 mm",
                    "distance2": "4 mm",
                    "referenceFaceGeom": {
                        "point": [45.8, 0.0, 28.5],
                        "normal": [1.0, 0.0, 0.0]
                    }
                }))),
            })
            .expect("swapped 2 mm x 4 mm chamfer on second cylinder");
    }
    world.pump(Vec::new());
    let delta_b = before_b - total_solid_volume(world);
    let expected_b = PI * 0.2 * (0.58 * 0.4 - 0.4 * 0.4 / 3.0);
    assert!(
        (delta_b - expected_b).abs() < 2e-3,
        "swapped 2x4 removed {delta_b:.5}, expected {expected_b:.5}"
    );
    assert!(
        (delta_a - delta_b).abs() > 0.01,
        "swapping distance and distance2 must mirror the bevel ({delta_a:.5} vs {delta_b:.5})"
    );
}

#[then("the accepted chamfer types are listed by `list_feature_kinds`")]
fn verify_chamfer_types_in_list_feature_kinds(world: &mut ApplicationWorld) {
    let client = Client::new(world.app().owner.document_host());
    let kinds = client
        .features()
        .list()
        .expect("features.list")
        .kinds
        .expect("kinds");
    let chamfer = kinds
        .iter()
        .find(|info| info.kind == "chamfer")
        .expect("chamfer kind in list_feature_kinds");
    let schema = chamfer.schema.0.as_ref().expect("chamfer schema");
    let props = schema["properties"].as_object().expect("properties");
    assert!(props.contains_key("referenceFaceGeom"));
    let types = props["chamferType"]["enum"]
        .as_array()
        .expect("chamferType enum");
    for expected in ["equal", "two-distance", "distance-angle"] {
        assert!(
            types.iter().any(|v| v == expected),
            "expected {expected:?} in chamferType enum: {types:?}"
        );
    }
}
