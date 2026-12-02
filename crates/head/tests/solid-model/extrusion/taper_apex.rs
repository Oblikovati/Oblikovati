// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD binding for `extrusion-taper-apex` (#4236).
use super::super::ApplicationWorld;
use super::priority_helpers::{
    add_circle, add_extrude_json, assert_model_healthy, body_volume_mm3, create_offset_plane,
    create_sketch_on_plane, create_sketch_on_work_plane, new_metric_part,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    wire::{AddSketchEntityArgs, CreateSketchArgs},
};
use serde_json::json;

const BASE_CYLINDER_VOL_MM3: f64 = std::f64::consts::PI * 3.0 * 3.0 * 8.0;

#[given(
    "a cylinder 8 mm long and 6 mm in diameter with a circle of radius 1.91 mm sketched on its end face"
)]
fn cylinder_with_end_circle_sketch(world: &mut ApplicationWorld) {
    new_metric_part(world);
    let sk_base = create_sketch_on_plane(world, "XY");
    add_circle(world, sk_base, [0.0, 0.0], 3.0);
    add_extrude_json(
        world,
        json!({
            "sketchIndex": sk_base,
            "profileIndex": 0,
            "distance": "8 mm",
            "operation": "new",
        }),
    );
    let wp_end = create_offset_plane(world, "XY", 8.0);
    let sk_cut = create_sketch_on_work_plane(world, wp_end);
    add_circle(world, sk_cut, [0.0, 0.0], 1.9126);
    world.pump(Vec::new());
}

#[when("a cut of depth 6 mm with an inward taper of 60 deg is added through the bridge")]
fn add_inward_tapered_cut_through_bridge(world: &mut ApplicationWorld) {
    add_extrude_json(
        world,
        json!({
            "sketchIndex": 1,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "distance": "6 mm",
            "taper": "-60 deg",
        }),
    );
}

#[then("the cut ends at the cone apex 1.1 mm deep and removes about 4.2 mm3, as in SolidWorks")]
fn assert_cone_apex_volume_removed(world: &mut ApplicationWorld) {
    let remaining_mm3 = body_volume_mm3(world, 0);
    let removed_mm3 = BASE_CYLINDER_VOL_MM3 - remaining_mm3;
    let r = 1.9126_f64;
    let h_apex = r / 60.0_f64.to_radians().tan();
    let expected_mm3 = std::f64::consts::PI * r * r * h_apex / 3.0;
    let rel_err = (removed_mm3 - expected_mm3).abs() / expected_mm3;
    assert!(
        rel_err < 1e-3,
        "cone apex cut removed {removed_mm3:.4} mm^3, expected {expected_mm3:.4} mm^3 (rel_err={rel_err:.6})"
    );
}

#[then("the result is one healthy solid with a conical face")]
fn assert_one_healthy_solid_with_conical_face(world: &mut ApplicationWorld) {
    assert_model_healthy(world);
    let client = Client::new(world.app().owner.document_host());
    let refs = client
        .model()
        .reference_keys()
        .expect("model reference_keys");
    let bodies = refs.bodies.expect("bodies in reference_keys");
    assert_eq!(bodies.len(), 1, "expected exactly one solid body");
    let faces = bodies[0].faces.as_ref().expect("faces on body");
    assert!(
        faces.iter().any(|f| f.kind == "cone"),
        "expected a conical face in body faces: {:?}",
        faces.iter().map(|f| &f.kind).collect::<Vec<_>>()
    );
}

#[then("a following extrude-to-offset-from-surface cut can reference that conical face")]
fn assert_downstream_offset_from_surface_cut_on_cone(world: &mut ApplicationWorld) {
    let before_mm3 = body_volume_mm3(world, 0);
    let sk_hex = {
        let client = Client::new(world.app().owner.document_host());
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(3)),
                ..Default::default()
            })
            .expect("create hex sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "polygon".into(),
                sides: 6,
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![1.5, 0.0])]),
                ..Default::default()
            })
            .expect("add hex polygon");
        sk.sketch_index
    };
    let h_apex_mm = 1.9126 / 60.0_f64.to_radians().tan();
    add_extrude_json(
        world,
        json!({
            "sketchIndex": sk_hex,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "extent": "offset-from-surface",
            "offset": "3 mm",
            "reverseOffset": false,
            "toFaceGeom": {
                "point": [1.9126 * 0.5, 0.0, 8.0 - h_apex_mm * 0.5],
                "normal": [-0.5, 0.0, 0.8660254]
            },
        }),
    );
    assert_model_healthy(world);
    let after_mm3 = body_volume_mm3(world, 0);
    let hex_area_mm2 = 1.5 * 3.0_f64.sqrt() * 1.5 * 1.5;
    let expected_removed_mm3 = hex_area_mm2 * (3.0 / 60.0_f64.to_radians().sin());
    let removed_mm3 = before_mm3 - after_mm3;
    assert!(
        (removed_mm3 - expected_removed_mm3).abs() < 1.0,
        "expected downstream hex cut to remove {expected_removed_mm3:.4} mm^3, got {removed_mm3:.4} mm^3"
    );
}
