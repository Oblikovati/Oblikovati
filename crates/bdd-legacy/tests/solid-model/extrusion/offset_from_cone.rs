// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD binding for `extrusion-offset-from-cone` (#4238).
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

fn cone_dimple_volume_mm3() -> f64 {
    let r = 2.0_f64;
    let h = r / 60.0_f64.to_radians().tan();
    std::f64::consts::PI * r * r * h / 3.0
}

#[given("a 6 mm diameter cylinder 8 mm long with a 60 deg conical dimple cut into its end face")]
fn cylinder_with_conical_dimple(world: &mut ApplicationWorld) {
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
    assert_eq!(wp_end, 3, "expected offset work plane at index 3");
    let sk_cut = create_sketch_on_work_plane(world, wp_end);
    add_circle(world, sk_cut, [0.0, 0.0], 2.0);
    add_extrude_json(
        world,
        json!({
            "sketchIndex": sk_cut,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "distance": "6 mm",
            "taper": "-60 deg",
        }),
    );
    assert_model_healthy(world);
}

#[when(
    "a hexagon pocket is cut from the end face with offset-from-surface 3 mm from the conical face"
)]
fn cut_hexagon_pocket_offset_from_cone(world: &mut ApplicationWorld) {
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
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![3.0_f64.sqrt(), 0.0])]),
                ..Default::default()
            })
            .expect("add hex polygon");
        sk.sketch_index
    };
    let h_apex_mm = 2.0 / 60.0_f64.to_radians().tan();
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
                "point": [1.0, 0.0, 8.0 - h_apex_mm * 0.5],
                "normal": [-0.5, 0.0, 0.8660254]
            },
        }),
    );
}

#[then("the pocket floor lies 3 mm beyond the cone apex")]
fn assert_pocket_floor_beyond_cone_apex(world: &mut ApplicationWorld) {
    assert_model_healthy(world);
    let client = Client::new(world.app().owner.document_host());
    let refs = client
        .model()
        .reference_keys()
        .expect("model reference_keys");
    let bodies = refs.bodies.expect("bodies in reference_keys");
    assert_eq!(bodies.len(), 1, "expected exactly one solid body");
    let faces = bodies[0].faces.as_ref().expect("faces on body");
    let cone_faces: Vec<_> = faces.iter().filter(|f| f.kind == "cone").collect();
    assert!(
        !cone_faces.is_empty(),
        "expected conical floor face(s) in pocket: {:?}",
        faces.iter().map(|f| &f.kind).collect::<Vec<_>>()
    );
    let min_cone_z_mm = cone_faces
        .iter()
        .filter_map(|f| f.point.as_ref().and_then(|c| c.get(2).copied()))
        .fold(f64::INFINITY, f64::min);
    let orig_apex_z_mm = 8.0 - 2.0 / 60.0_f64.to_radians().tan();
    assert!(
        min_cone_z_mm < orig_apex_z_mm - 2.5,
        "expected offset cone floor below original apex ({orig_apex_z_mm:.3} mm), got min cone centroid z={min_cone_z_mm:.3} mm"
    );
}

#[then("the volume removed is about 27 mm3 for a 1.732 mm circumradius hexagon")]
fn assert_offset_cone_volume_removed(world: &mut ApplicationWorld) {
    let before_hex_mm3 = BASE_CYLINDER_VOL_MM3 - cone_dimple_volume_mm3();
    let after_hex_mm3 = body_volume_mm3(world, 0);
    let removed_mm3 = before_hex_mm3 - after_hex_mm3;
    assert!(
        (removed_mm3 - 27.0).abs() < 0.5,
        "expected ~27.0 mm^3 removed by offset-from-cone hex pocket, got {removed_mm3:.4} mm^3"
    );
}
