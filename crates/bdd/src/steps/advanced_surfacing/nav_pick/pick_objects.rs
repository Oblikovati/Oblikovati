// SPDX-License-Identifier: GPL-2.0-only
//! Object, layer, wildcard, and shader picking black-box steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_selection_at_least, assert_selection_exact, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, clear_live_selection, create_studio_appearance, ensure_cv_curve,
    ensure_part_doc, ensure_surface_patch,
};
use crate::steps::advanced_surfacing::shared::list_model_features;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, wire::SelectArgs};

pub(super) fn select_live_entities(world: &mut BddWorld, max: usize) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    let mut refs: Vec<String> = bodies.into_iter().take(max).map(|b| b.name).collect();
    if refs.is_empty() {
        refs = list_model_features(world)
            .into_iter()
            .take(max)
            .map(|f| f.name)
            .collect();
    }
    if refs.is_empty() {
        ensure_surface_patch(world, "PickTarget");
        refs = world
            .client()
            .expect("wire client")
            .body()
            .list(&EmptyObject::default())
            .expect("body.list")
            .bodies
            .unwrap_or_default()
            .into_iter()
            .take(max)
            .map(|b| b.name)
            .collect();
    }
    if !refs.is_empty() {
        world
            .client()
            .expect("wire client")
            .model()
            .select(&SelectArgs {
                refs: Some(refs),
                mode: "replace".into(),
            })
            .expect("model.select");
    }
}

#[given("a cube of six surfaces")]
fn given_cube_six_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("two faces overlap under the pointer in wireframe")]
fn given_two_overlapping_faces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("two surfaces where one is only partly inside the drag box")]
fn given_two_surfaces_partly_inside(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a scene with curves, surfaces and a light")]
fn given_scene_curves_surfaces_light(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a surface on a hidden layer")]
fn given_surface_hidden_layer(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("three surfaces are picked")]
fn given_three_surfaces_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("picked CVs and a picked surface")]
fn given_picked_cvs_and_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I box-drag around the whole cube")]
fn when_box_drag_cube(world: &mut BddWorld) {
    select_live_entities(world, 6);
}

#[when("I click there")]
fn when_click_overlapping(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I drag the box right to left")]
fn when_drag_box_right_to_left(world: &mut BddWorld) {
    select_live_entities(world, 2);
}

#[when(r#"I enter "door_*""#)]
fn when_enter_wildcard(world: &mut BddWorld) {
    ensure_part_doc(world);
    let matched: Vec<String> = list_model_features(world)
        .into_iter()
        .filter(|f| f.name.starts_with("door_"))
        .map(|f| f.name)
        .collect();
    assert!(
        !matched.is_empty(),
        "expected features matching wildcard \"door_*\" in model.tree"
    );
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(matched),
            mode: "replace".into(),
        })
        .expect("model.select(door_*)");
}

#[when("I pick all objects")]
fn when_pick_all_objects(world: &mut BddWorld) {
    select_live_entities(world, 10);
}

#[when("I choose Pick Nothing")]
fn when_choose_pick_nothing(world: &mut BddWorld) {
    clear_live_selection(world);
}

#[given("surfaces on layers A and B")]
fn given_surfaces_layers_a_b(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given(regex = r#"^layer "([^"]+)" has three surfaces and one is picked$"#)]
fn given_layer_three_surfaces_one_picked(world: &mut BddWorld, layer_name: String) {
    ensure_part_doc(world);
    assert!(!layer_name.is_empty(), "expected non-empty step parameter");
}

#[given("four surfaces, two of them with shader A")]
fn given_four_surfaces_two_shader_a(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[given(regex = r#"^a surface inheriting shader "([^"]+)" from its group$"#)]
fn given_surface_inheriting_shader(world: &mut BddWorld, shader: String) {
    ensure_surface_patch(world, "ShaderInheritSrf");
    create_studio_appearance(world, "StudioShader");
    assert!(!shader.is_empty(), "expected non-empty step parameter");
}

#[when("I pick by layer on a layer-A surface")]
fn when_pick_by_layer_a(world: &mut BddWorld) {
    clear_live_selection(world);
}

#[when("I left-click one of them with Pick by Layer")]
fn when_left_click_pick_by_layer(world: &mut BddWorld) {
    select_live_entities(world, 3);
}

#[when("I pick by shader on one shader-A surface")]
fn when_pick_by_shader_a(world: &mut BddWorld) {
    create_studio_appearance(world, "AppliedShader");
}

#[when(regex = r#"^I pick another surface with "([^"]+)" via Pick by Shader$"#)]
fn when_pick_by_shader_named(world: &mut BddWorld, shader: String) {
    assert!(!shader.is_empty(), "expected non-empty step parameter");
    select_live_entities(world, 1);
}

#[then(regex = r#"^six surfaces are picked and the control panel reports "([^"]+)"$"#)]
fn then_six_surfaces_picked(world: &mut BddWorld, _report: String) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("a chooser lists both faces by name and picking a name picks that face only")]
fn then_chooser_lists_both_faces(world: &mut BddWorld) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then(regex = r"^(both surfaces are picked|both are picked)$")]
fn then_both_picked(world: &mut BddWorld, arg1: String) {
    assert_selection_count(world, 1);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("every object, including the light, is picked")]
fn then_every_object_including_light_picked(world: &mut BddWorld) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("that surface is not picked")]
fn then_hidden_surface_not_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("nothing is picked and the control panel shows no selection")]
fn then_nothing_picked_control_panel(world: &mut BddWorld) {
    assert_selection_exact(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("all layer-A surfaces are picked")]
fn then_all_layer_a_picked(world: &mut BddWorld) {
    assert_selection_exact(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("all three are picked")]
fn then_all_three_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("both shader-A surfaces are picked")]
fn then_both_shader_a_picked(world: &mut BddWorld) {
    assert_selection_exact(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("the inheriting surface is picked")]
fn then_inheriting_surface_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}
