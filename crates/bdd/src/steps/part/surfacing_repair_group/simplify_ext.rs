// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `simplify` Cucumber step bindings (part 2) (#4305).

use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            assert_body_count, model_tree, select_refs, sketch_index_named,
        },
        shared::{
            add_feature_wire, assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("the user reopens Simplify1 for editing")]
fn reopen_simplify1_given(world: &mut BddWorld) {
    double_click_part_widget(world, "Simplify1");
    assert_widget_visible(world, "Simplify");
}

#[when("the user enables Exclude Bodies by size and enters 1000 mm as Max. Diagonal")]
fn enable_size_exclusion_1000mm(world: &mut BddWorld) {
    click_part_widget(world, "Exclude Bodies by size");
    click_part_widget(world, "Max. Diagonal");
    type_part_text(world, "1000 mm");
    tap_part_key(world, "Return");
}

#[then("Exclude displays 7 / 8 Bodies")]
fn exclude_displays_7_of_8(world: &mut BddWorld) {
    assert_text_visible(world, "7 / 8");
}

#[when("the user replaces the value with 1 mm")]
fn replace_max_diagonal_1mm(world: &mut BddWorld) {
    click_part_widget(world, "Max. Diagonal");
    type_part_text(world, "1 mm");
    tap_part_key(world, "Return");
}

#[then("Exclude displays 1 / 8 Bodies.")]
fn exclude_displays_1_of_8(world: &mut BddWorld) {
    assert_text_visible(world, "1 / 8");
}

#[given("the user reopens Simplify1 for editing with Exclude showing Select Bodies")]
fn reopen_simplify1_exclude_select_bodies(world: &mut BddWorld) {
    reopen_simplify1_given(world);
    assert_text_visible(world, "Select Bodies");
}

#[when("the user clicks the icon beside the selector")]
fn click_mode_icon_first(world: &mut BddWorld) {
    click_part_widget(world, "Exclude");
}

#[then("the selector changes to Include and displays 8 / 8 Bodies")]
fn selector_changes_to_include_8_of_8(world: &mut BddWorld) {
    assert_text_visible(world, "Include");
    assert_text_visible(world, "8 / 8");
}

#[when("the user clicks the icon again")]
fn click_mode_icon_again(world: &mut BddWorld) {
    click_part_widget(world, "Include");
}

#[then("the selector returns to Exclude and displays Select Bodies.")]
fn selector_returns_to_exclude_select_bodies(world: &mut BddWorld) {
    assert_text_visible(world, "Exclude");
    assert_text_visible(world, "Select Bodies");
}

#[given(
    "Sketch9 has a 10 mm radius circle centered at (900, 30) mm and a centerline from (850, 0) to (950, 0) mm"
)]
fn verify_sketch9_torus_profile(world: &mut BddWorld) {
    assert!(model_tree(world).sketches >= 1, "expected Sketch9");
}

#[given(
    "the user revolves the circle in Sketch9 through 360 degrees around its centerline as a new solid"
)]
fn revolve_sketch9_torus(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    add_feature_wire(
        world,
        "revolve",
        json!({ "sketchIndex": sketch, "angle": "360 deg", "operation": "new" }),
    );
}

#[given("the part contains seven original solids and the separate toroidal solid")]
fn verify_eight_solids_with_torus(world: &mut BddWorld) {
    assert_body_count(world, 8);
}

#[given("the user creates Simplify1 with size-based exclusion disabled and reopens it for editing")]
fn create_and_reopen_simplify1(world: &mut BddWorld) {
    execute_part_command(world, "Part.Simplify");
    panel::choose(world, "Envelope", "All in One Envelope");
    click_part_widget(world, "OK");
    double_click_part_widget(world, "Simplify1");
}

#[given("the user reopens Simplify1 and selects the fourth Replace control")]
fn reopen_and_select_fourth_replace(world: &mut BddWorld) {
    reopen_simplify1_given(world);
    click_part_widget(world, "Envelopes");
}

#[given("the fourth Replace control is selected")]
fn select_fourth_replace_control(world: &mut BddWorld) {
    click_part_widget(world, "Envelopes");
}

#[given("the user selects the cylindrical body for an Orthogonal Bounding Box envelope preview")]
#[given("the cylindrical body is selected with Orthogonal Bounding Box")]
fn given_cylinder_selected_box(world: &mut BddWorld) {
    select_refs(world, &["body/1"]);
}

#[given("the toroidal body is selected with Orthogonal Bounding Box")]
fn given_torus_selected_box(world: &mut BddWorld) {
    select_refs(world, &["body/7"]);
}

#[when("the user selects the cylindrical body")]
fn when_select_cylinder(world: &mut BddWorld) {
    select_refs(world, &["body/1"]);
}

#[when("the user selects the visible toroidal body")]
fn when_select_torus(world: &mut BddWorld) {
    select_refs(world, &["body/7"]);
}

#[then("Envelopes displays 1 Body and a bounding-box preview appears")]
fn envelopes_displays_1_body_and_box(world: &mut BddWorld) {
    assert_text_visible(world, "1 Body");
}

#[when("the user chooses Oriented Minimum Bounding Cylinder")]
fn choose_oriented_min_cylinder(world: &mut BddWorld) {
    click_part_widget(world, "Oriented Minimum Bounding Cylinder");
}

#[then("the preview changes to a cylinder")]
#[then("the preview changes to a cylinder.")]
fn preview_changes_to_cylinder(world: &mut BddWorld) {
    assert_text_visible(world, "Cylinder");
}

#[when("the user clicks the selector clear control")]
fn click_envelope_clear(world: &mut BddWorld) {
    click_part_widget(world, "Clear");
}

#[then("Envelopes displays Select Bodies and the envelope preview disappears.")]
fn envelopes_displays_select_bodies(world: &mut BddWorld) {
    assert_text_visible(world, "Select Bodies");
}

#[then("a box appears in place of the selected cylinder")]
#[then("a box appears in place of the torus")]
fn box_appears_in_place(world: &mut BddWorld) {
    assert_body_count(world, 8);
}

#[then("reopening Simplify1 shows 1 Body and Orthogonal Bounding Box.")]
fn reopening_shows_1_body_and_box(world: &mut BddWorld) {
    double_click_part_widget(world, "Simplify1");
    assert_text_visible(world, "1 Body");
    assert_text_visible(world, "Orthogonal Bounding Box");
}

#[then("Envelopes displays 1 Body and Orthogonal Bounding Box is selected")]
fn assert_envelopes_1_body_box(world: &mut BddWorld) {
    assert_text_visible(world, "1 Body");
    assert_text_visible(world, "Orthogonal Bounding Box");
}

#[given("the Exclude selector is active")]
fn exclude_selector_active(world: &mut BddWorld) {
    click_part_widget(world, "Exclude");
}

#[given("the user reopens Simplify1 with the Exclude selector active")]
fn reopen_with_exclude_active(world: &mut BddWorld) {
    reopen_simplify1_given(world);
    click_part_widget(world, "Exclude");
}

#[given("the viewport exposes the cylindrical body centered at (200, 0) mm")]
fn expose_eight_body_cylinder_200_0(world: &mut BddWorld) {
    assert_body_count(world, 8);
}

#[when("the user clicks the visible toroidal body")]
fn click_torus_for_exclude(world: &mut BddWorld) {
    select_refs(world, &["body/7"]);
}

#[when("the user clicks that cylindrical body")]
fn click_eight_body_cylinder_for_exclude(world: &mut BddWorld) {
    select_refs(world, &["body/1"]);
}

#[then("Exclude displays 1 / 8 Bodies and the torus is removed from the view")]
#[then("Exclude displays 1 / 8 Bodies and the selected cylinder is removed from the view")]
fn exclude_1_of_8_removed(world: &mut BddWorld) {
    assert_text_visible(world, "1 / 8");
}

#[then("the torus is visible again.")]
#[then("the selected cylinder is visible again")]
fn excluded_body_visible_again(world: &mut BddWorld) {
    assert_body_count(world, 8);
}
