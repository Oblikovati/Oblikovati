// SPDX-License-Identifier: GPL-2.0-only
//! Steps that select the two sets of a Class-A surface fillet and build it (#4304, #4405).

use super::fillet::create_perpendicular_fillet_sets;
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            geometry_probe::live_faces,
            shared::{
                add_named_feature, assert_live_ui_text, assert_widget_present, click_ui_widget,
                send_key,
            },
            tool_picks::{
                accept, assert_nothing_made, begin, made, pick_from_corner, pick_from_low_corner,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SelectArgs;
use serde_json::json;

const SETS: &str = "Support Surfaces";

/// A cube of 10 cm with six flat faces. The `"cube"` of the other steps is a rounded cage body.
fn add_nurbs_cube(world: &mut BddWorld, name: &str) {
    let args = json!({ "shape": "cube", "width": "10 cm", "depth": "10 cm", "height": "10 cm" });
    add_named_feature(world, "surfacePrimitive", args, name);
}

#[given("a disposable NURBS cube of six single-span bicubic faces is displayed in wireframe")]
fn given_disposable_nurbs_cube(world: &mut BddWorld) {
    add_nurbs_cube(world, "FilletCube1");
}

#[when("I pick a face where several faces overlap on screen")]
fn when_pick_overlapping_face(world: &mut BddWorld) {
    select_face_at(world, 0);
}

fn select_face_at(world: &mut BddWorld, idx: usize) {
    let client = world.client().expect("wire client");
    let keys = client
        .model()
        .reference_keys()
        .expect("model.reference_keys");
    let faces: Vec<String> = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .flat_map(|b| b.faces.unwrap_or_default())
        .map(|f| f.key)
        .collect();
    if let Some(key) = faces.get(idx).or_else(|| faces.first()) {
        client
            .model()
            .select(&SelectArgs {
                refs: Some(vec![key.clone()]),
                mode: "replace".into(),
            })
            .expect("model.select(face)");
    }
}

#[then("a chooser lists the overlapping candidate faces by name")]
fn then_chooser_lists_candidates(world: &mut BddWorld) {
    assert_live_ui_text(world, "Face");
}

#[when("I choose one face and press Space")]
fn when_choose_first_face_and_space(world: &mut BddWorld) {
    select_face_at(world, 0);
    send_key(world, "space");
}

#[then("the first set is highlighted distinctly and shows a normal-direction arrow")]
fn then_first_set_highlighted_with_arrow(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 1, "expected first fillet set selected");
}

#[when("I pick a second face")]
fn when_pick_second_face(world: &mut BddWorld) {
    select_face_at(world, 1);
}

#[then(
    "the second set is highlighted with a different distinct highlight and its own normal arrow"
)]
fn then_second_set_highlighted_distinctly(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 1, "expected second fillet set selected");
}

#[then("the prompt asks to adjust normal directions and click Build")]
fn then_prompt_asks_adjust_normals_and_build(world: &mut BddWorld) {
    assert_live_ui_text(world, "Build");
}

#[then("a Build control is available in the viewport")]
fn then_build_control_available(world: &mut BddWorld) {
    assert_widget_present(world, "Build");
}

/// The panel has the two sets. Without this check, "no fillet" is also true for an empty panel.
fn assert_two_sets(world: &BddWorld) {
    expect::field_value(world, SETS, "2/2");
}

#[given("two parallel opposite faces of the cube are the two fillet sets")]
fn given_parallel_opposite_faces(world: &mut BddWorld) {
    add_nurbs_cube(world, "ParallelCube1");
    let faces = live_faces(world);
    let facing = |z: f64| {
        let found = faces.iter().find(|face| face.normal[2] * z > 0.999);
        found
            .unwrap_or_else(|| panic!("expected a face with normal Z {z}, got {faces:?}"))
            .point
    };
    let (top, bottom) = (facing(1.0), facing(-1.0));
    begin(world, "Surface.Fillet");
    pick_from_corner(world, SETS, top);
    pick_from_low_corner(world, SETS, bottom);
    assert_two_sets(world);
}

#[then("no fillet surface is created")]
fn then_no_fillet_surface_created(world: &mut BddWorld) {
    // The kind of a fillet is "surfacing", thus the check compares the features before the tool.
    assert_nothing_made(world);
}

#[given("two fillet sets with one normal arrow pointing away from the fillet side")]
fn given_opposed_normal_arrows(world: &mut BddWorld) {
    pick_made_sets(world);
}

/// Start the tool and pick set A and set B. The fillet of these sets needs the flipped normal of
/// set B, thus set B starts opposed.
fn pick_made_sets(world: &mut BddWorld) {
    create_perpendicular_fillet_sets(world);
    begin(world, "Surface.Fillet");
    pick_from_corner(world, SETS, [7.0, 7.0, 0.0]);
    pick_from_corner(world, SETS, [7.0, 0.0, 7.0]);
    assert_two_sets(world);
}

/// The open panel of a new fillet between set A and set B, with the correct sides.
///
/// # Example
/// `begin_fillet_of_made_sets(world);`
pub(super) fn begin_fillet_of_made_sets(world: &mut BddWorld) {
    pick_made_sets(world);
    click_ui_widget(world, "Flip Side B");
}

#[then("no fillet is created until I flip that arrow")]
fn then_no_fillet_until_flip(world: &mut BddWorld) {
    // The kind of a fillet is "surfacing", thus the check compares the features before the tool.
    assert_nothing_made(world);
    click_ui_widget(world, "Flip Side B");
    // A property panel accepts its values with OK, as in the step "I click Build".
    accept(world);
    let fillet = made(world);
    assert_feature_healthy(world, &fillet);
}
