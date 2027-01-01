// SPDX-License-Identifier: GPL-2.0-only
//! Stitch makes one shell from surfaces of different tools (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::collections::add_flat_patch,
            shared::{add_named_feature, click_ui_widget, ensure_part_doc, list_model_features},
            surfaces_ext::faces::{edges_of, only_body},
            tool_picks::{accept, begin, made, pick_at, pick_from_corner},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

const STITCH: &str = "Surface.Stitch";
const SURFACES: &str = "Surfaces";
/// Side in cm of the square surface, and height in cm of the wall on its edge at X = `SIDE`.
const SIDE: f64 = 10.0;
const HEIGHT: f64 = 5.0;
const SAME_CM: f64 = 1e-4; // tol:display

/// A wall that stands on the line X = `SIDE` of the XY plane.
#[given("a surface body made by an existing tool, for example an extruded surface")]
fn given_extruded_wall(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create");
    let line = AddSketchEntityArgs {
        sketch_index: sketch.sketch_index,
        kind: "line".into(),
        points: Some(vec![Some(vec![SIDE, 0.0]), Some(vec![SIDE, SIDE])]),
        ..Default::default()
    };
    client.sketch().add_entity(&line).expect("sketch.addEntity");
    let args = json!({
        "sketchIndex": sketch.sketch_index, "profileIndex": 0,
        "distance": format!("{HEIGHT} cm"), "operation": "new", "surface": true
    });
    add_named_feature(world, "extrude", args, "ExtrudedSrf1");
}

#[given("a surface body made by a Class-A surface tool that shares an edge with it")]
fn given_patch_at_wall(world: &mut BddWorld) {
    add_flat_patch(world, "SharedEdgeSrf2", [0.0, SIDE], [0.0, SIDE]);
}

#[when("I run Stitch and select both surface bodies")]
fn when_pick_wall_and_patch(world: &mut BddWorld) {
    begin(world, STITCH);
    pick_at(world, SURFACES, [SIDE / 2.0, SIDE / 2.0, 0.0]);
    pick_from_corner(world, SURFACES, [SIDE, SIDE / 2.0, HEIGHT / 2.0]);
    expect::field_value(world, SURFACES, "2 (min 2)");
}

#[when("I set the maximum tolerance to 0.01 mm")]
fn when_set_stitch_tolerance(world: &mut BddWorld) {
    fill_field(world, "Tolerance", "0.01 mm");
}

#[when("I click OK in Properties")]
fn when_accept_stitch(world: &mut BddWorld) {
    accept(world);
}

#[then("the part contains one stitched surface feature in the browser")]
fn then_stitch_in_browser(world: &mut BddWorld) {
    let name = made(world);
    expect::browser_rows(world, &[&name], true);
    let features = list_model_features(world);
    let stitches = features.iter().filter(|it| it.kind == "stitch");
    assert_eq!(stitches.count(), 1, "stitch features in {features:?}");
    assert_feature_healthy(world, &name);
}

#[then("the two input surface bodies are superseded by one stitched surface body")]
fn then_one_body_of_stitch(world: &mut BddWorld) {
    let body = only_body(world);
    assert_eq!(body.feature_name, made(world), "feature of the body");
    assert!(
        !body.solid && body.shells == 1 && body.faces == 2,
        "expected one open shell of two faces, got {body:?}"
    );
}

/// Each square has four edges, thus a shell with a common edge has seven. Only one of them has all
/// its points on the line between the squares.
#[then("the shared boundary has no free edge")]
fn then_boundary_is_common(world: &mut BddWorld) {
    let edges = edges_of(world, &made(world));
    let is_between = |edge: &&Vec<[f64; 3]>| {
        let is_near = |at: &[f64; 3]| (at[0] - SIDE).abs() <= SAME_CM && at[2].abs() <= SAME_CM;
        edge.iter().all(is_near)
    };
    let between = edges.iter().filter(is_between).count();
    assert_eq!((edges.len(), between), (7, 1), "all edges and common edges");
}

/// Thicken takes the complete shell from a click on one of its faces.
#[then("the stitched result can be selected as a surface body by other commands")]
fn then_thicken_takes_shell(world: &mut BddWorld) {
    let stitched = made(world);
    begin(world, "Modify.Thicken");
    pick_at(world, "Faces", [SIDE / 2.0, SIDE / 2.0, 0.0]);
    // The part has no solid for the other outputs.
    click_ui_widget(world, "New solid");
    accept(world);
    let thick = made(world);
    assert_ne!(thick, stitched, "the feature of Thicken");
    assert_feature_healthy(world, &thick);
}

#[given("two surface bodies made by Class-A surface tools sharing an edge")]
fn given_two_patches_sharing_edge(world: &mut BddWorld) {
    add_flat_patch(world, "SrfA", [0.0, SIDE], [0.0, SIDE]);
    add_flat_patch(world, "SrfB", [SIDE, 2.0 * SIDE], [0.0, SIDE]);
}

#[when("I run Stitch on them")]
fn when_stitch_patches(world: &mut BddWorld) {
    begin(world, STITCH);
    for x in [SIDE / 2.0, 1.5 * SIDE] {
        pick_at(world, SURFACES, [x, SIDE / 2.0, 0.0]);
    }
    accept(world);
}

#[then("one shell results with no free edge on the shared boundary")]
fn then_one_shell_of_patches(world: &mut BddWorld) {
    then_one_body_of_stitch(world);
    then_boundary_is_common(world);
}
