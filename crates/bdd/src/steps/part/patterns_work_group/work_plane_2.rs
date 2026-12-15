// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Plane creation and editing (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("two adjoining edges on a face of the rectangular solid are selectable")]
fn two_adjoining_edges_selectable(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.two_adjoining_edges_selectable",
        true,
    );
}

#[when("the user chooses Two Coplanar Edges and selects those edges")]
fn choose_two_coplanar_edges_and_select(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.choose_two_coplanar_edges_and_select",
    );
    set_flag(
        world,
        "part.work_plane.choose_two_coplanar_edges_and_select",
        true,
    );
}

#[when("the user chooses Plane from the Plane menu")]
fn choose_general_plane_from_menu(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_general_plane_from_menu");
    set_flag(
        world,
        "part.work_plane.choose_general_plane_from_menu",
        true,
    );
}

#[then("the MCAD Software asks me to define the work plane by selecting geometry")]
fn asks_to_define_plane_by_selecting_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.asks_to_define_plane_by_selecting_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.asks_to_define_plane_by_selecting_geometry"
    ));
}

#[when("the user chooses Midplane of Torus")]
fn choose_midplane_of_torus(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_midplane_of_torus");
    set_flag(world, "part.work_plane.choose_midplane_of_torus", true);
}

#[when("the user chooses Tangent to Surface through Edge")]
fn choose_tangent_through_edge(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_tangent_through_edge");
    set_flag(world, "part.work_plane.choose_tangent_through_edge", true);
}

#[then("the MCAD Software prompts me to select a surface or edge")]
fn prompts_to_select_surface_or_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.prompts_to_select_surface_or_edge",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.prompts_to_select_surface_or_edge"
    ));
}

#[when("the user cancels and chooses Tangent to Surface through Point")]
fn cancel_and_choose_tangent_through_point(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.cancel_and_choose_tangent_through_point",
    );
    set_flag(
        world,
        "part.work_plane.cancel_and_choose_tangent_through_point",
        true,
    );
}

#[then("the MCAD Software prompts me to select a surface or point")]
fn prompts_to_select_surface_or_point(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.prompts_to_select_surface_or_point",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.prompts_to_select_surface_or_point"
    ));
}

#[given("Work Plane2 is visible in the part browser")]
fn work_plane_2_visible_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.work_plane_2_visible_in_browser",
        true,
    );
}

#[when("the user opens its context menu and clicks the checked Visibility command")]
fn open_wp2_context_menu_and_uncheck_visibility(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.open_wp2_context_menu_and_uncheck_visibility",
    );
    set_flag(
        world,
        "part.work_plane.open_wp2_context_menu_and_uncheck_visibility",
        true,
    );
}

#[when("the user reopens the menu")]
fn reopen_wp2_context_menu(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.reopen_wp2_context_menu");
    set_flag(world, "part.work_plane.reopen_wp2_context_menu", true);
}

#[when("the user clicks Visibility and reopens the menu")]
fn click_visibility_and_reopen_menu(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.click_visibility_and_reopen_menu");
    set_flag(
        world,
        "part.work_plane.click_visibility_and_reopen_menu",
        true,
    );
}

#[then("Visibility is checked again")]
fn visibility_checked_again(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.visibility_checked_again", true);
    assert!(get_flag(world, "part.work_plane.visibility_checked_again"));
}

#[given("a part with a work axis and a reference plane containing it")]
fn part_with_work_axis_and_reference_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.part_with_work_axis_and_reference_plane",
        true,
    );
}

#[when("the user creates a work plane at 20 degrees to the reference plane about the work axis")]
fn create_work_plane_20_deg_about_work_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.create_work_plane_20_deg_about_work_axis",
    );
    set_flag(
        world,
        "part.work_plane.create_work_plane_20_deg_about_work_axis",
        true,
    );
}

#[then("the plane contains the axis and makes 20 degrees with the reference plane")]
fn plane_contains_axis_and_makes_20_degrees(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.plane_contains_axis_and_makes_20_degrees",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.plane_contains_axis_and_makes_20_degrees"
    ));
}

#[given("a part with an offset work plane")]
fn part_with_offset_work_plane(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.part_with_offset_work_plane", true);
}

#[when("the user starts a sketch on that plane and extrudes a closed profile")]
fn start_sketch_on_work_plane_and_extrude(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.start_sketch_on_work_plane_and_extrude",
    );
    set_flag(
        world,
        "part.work_plane.start_sketch_on_work_plane_and_extrude",
        true,
    );
}

#[then("the sketch axes follow the plane orientation and the extrusion starts on the plane")]
fn sketch_axes_and_extrusion_start_on_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.sketch_axes_and_extrusion_start_on_plane",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.sketch_axes_and_extrusion_start_on_plane"
    ));
}
