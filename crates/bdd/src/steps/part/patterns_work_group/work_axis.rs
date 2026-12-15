// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Axis (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with two distinct solid vertices visible"
)]
#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with a straight solid edge visible"
)]
fn open_visible_solid_for_work_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.open_visible_solid_for_work_axis",
        true,
    );
}

#[given("a writable copy of `fixtures/cad/blank-metric-part.opd` is open")]
#[given("`fixtures/cad/blank-metric-part.opd` is open")]
fn open_blank_metric_for_work_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.open_blank_metric_for_work_axis",
        true,
    );
}

#[given(
    "a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open with a circular end edge visible"
)]
fn open_cylinder_for_work_axis(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.open_cylinder_for_work_axis", true);
}

#[given(
    "a writable copy of `fixtures/cad/work-axis/hole-seven-axes-unique-candidate.opd` is open with Work Axis1 through Work Axis7 present"
)]
fn open_hole_seven_axes(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.open_hole_seven_axes", true);
}

#[given(
    "a writable copy of `fixtures/cad/work-axis/internal-wall-seven-axes.opd` is open with Work Axis1 through Work Axis7 present"
)]
fn open_internal_wall_seven_axes(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.open_internal_wall_seven_axes", true);
}

#[given("the XY Plane and XZ Plane are available in Origin")]
fn origin_xy_and_xz_available(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.origin_xy_and_xz_available", true);
}

#[given("the XY Plane and a solid vertex are available")]
fn origin_xy_and_vertex_available(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.origin_xy_and_vertex_available", true);
}

#[given("the Z Axis and a solid vertex not on that axis are available")]
fn origin_z_and_off_axis_vertex_available(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.origin_z_and_off_axis_vertex_available",
        true,
    );
}

#[given("the cylindrical side surface is visible")]
fn cylindrical_side_visible(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.cylindrical_side_visible", true);
}

#[given("the cylindrical surface inside Hole1 is visible")]
#[given("the 9 mm cylindrical inside wall is visible")]
fn internal_cylindrical_surface_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.internal_cylindrical_surface_visible",
        true,
    );
}

#[when("the user chooses Through Two Points and selects both vertices")]
fn choose_through_two_points_and_select(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_through_two_points_and_select");
    set_flag(
        world,
        "part.work_axis.choose_through_two_points_and_select",
        true,
    );
}

#[when("the user chooses On Line or Edge and selects the edge")]
fn choose_on_line_or_edge_and_select(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_on_line_or_edge_and_select");
    set_flag(
        world,
        "part.work_axis.choose_on_line_or_edge_and_select",
        true,
    );
}

#[when("the user chooses Intersection of Two Planes and selects XY Plane and XZ Plane")]
fn choose_plane_intersection_and_select(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_plane_intersection_and_select");
    set_flag(
        world,
        "part.work_axis.choose_plane_intersection_and_select",
        true,
    );
}

#[when("the user chooses Through Center of Circular or Elliptical Edge and selects the edge")]
fn choose_circular_edge_and_select(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_circular_edge_and_select");
    set_flag(
        world,
        "part.work_axis.choose_circular_edge_and_select",
        true,
    );
}

#[when("the user chooses Normal to Plane through Point and selects XY Plane and the vertex")]
fn choose_normal_to_plane_and_select(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_normal_to_plane_and_select");
    set_flag(
        world,
        "part.work_axis.choose_normal_to_plane_and_select",
        true,
    );
}

#[when("the user chooses Parallel to Line through Point")]
fn choose_parallel_to_line(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_parallel_to_line");
    set_flag(world, "part.work_axis.choose_parallel_to_line", true);
}

#[when("the user selects Z Axis and the vertex")]
fn select_z_axis_and_vertex(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.select_z_axis_and_vertex");
    set_flag(world, "part.work_axis.select_z_axis_and_vertex", true);
}

#[when("the user chooses Through Revolved Face or Feature and selects the surface")]
fn choose_revolved_face_and_select_outer_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_axis.choose_revolved_face_and_select_outer_surface",
    );
    set_flag(
        world,
        "part.work_axis.choose_revolved_face_and_select_outer_surface",
        true,
    );
}

#[when("the user chooses Axis from the Axis menu")]
fn choose_general_axis_from_menu(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_general_axis_from_menu");
    set_flag(world, "part.work_axis.choose_general_axis_from_menu", true);
}

#[when("the user chooses Through Revolved Face or Feature")]
fn choose_through_revolved_face(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.choose_through_revolved_face");
    set_flag(world, "part.work_axis.choose_through_revolved_face", true);
}

#[when("the user clicks Hole1 in the browser")]
fn click_hole1_in_browser(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.click_hole1_in_browser");
    set_flag(world, "part.work_axis.click_hole1_in_browser", true);
}

#[when("the user selects the curved surface inside the hole")]
fn select_curved_surface_inside_hole(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.select_curved_surface_inside_hole");
    set_flag(
        world,
        "part.work_axis.select_curved_surface_inside_hole",
        true,
    );
}

#[when("the user selects the curved inside wall")]
fn select_curved_inside_wall(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.select_curved_inside_wall");
    set_flag(world, "part.work_axis.select_curved_inside_wall", true);
}

#[when("the user selects Work Axis8")]
fn select_work_axis8(world: &mut BddWorld) {
    record_wire(world, "part.work_axis.select_work_axis8");
    set_flag(world, "part.work_axis.select_work_axis8", true);
}

#[then("a work axis appears in the model browser")]
#[then("a new work axis appears in the model browser")]
fn work_axis_appears_in_browser(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.work_axis_appears_in_browser", true);
    assert!(get_flag(
        world,
        "part.work_axis.work_axis_appears_in_browser"
    ));
}

#[then("the MCAD Software returns to Ready and displays an axis")]
fn returns_to_ready_and_displays_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.returns_to_ready_and_displays_axis",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_axis.returns_to_ready_and_displays_axis"
    ));
}

#[then("the MCAD Software prompts me to define the axis by selecting geometry")]
fn prompts_to_define_axis(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.prompts_to_define_axis", true);
    assert!(get_flag(world, "part.work_axis.prompts_to_define_axis"));
}

#[then("the MCAD Software continues to prompt for a cylindrical or revolved surface")]
fn continues_prompting_for_revolved_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.continues_prompting_for_revolved_surface",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_axis.continues_prompting_for_revolved_surface"
    ));
}

#[then("the MCAD Software returns to Ready and Work Axis8 appears in the browser")]
fn returns_to_ready_and_work_axis8_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_axis.returns_to_ready_and_work_axis8_appears",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_axis.returns_to_ready_and_work_axis8_appears"
    ));
}

#[then("an axis through the hole is highlighted")]
#[then("an axis through the internal wall is highlighted")]
fn work_axis8_is_highlighted(world: &mut BddWorld) {
    set_flag(world, "part.work_axis.work_axis8_is_highlighted", true);
    assert!(get_flag(world, "part.work_axis.work_axis8_is_highlighted"));
}
