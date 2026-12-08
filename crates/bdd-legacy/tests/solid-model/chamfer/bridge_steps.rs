// SPDX-License-Identifier: GPL-2.0-only
//! Desktop BDD bindings for bridge Chamfer face selection and distance-and-angle parity (chamfer-11, chamfer-12).
use super::super::super::*;
use super::setup::solid_volume;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_gui::GuiTemplateKind;
use serde_json::json;
use std::f64::consts::PI;

fn add_circle_extrude(
    world: &mut ApplicationWorld,
    diameter_mm: f64,
    height_mm: f64,
    operation: &str,
) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create XY sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: format!("{} mm", diameter_mm * 0.5),
            ..Default::default()
        })
        .expect("add circle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": format!("{height_mm} mm"),
                "operation": operation,
            }))),
        })
        .expect("extrude circle");
    world.pump(Vec::new());
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn planar_face_ref(world: &mut ApplicationWorld, target_normal: [f64; 3]) -> String {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app.owner.part_scenes_current(doc).unwrap();
    let body = eval.ordered_bodies().next().expect("solid body");
    for key in body.face_reference_keys(session.history(), guid).unwrap() {
        if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
            let n = plane.normal();
            if n[0] * target_normal[0] + n[1] * target_normal[1] + n[2] * target_normal[2] > 0.99 {
                return hex_encode(&key);
            }
        }
    }
    panic!("no planar face matching normal {target_normal:?}");
}

#[given("a part with a 26 mm diameter, 5 mm thick disc and a 10 mm bore")]
fn create_disc_with_bore(world: &mut ApplicationWorld) {
    world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    add_circle_extrude(world, 26.0, 5.0, "new");
    add_circle_extrude(world, 10.0, 5.0, "cut");
}

#[when(
    "the chamfer feature is added through the bridge with a face selection of the planar end face and distance 0.4 mm"
)]
fn add_chamfer_planar_end_face(world: &mut ApplicationWorld) {
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "distance": "0.4 mm",
                "facesGeom": [{ "centroid": [0.0, 0.0, 5.0], "normal": [0.0, 0.0, 1.0] }],
            }))),
        })
        .expect("chamfer planar end face via facesGeom");
    assert_eq!(reply.0.expect("reply")["healthy"], true);
    world.pump(Vec::new());
}

#[then(
    "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature"
)]
fn verify_both_annular_edges_chamfered(world: &mut ApplicationWorld) {
    let r_outer = 1.3_f64;
    let r_inner = 0.5_f64;
    let h = 0.5_f64;
    let d = 0.04_f64;
    let base_vol = PI * (r_outer * r_outer - r_inner * r_inner) * h;
    let expected_vol = base_vol - PI * d * d * (r_outer + r_inner);
    let actual_vol = solid_volume(world);
    assert!(
        (actual_vol - expected_vol).abs() < 1e-4,
        "expected annular chamfered volume {expected_vol}, got {actual_vol}"
    );
}

#[then(
    "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`"
)]
fn verify_chamfer_accepts_face_refs(world: &mut ApplicationWorld) {
    let bottom_face = planar_face_ref(world, [0.0, 0.0, -1.0]);
    let vol_before = solid_volume(world);
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "distance": "0.4 mm",
                "faceRefs": [bottom_face],
            }))),
        })
        .expect("chamfer bottom planar face via faceRefs");
    assert_eq!(reply.0.expect("reply")["healthy"], true);
    world.pump(Vec::new());
    let vol_after = solid_volume(world);
    let expected_removed = PI * 0.04_f64.powi(2) * (1.3 + 0.5);
    assert!(
        ((vol_before - vol_after) - expected_removed).abs() < 1e-4,
        "faceRefs chamfer: expected removed {expected_removed}, got {}",
        vol_before - vol_after
    );
}

#[then("a cylindrical face selection chamfers the circles at both ends of the face")]
fn verify_cylindrical_face_chamfers_both_ends(world: &mut ApplicationWorld) {
    world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    add_circle_extrude(world, 26.0, 5.0, "new");
    let vol_before = solid_volume(world);
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "distance": "0.5 mm",
                "facesGeom": [{ "point": [13.0, 0.0, 2.5], "normal": [1.0, 0.0, 0.0] }],
            }))),
        })
        .expect("chamfer cylindrical face via facesGeom");
    assert_eq!(reply.0.expect("reply")["healthy"], true);
    world.pump(Vec::new());
    let vol_after = solid_volume(world);
    let d = 0.05_f64;
    let r = 1.3_f64;
    let expected_removed = 2.0 * PI * (r * d * d - d.powi(3) / 3.0);
    assert!(
        ((vol_before - vol_after) - expected_removed).abs() < 1e-4,
        "cylindrical chamfer: expected removed {expected_removed}, got {}",
        vol_before - vol_after
    );
}

#[given("a cylinder 10 mm in diameter and 12 mm long")]
fn create_cylinder_10x12(world: &mut ApplicationWorld) {
    world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    add_circle_extrude(world, 10.0, 12.0, "new");
}

#[when(
    "a chamfer of type distance-and-angle with distance 0.5 mm and angle 45 deg is added on its end circles"
)]
fn add_distance_angle_chamfer_on_end_circles(world: &mut ApplicationWorld) {
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "chamferType": "distance-and-angle",
                "distance": "0.5 mm",
                "angle": "45 deg",
                "facesGeom": [{ "point": [5.0, 0.0, 6.0], "normal": [1.0, 0.0, 0.0] }],
            }))),
        })
        .expect("distance-and-angle chamfer on cylinder end circles");
    assert_eq!(reply.0.expect("reply")["healthy"], true);
    world.pump(Vec::new());
}

#[then("the volume removed equals the equal-distance 0.5 mm chamfer")]
fn verify_distance_angle_45_equals_equal_distance(world: &mut ApplicationWorld) {
    let r = 0.5_f64;
    let h = 1.2_f64;
    let d = 0.05_f64;
    let base_vol = PI * r * r * h;
    let da_removed = base_vol - solid_volume(world);

    world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    add_circle_extrude(world, 10.0, 12.0, "new");
    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "distance": "0.5 mm",
                "facesGeom": [{ "point": [5.0, 0.0, 6.0], "normal": [1.0, 0.0, 0.0] }],
            }))),
        })
        .expect("equal-distance chamfer on cylinder end circles");
    assert_eq!(reply.0.expect("reply")["healthy"], true);
    world.pump(Vec::new());
    let eq_removed = base_vol - solid_volume(world);
    let expected_removed = 2.0 * PI * (r * d * d - d.powi(3) / 3.0);
    assert!(
        (da_removed - eq_removed).abs() < 1e-5 && (da_removed - expected_removed).abs() < 1e-4,
        "expected distance-and-angle 45 deg removed ({da_removed}) == equal-distance ({eq_removed}) == analytic ({expected_removed})"
    );
}
