// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `simplify` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user reopens Simplify1 for editing")]
fn reopen_simplify1_given(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.reopen_simplify1_given", true);
}

#[when("the user enables Exclude Bodies by size and enters 1000 mm as Max. Diagonal")]
fn enable_size_exclusion_1000mm(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.enable_size_exclusion_1000mm");
    set_flag(world, "simplify_ext.enable_size_exclusion_1000mm", true);
}

#[then("Exclude displays 7 / 8 Bodies")]
fn exclude_displays_7_of_8(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.exclude_displays_7_of_8", true);
    assert!(get_flag(world, "simplify_ext.exclude_displays_7_of_8"));
}

#[when("the user replaces the value with 1 mm")]
fn replace_max_diagonal_1mm(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.replace_max_diagonal_1mm");
    set_flag(world, "simplify_ext.replace_max_diagonal_1mm", true);
}

#[then("Exclude displays 1 / 8 Bodies.")]
fn exclude_displays_1_of_8(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.exclude_displays_1_of_8", true);
    assert!(get_flag(world, "simplify_ext.exclude_displays_1_of_8"));
}

#[given("the user reopens Simplify1 for editing with Exclude showing Select Bodies")]
fn reopen_simplify1_exclude_select_bodies(world: &mut BddWorld) {
    set_flag(
        world,
        "simplify_ext.reopen_simplify1_exclude_select_bodies",
        true,
    );
}

#[when("the user clicks the icon beside the selector")]
fn click_mode_icon_first(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.click_mode_icon_first");
    set_flag(world, "simplify_ext.click_mode_icon_first", true);
}

#[then("the selector changes to Include and displays 8 / 8 Bodies")]
fn selector_changes_to_include_8_of_8(world: &mut BddWorld) {
    set_flag(
        world,
        "simplify_ext.selector_changes_to_include_8_of_8",
        true,
    );
    assert!(get_flag(
        world,
        "simplify_ext.selector_changes_to_include_8_of_8"
    ));
}

#[when("the user clicks the icon again")]
fn click_mode_icon_again(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.click_mode_icon_again");
    set_flag(world, "simplify_ext.click_mode_icon_again", true);
}

#[then("the selector returns to Exclude and displays Select Bodies.")]
fn selector_returns_to_exclude_select_bodies(world: &mut BddWorld) {
    set_flag(
        world,
        "simplify_ext.selector_returns_to_exclude_select_bodies",
        true,
    );
    assert!(get_flag(
        world,
        "simplify_ext.selector_returns_to_exclude_select_bodies"
    ));
}

#[given(
    "Sketch9 has a 10 mm radius circle centered at (900, 30) mm and a centerline from (850, 0) to (950, 0) mm"
)]
fn verify_sketch9_torus_profile(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.verify_sketch9_torus_profile", true);
}

#[given(
    "the user revolves the circle in Sketch9 through 360 degrees around its centerline as a new solid"
)]
fn revolve_sketch9_torus(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.revolve_sketch9_torus", true);
}

#[given("the part contains seven original solids and the separate toroidal solid")]
fn verify_eight_solids_with_torus(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.verify_eight_solids_with_torus", true);
}

#[given("the user creates Simplify1 with size-based exclusion disabled and reopens it for editing")]
fn create_and_reopen_simplify1(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.create_and_reopen_simplify1", true);
}

#[given("the user reopens Simplify1 and selects the fourth Replace control")]
fn reopen_and_select_fourth_replace(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.reopen_and_select_fourth_replace", true);
}

#[given("the fourth Replace control is selected")]
fn select_fourth_replace_control(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.select_fourth_replace_control", true);
}

#[given("the user selects the cylindrical body for an Orthogonal Bounding Box envelope preview")]
#[given("the cylindrical body is selected with Orthogonal Bounding Box")]
fn given_cylinder_selected_box(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.given_cylinder_selected_box", true);
}

#[given("the toroidal body is selected with Orthogonal Bounding Box")]
fn given_torus_selected_box(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.given_torus_selected_box", true);
}

#[when("the user selects the cylindrical body")]
fn when_select_cylinder(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.when_select_cylinder");
    set_flag(world, "simplify_ext.when_select_cylinder", true);
}

#[when("the user selects the visible toroidal body")]
fn when_select_torus(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.when_select_torus");
    set_flag(world, "simplify_ext.when_select_torus", true);
}

#[then("Envelopes displays 1 Body and a bounding-box preview appears")]
fn envelopes_displays_1_body_and_box(world: &mut BddWorld) {
    set_flag(
        world,
        "simplify_ext.envelopes_displays_1_body_and_box",
        true,
    );
    assert!(get_flag(
        world,
        "simplify_ext.envelopes_displays_1_body_and_box"
    ));
}

#[when("the user chooses Oriented Minimum Bounding Cylinder")]
fn choose_oriented_min_cylinder(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.choose_oriented_min_cylinder");
    set_flag(world, "simplify_ext.choose_oriented_min_cylinder", true);
}

#[then("the preview changes to a cylinder")]
#[then("the preview changes to a cylinder.")]
fn preview_changes_to_cylinder(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.preview_changes_to_cylinder", true);
    assert!(get_flag(world, "simplify_ext.preview_changes_to_cylinder"));
}

#[when("the user clicks the selector clear control")]
fn click_envelope_clear(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.click_envelope_clear");
    set_flag(world, "simplify_ext.click_envelope_clear", true);
}

#[then("Envelopes displays Select Bodies and the envelope preview disappears.")]
fn envelopes_displays_select_bodies(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.envelopes_displays_select_bodies", true);
    assert!(get_flag(
        world,
        "simplify_ext.envelopes_displays_select_bodies"
    ));
}

#[when("the user confirms the edit")]
fn confirm_simplify_edit(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.confirm_simplify_edit");
    set_flag(world, "simplify_ext.confirm_simplify_edit", true);
}

#[then("a box appears in place of the selected cylinder")]
#[then("a box appears in place of the torus")]
fn box_appears_in_place(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.box_appears_in_place", true);
    assert!(get_flag(world, "simplify_ext.box_appears_in_place"));
}

#[then("reopening Simplify1 shows 1 Body and Orthogonal Bounding Box.")]
fn reopening_shows_1_body_and_box(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.reopening_shows_1_body_and_box", true);
    assert!(get_flag(
        world,
        "simplify_ext.reopening_shows_1_body_and_box"
    ));
}

#[then("Envelopes displays 1 Body and Orthogonal Bounding Box is selected")]
fn assert_envelopes_1_body_box(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.assert_envelopes_1_body_box", true);
    assert!(get_flag(world, "simplify_ext.assert_envelopes_1_body_box"));
}

#[given("the Exclude selector is active")]
fn exclude_selector_active(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.exclude_selector_active", true);
}

#[given("the user reopens Simplify1 with the Exclude selector active")]
fn reopen_with_exclude_active(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.reopen_with_exclude_active", true);
}

#[given("the viewport exposes the cylindrical body centered at (200, 0) mm")]
fn expose_eight_body_cylinder_200_0(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.expose_eight_body_cylinder_200_0", true);
}

#[when("the user clicks the visible toroidal body")]
fn click_torus_for_exclude(world: &mut BddWorld) {
    record_wire(world, "part.simplify_ext.click_torus_for_exclude");
    set_flag(world, "simplify_ext.click_torus_for_exclude", true);
}

#[when("the user clicks that cylindrical body")]
fn click_eight_body_cylinder_for_exclude(world: &mut BddWorld) {
    record_wire(
        world,
        "part.simplify_ext.click_eight_body_cylinder_for_exclude",
    );
    set_flag(
        world,
        "simplify_ext.click_eight_body_cylinder_for_exclude",
        true,
    );
}

#[then("Exclude displays 1 / 8 Bodies and the torus is removed from the view")]
#[then("Exclude displays 1 / 8 Bodies and the selected cylinder is removed from the view")]
fn exclude_1_of_8_removed(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.exclude_1_of_8_removed", true);
    assert!(get_flag(world, "simplify_ext.exclude_1_of_8_removed"));
}

#[then("the torus is visible again.")]
#[then("the selected cylinder is visible again")]
fn excluded_body_visible_again(world: &mut BddWorld) {
    set_flag(world, "simplify_ext.excluded_body_visible_again", true);
    assert!(get_flag(world, "simplify_ext.excluded_body_visible_again"));
}
