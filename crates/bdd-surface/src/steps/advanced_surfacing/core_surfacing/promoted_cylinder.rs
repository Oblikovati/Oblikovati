// SPDX-License-Identifier: GPL-2.0-only
//! The surface tools use the faces and edges of an extruded cylinder (#4405).

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        geometry_probe::{Point3, distance, edge_key, edge_samples, face_key},
        joints::{assert_curvature_with_others, assert_tangent_to_others},
        ops::fillet::add_fillet_on,
        shared::{add_named_feature, ensure_part_doc},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

const CYLINDER: &str = "CylSrf1";
const SKIN: &str = "AdjacentSkin1";
const SIDE_SKIN: &str = "SideSkin1";
const FLOOR: &str = "FloorSkin1";
const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const SAME_CM: f64 = 1e-4; // tol:display

/// A quarter of a cylinder around the Z axis, from the X axis to the Y axis.
#[given("an analytic cylindrical surface body created by Extrude in Surface mode")]
fn given_extruded_quarter(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create");
    let places = [[0.0, 0.0], [RADIUS, 0.0], [0.0, RADIUS]];
    let arc = AddSketchEntityArgs {
        sketch_index: sketch.sketch_index,
        kind: "arc".into(),
        points: Some(places.map(|at| Some(at.to_vec())).to_vec()),
        ccw: true,
        ..Default::default()
    };
    client.sketch().add_entity(&arc).expect("sketch.addEntity");
    let args = json!({
        "sketchIndex": sketch.sketch_index, "profileIndex": 0,
        "distance": format!("{HEIGHT} cm"), "operation": "new", "surface": true
    });
    add_named_feature(world, "extrude", args, CYLINDER);
}

/// A bicubic skin through four vertical lines. `place` gives X and Y in cm of each line.
fn add_wavy_skin(world: &mut BddWorld, name: &str, place: impl Fn(f64) -> [f64; 2]) {
    let line = |step: u32| {
        let [x, y] = place(f64::from(step));
        [0.0, 1.0, 2.0, 3.0].map(|part| [x, y, HEIGHT * part / 3.0])
    };
    let lines: Vec<_> = (0..4).map(line).collect();
    add_named_feature(world, "networkSurface", json!({ "uCurves": lines }), name);
}

/// One skin is beside each straight edge of the cylinder, with a distance of 2 cm.
#[given("an adjacent bicubic surface body created by Skin")]
fn given_adjacent_skins(world: &mut BddWorld) {
    add_wavy_skin(world, SKIN, |step| {
        [-2.0 - 2.0 * step, RADIUS + 0.2 * step.sin()]
    });
    add_wavy_skin(world, SIDE_SKIN, |step| {
        [RADIUS + 0.2 * step.sin(), -2.0 - 2.0 * step]
    });
}

/// The reference of the edge of `name` with its middle nearest to `near`.
fn edge_at(world: &BddWorld, name: &str, near: Point3) -> String {
    let gap = |index: &usize| distance(edge_samples(world, name, *index, 3)[1], near);
    let nearest = (0..4).min_by(|a, b| gap(a).total_cmp(&gap(b)));
    edge_key(world, name, nearest.expect("four edges"))
}

#[when("I run Surface Fillet, Freeform Blend, Align and Extend across their faces and edges")]
fn when_run_four_tools(world: &mut BddWorld) {
    let middle = HEIGHT / 2.0;
    let blend = json!({
        "surfaceKeys": [face_key(world, CYLINDER), face_key(world, SKIN)],
        "continuityA": "g2", "continuityB": "g2"
    });
    add_named_feature(world, "bridgeSurface", blend, "Blend1");
    let align = json!({
        "masterFaceKey": face_key(world, CYLINDER),
        "masterEdgeKey": edge_at(world, CYLINDER, [RADIUS, 0.0, middle]),
        "slaveFaceKey": face_key(world, SIDE_SKIN),
        "slaveEdgeKey": edge_at(world, SIDE_SKIN, [RADIUS, -2.0, middle]),
        "continuity": "g2"
    });
    add_named_feature(world, "alignSurface", align, "Align1");
    let half = RADIUS * std::f64::consts::FRAC_1_SQRT_2;
    let top = edge_at(world, CYLINDER, [half, half, HEIGHT]);
    let extend = json!({ "edgeRefs": [top], "distance": "5 mm" });
    add_named_feature(world, "extend", extend, "Extend1");
    // The floor must not cross the joints of the other tools at their middle.
    fillet_with_floor(world, HEIGHT / 5.0);
}

/// A skin that crosses the cylinder at this height gives the second set.
fn fillet_with_floor(world: &mut BddWorld, height: f64) {
    let rows = [-3.0, 1.0, 5.0, 9.0].map(|y| [-3.0, 1.0, 5.0, 9.0].map(|x| [x, y, height]));
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), FLOOR);
    let sets = (face_key(world, CYLINDER), face_key(world, FLOOR));
    let args = json!({
        "radius": "5 mm", "sectionMode": "circular", "continuity": "g1", "trimType": "off"
    });
    add_fillet_on(world, sets, args, "Fillet1");
}

/// Each tool made its surface, and no tool changed the cylinder.
#[then("each tool accepts the extruded face and edge without conversion errors")]
fn then_each_tool_made_a_surface(world: &mut BddWorld) {
    let owners: Vec<String> = live_bodies(world)
        .into_iter()
        .map(|it| it.feature_name)
        .collect();
    for name in [CYLINDER, "Blend1", "Align1", "Extend1", "Fillet1"] {
        assert!(
            owners.iter().any(|it| it == name),
            "{name}: no surface in {owners:?}"
        );
    }
    for index in 0..4 {
        let places = edge_samples(world, CYLINDER, index, 9);
        let is_on = |at: &Point3| (at[0].hypot(at[1]) - RADIUS).abs() <= SAME_CM;
        assert!(
            places.iter().all(is_on),
            "edge {index} of the cylinder: {places:?} cm"
        );
    }
}

#[then("the achieved continuity meets the requested G1 or G2 tolerance")]
fn then_joints_are_smooth(world: &mut BddWorld) {
    assert_curvature_with_others(world, "Blend1", 2);
    assert_curvature_with_others(world, "Align1", 1);
    assert_tangent_to_others(world, "Extend1", 1);
    assert_tangent_to_others(world, "Fillet1", 2);
}
