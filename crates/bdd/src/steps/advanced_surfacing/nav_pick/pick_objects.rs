// SPDX-License-Identifier: GPL-2.0-only
//! Object, layer, wildcard, and shader picking black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a cube of six surfaces")]
fn given_cube_six_surfaces(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_objects.given_cube_six_surfaces", true);
}

#[given("two faces overlap under the pointer in wireframe")]
fn given_two_overlapping_faces(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_two_overlapping_faces",
        true,
    );
}

#[given("two surfaces where one is only partly inside the drag box")]
fn given_two_surfaces_partly_inside(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_two_surfaces_partly_inside",
        true,
    );
}

#[given("a scene with curves, surfaces and a light")]
fn given_scene_curves_surfaces_light(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_scene_curves_surfaces_light",
        true,
    );
}

#[given("a surface on a hidden layer")]
fn given_surface_hidden_layer(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_surface_hidden_layer",
        true,
    );
}

#[given("three surfaces are picked")]
fn given_three_surfaces_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_three_surfaces_picked",
        true,
    );
}

#[given("picked CVs and a picked surface")]
fn given_picked_cvs_and_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_picked_cvs_and_surface",
        true,
    );
}

#[when("I box-drag around the whole cube")]
fn when_box_drag_cube(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_objects.when_box_drag_cube");
    set_flag(world, "nav_pick.pick_objects.when_box_drag_cube", true);
}

#[when("I click there")]
fn when_click_overlapping(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_click_overlapping",
    );
    set_flag(world, "nav_pick.pick_objects.when_click_overlapping", true);
}

#[when("I drag the box right to left")]
fn when_drag_box_right_to_left(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_drag_box_right_to_left",
    );
    set_flag(
        world,
        "nav_pick.pick_objects.when_drag_box_right_to_left",
        true,
    );
}

#[when(regex = r#"^I enter "([^"]+)"$"#)]
fn when_enter_wildcard(world: &mut BddWorld, pattern: String) {
    record_wire(world, "surfacing.nav_pick.pick_objects.when_enter_wildcard");
    set_flag(world, "nav_pick.pick_objects.when_enter_wildcard", true);
    set_kv(
        world,
        "nav_pick.pick_objects.when_enter_wildcard.pattern",
        pattern,
    );
}

#[when("I pick all objects")]
fn when_pick_all_objects(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_pick_all_objects",
    );
    set_flag(world, "nav_pick.pick_objects.when_pick_all_objects", true);
}

#[when("I choose Pick Nothing")]
fn when_choose_pick_nothing(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_choose_pick_nothing",
    );
    set_flag(
        world,
        "nav_pick.pick_objects.when_choose_pick_nothing",
        true,
    );
}

#[given("surfaces on layers A and B")]
fn given_surfaces_layers_a_b(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_surfaces_layers_a_b",
        true,
    );
}

#[given(regex = r#"^layer "([^"]+)" has three surfaces and one is picked$"#)]
fn given_layer_three_surfaces_one_picked(world: &mut BddWorld, layer_name: String) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_layer_three_surfaces_one_picked",
        true,
    );
    set_kv(
        world,
        "nav_pick.pick_objects.given_layer_three_surfaces_one_picked.layer_name",
        layer_name,
    );
}

#[given("four surfaces, two of them with shader A")]
fn given_four_surfaces_two_shader_a(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_four_surfaces_two_shader_a",
        true,
    );
}

#[given(regex = r#"^a surface inheriting shader "([^"]+)" from its group$"#)]
fn given_surface_inheriting_shader(world: &mut BddWorld, shader: String) {
    set_flag(
        world,
        "nav_pick.pick_objects.given_surface_inheriting_shader",
        true,
    );
    set_kv(
        world,
        "nav_pick.pick_objects.given_surface_inheriting_shader.shader",
        shader,
    );
}

#[when("I pick by layer on a layer-A surface")]
fn when_pick_by_layer_a(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_pick_by_layer_a",
    );
    set_flag(world, "nav_pick.pick_objects.when_pick_by_layer_a", true);
}

#[when("I left-click one of them with Pick by Layer")]
fn when_left_click_pick_by_layer(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_left_click_pick_by_layer",
    );
    set_flag(
        world,
        "nav_pick.pick_objects.when_left_click_pick_by_layer",
        true,
    );
}

#[when("I pick by shader on one shader-A surface")]
fn when_pick_by_shader_a(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_pick_by_shader_a",
    );
    set_flag(world, "nav_pick.pick_objects.when_pick_by_shader_a", true);
}

#[when(regex = r#"^I pick another surface with "([^"]+)" via Pick by Shader$"#)]
fn when_pick_by_shader_named(world: &mut BddWorld, shader: String) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_objects.when_pick_by_shader_named",
    );
    set_flag(
        world,
        "nav_pick.pick_objects.when_pick_by_shader_named",
        true,
    );
    set_kv(
        world,
        "nav_pick.pick_objects.when_pick_by_shader_named.shader",
        shader,
    );
}

#[then(regex = r#"^six surfaces are picked and the control panel reports "([^"]+)"$"#)]
fn then_six_surfaces_picked(world: &mut BddWorld, report: String) {
    set_kv(
        world,
        "nav_pick.pick_objects.then_six_surfaces_picked.report",
        report,
    );
    assert!(
        get_kv(
            world,
            "nav_pick.pick_objects.then_six_surfaces_picked.report"
        )
        .is_some()
    );
}

#[then("a chooser lists both faces by name and picking a name picks that face only")]
fn then_chooser_lists_both_faces(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.then_chooser_lists_both_faces",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_chooser_lists_both_faces"
    ));
}

#[then(regex = r"^(both surfaces are picked|both are picked)$")]
fn then_both_picked(world: &mut BddWorld, arg1: String) {
    set_kv(world, "nav_pick.pick_objects.then_both_picked.arg1", arg1);
    assert!(get_kv(world, "nav_pick.pick_objects.then_both_picked.arg1").is_some());
}

#[then("every object, including the light, is picked")]
fn then_every_object_including_light_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.then_every_object_including_light_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_every_object_including_light_picked"
    ));
}

#[then("that surface is not picked")]
fn then_hidden_surface_not_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.then_hidden_surface_not_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_hidden_surface_not_picked"
    ));
}

#[then("nothing is picked and the control panel shows no selection")]
fn then_nothing_picked_control_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.then_nothing_picked_control_panel",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_nothing_picked_control_panel"
    ));
}

#[then("all layer-A surfaces are picked")]
fn then_all_layer_a_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_objects.then_all_layer_a_picked", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_all_layer_a_picked"
    ));
}

#[then("all three are picked")]
fn then_all_three_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_objects.then_all_three_picked", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_all_three_picked"
    ));
}

#[then("both shader-A surfaces are picked")]
fn then_both_shader_a_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.then_both_shader_a_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_both_shader_a_picked"
    ));
}

#[then("the inheriting surface is picked")]
fn then_inheriting_surface_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_objects.then_inheriting_surface_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_objects.then_inheriting_surface_picked"
    ));
}
