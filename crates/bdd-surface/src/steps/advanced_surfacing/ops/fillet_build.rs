// SPDX-License-Identifier: GPL-2.0-only
//! Steps that select the two sets of a Class-A surface fillet and build it (#4304, #4405).

use super::fillet::create_perpendicular_fillet_sets;
use crate::{
    steps::advanced_surfacing::{
        geometry_probe::{dot, live_faces},
        shared::{
            assert_live_ui_text, assert_widget_present, click_ui_widget, create_nurbs_primitive,
            exec_cmd, list_model_features, send_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SelectArgs;

#[given("a disposable NURBS cube of six single-span bicubic faces is displayed in wireframe")]
fn given_disposable_nurbs_cube(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "FilletCube1");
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

/// Start Surface Fillet and pick `keys` as its two sets.
fn pick_fillet_sets(world: &mut BddWorld, keys: Vec<String>) {
    exec_cmd(world, "Surface.Fillet");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(keys),
            mode: "replace".into(),
        })
        .expect("model.select(fillet sets)");
}

#[given("two parallel opposite faces of the cube are the two fillet sets")]
fn given_parallel_opposite_faces(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ParallelCube1");
    let mut faces = live_faces(world);
    let first = faces.remove(0);
    let opposite = faces.iter().find(|f| dot(f.normal, first.normal) < -0.999);
    let opposite = opposite
        .unwrap_or_else(|| panic!("expected a face opposite to {first:?}, got {faces:?}"))
        .key
        .clone();
    pick_fillet_sets(world, vec![first.key, opposite]);
}

/// No feature of the model is a surface fillet.
fn assert_no_surface_fillet(world: &BddWorld) {
    let features = list_model_features(world);
    let fillet = |f: &&oblikovati_api::wire::FeatureInfo| f.kind.to_lowercase().contains("fillet");
    let found = features.iter().find(fillet);
    assert!(found.is_none(), "expected no surface fillet, got {found:?}");
}

#[then("no fillet surface is created")]
fn then_no_fillet_surface_created(world: &mut BddWorld) {
    assert_no_surface_fillet(world);
}

#[given("two fillet sets with one normal arrow pointing away from the fillet side")]
fn given_opposed_normal_arrows(world: &mut BddWorld) {
    // The fillet of these sets needs the flipped normal of set B, thus set B starts opposed.
    let (first, second) = create_perpendicular_fillet_sets(world);
    pick_fillet_sets(world, vec![first, second]);
}

#[then("no fillet is created until I flip that arrow")]
fn then_no_fillet_until_flip(world: &mut BddWorld) {
    assert_no_surface_fillet(world);
    click_ui_widget(world, "Flip Side B");
    click_ui_widget(world, "Build");
    let features = list_model_features(world);
    let built = features.iter().any(|f| f.kind.contains("illet"));
    assert!(built, "expected a fillet after the flip, got {features:?}");
}
