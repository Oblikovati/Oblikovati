// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD binding for `chamfer-14`: chamfer the closed circular edge at the end of a screw head.
use super::super::super::*;
use super::setup::solid_volume;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs},
};
use oblikovati_gui::GuiTemplateKind;
use serde_json::json;
use std::cell::Cell;
use std::f64::consts::PI;

thread_local! {
    static SCREW_BEFORE_BOSS_CHAMFER: Cell<f64> = const { Cell::new(0.0) };
}

fn hex_key(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn find_closed_circular_edge_at_z(world: &mut ApplicationWorld, z_cm: f64) -> String {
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
            if at_z {
                return hex_key(&key);
            }
        }
    }
    panic!("expected closed circular edge at z={z_cm} cm");
}

#[given(
    "a part built as a cylinder with a 0.3 mm 45 degree chamfer on one end and a smaller cylinder boss on the other"
)]
fn build_screw_head_with_boss(world: &mut ApplicationWorld) {
    world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    let client = Client::new(world.app().owner.document_host());
    // Main cylinder (screw head): diameter 10 mm, height 6 mm (Z = 0..6 mm).
    let sk_head = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("head sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk_head.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "5 mm".into(),
            ..Default::default()
        })
        .expect("head circle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk_head.sketch_index,
                "profileIndex": 0,
                "distance": "6 mm",
                "operation": "new",
            }))),
        })
        .expect("extrude head");
    world.pump(Vec::new());
    // 0.3 mm 45 deg chamfer on bottom end (Z = 0 mm).
    let bottom_edge = find_closed_circular_edge_at_z(world, 0.0);
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "edgeRefs": [bottom_edge],
                "chamferType": "distance-and-angle",
                "distance": "0.3 mm",
                "angle": "45 deg",
            }))),
        })
        .expect("head bottom chamfer");
    assert_eq!(reply.0.expect("chamfer reply")["healthy"], true);
    world.pump(Vec::new());
    // Smaller cylinder boss on the other end (Z = 6..18 mm, diameter 5.4 mm / radius 2.7 mm).
    let client = Client::new(world.app().owner.document_host());
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![oblikovati_api::types::WORK_REF_XY_PLANE.into()]),
            offset: "6 mm".into(),
            ..Default::default()
        })
        .expect("offset plane at Z=6 mm");
    let sk_boss = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("boss sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk_boss.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "2.7 mm".into(),
            ..Default::default()
        })
        .expect("boss circle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk_boss.sketch_index,
                "profileIndex": 0,
                "distance": "12 mm",
                "operation": "join",
            }))),
        })
        .expect("join boss");
    world.pump(Vec::new());
    SCREW_BEFORE_BOSS_CHAMFER.with(|c| c.set(solid_volume(world)));
}

#[when("a 0.3 mm chamfer is added on the closed circular edge of the boss through the bridge")]
fn add_boss_end_chamfer(world: &mut ApplicationWorld) {
    let boss_edge = find_closed_circular_edge_at_z(world, 1.8);
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "edgeRefs": [boss_edge],
                "distance": "0.3 mm",
            }))),
        })
        .expect("boss closed circular edge chamfer");
    assert_eq!(reply.0.expect("boss chamfer reply")["healthy"], true);
    world.pump(Vec::new());
}

#[then("the chamfer is created and the body stays a valid B-rep")]
fn verify_boss_chamfer_valid(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Chamfer2"),
        "expected Chamfer2 in browser"
    );
    let doc = world.active_id();
    let eval = world.app().owner.part_scenes_current(doc).unwrap();
    for rec in eval.health() {
        assert!(
            matches!(
                rec.status,
                oblikovati_model::feature::FeatureEvaluationStatus::Healthy
            ),
            "feature {:?} not healthy: {:?}",
            rec.feature,
            rec.status
        );
    }
    let before = SCREW_BEFORE_BOSS_CHAMFER.with(Cell::get);
    let after = solid_volume(world);
    let removed = before - after;
    let (r, d) = (0.27_f64, 0.03_f64);
    let expected = PI * (r * d * d - d.powi(3) / 3.0);
    assert!(
        (removed - expected).abs() < 1e-4,
        "chamfer-14 removed {removed:.6} cm^3, expected {expected:.6} cm^3"
    );
}
