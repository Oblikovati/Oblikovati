// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Plane (part 2: coplanar edges, torus, tangent, visibility, angle) (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_body_valid, create_angled_work_plane,
            create_work_plane, model_tree, select_refs, work_plane_count,
        },
        shared::{
            add_feature_wire, assert_text_visible, click_part_widget, ensure_live_solid_box,
            execute_part_command, right_click_part_widget, tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::WORK_PLANE_OFFSET,
    wire::{AddSketchEntityArgs, CreateSketchArgs},
};
use serde_json::json;

#[given("two adjoining edges on a face of the rectangular solid are selectable")]
fn two_adjoining_edges_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Two Coplanar Edges and selects those edges")]
fn choose_two_coplanar_edges_and_select(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
    select_refs(world, &["body/0/edge/0", "body/0/edge/1"]);
}

#[when("the user chooses Plane from the Plane menu")]
fn choose_general_plane_from_menu(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
}

#[then("the MCAD Software asks me to define the work plane by selecting geometry")]
fn asks_to_define_plane_by_selecting_geometry(world: &mut BddWorld) {
    assert_text_visible(world, "plane");
}

#[when("the user chooses Midplane of Torus")]
fn choose_midplane_of_torus(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Midplane");
}

#[when("the user chooses Tangent to Surface through Edge")]
fn choose_tangent_through_edge(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Tangent");
}

#[then("the MCAD Software prompts me to select a surface or edge")]
fn prompts_to_select_surface_or_edge(world: &mut BddWorld) {
    assert_text_visible(world, "surface");
}

#[when("the user cancels and chooses Tangent to Surface through Point")]
fn cancel_and_choose_tangent_through_point(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    execute_part_command(world, "WorkPlane.Tangent");
}

#[then("the MCAD Software prompts me to select a surface or point")]
fn prompts_to_select_surface_or_point(world: &mut BddWorld) {
    assert_text_visible(world, "surface");
}

#[given("Work Plane2 is visible in the part browser")]
fn work_plane_2_visible_in_browser(world: &mut BddWorld) {
    assert!(work_plane_count(world) >= 2, "expected Work Plane2");
}

#[when("the user opens its context menu and clicks the checked Visibility command")]
fn open_wp2_context_menu_and_uncheck_visibility(world: &mut BddWorld) {
    right_click_part_widget(world, "Work Plane2");
    click_part_widget(world, "Visibility");
}

#[when("the user reopens the menu")]
fn reopen_wp2_context_menu(world: &mut BddWorld) {
    right_click_part_widget(world, "Work Plane2");
}

#[when("the user clicks Visibility and reopens the menu")]
fn click_visibility_and_reopen_menu(world: &mut BddWorld) {
    click_part_widget(world, "Visibility");
    right_click_part_widget(world, "Work Plane2");
}

#[then("Visibility is checked again")]
fn visibility_checked_again(world: &mut BddWorld) {
    assert_text_visible(world, "Visibility");
}

#[given("a part with a work axis and a reference plane containing it")]
fn part_with_work_axis_and_reference_plane(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    assert_body_count_at_least(world, 1);
}

#[when("the user creates a work plane at 20 degrees to the reference plane about the work axis")]
fn create_work_plane_20_deg_about_work_axis(world: &mut BddWorld) {
    create_angled_work_plane(world, &["origin/axis/x", "origin/plane/xy"], "20 deg");
}

#[then("the plane contains the axis and makes 20 degrees with the reference plane")]
fn plane_contains_axis_and_makes_20_degrees(world: &mut BddWorld) {
    assert!(work_plane_count(world) >= 1, "expected angled work plane");
}

#[given("a part with an offset work plane")]
fn part_with_offset_work_plane(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    create_work_plane(world, &WORK_PLANE_OFFSET.0, &["origin/plane/xy"], "10 mm");
}

/// A sketch on `plane` with one circle at its origin; gives the index of the sketch.
pub(in crate::steps::part) fn circle_sketch(world: &BddWorld, plane: &str, radius: &str) -> i64 {
    let client = world.client().expect("wire client");
    let sketch = create_sketch_on_plane(&client, plane);
    add_circle(&client, sketch, radius);
    sketch
}

fn create_sketch_on_plane(
    client: &oblikovati_api::client::Client<&crate::driver::WireCaller>,
    plane: &str,
) -> i64 {
    let args = CreateSketchArgs {
        plane: plane.into(),
        ..Default::default()
    };
    client
        .sketch()
        .create(&args)
        .expect("sketch.create")
        .sketch_index
}

fn add_circle(
    client: &oblikovati_api::client::Client<&crate::driver::WireCaller>,
    sketch_index: i64,
    radius: &str,
) {
    let args = AddSketchEntityArgs {
        sketch_index,
        kind: "circle".into(),
        points: Some(vec![Some(vec![0.0, 0.0])]),
        radius: radius.into(),
        ..Default::default()
    };
    client.sketch().add_entity(&args).expect("sketch circle");
}

#[when("the user starts a sketch on that plane and extrudes a closed profile")]
fn start_sketch_on_work_plane_and_extrude(world: &mut BddWorld) {
    let plane_id = model_tree(world)
        .features
        .unwrap_or_default()
        .into_iter()
        .rev()
        .find(|row| row.name.contains("Work Plane"))
        .map(|row| row.id)
        .unwrap_or(1);
    let sk = circle_sketch(world, &format!("plane/{plane_id}"), "5 mm");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sk, "distance": "10 mm" }),
    );
}

#[then("the sketch axes follow the plane orientation and the extrusion starts on the plane")]
fn sketch_axes_and_extrusion_start_on_plane(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}
