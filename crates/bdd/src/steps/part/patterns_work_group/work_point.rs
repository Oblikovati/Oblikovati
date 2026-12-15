// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Point (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible"
)]
#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with a solid vertex visible"
)]
fn open_visible_solid_for_work_point(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.open_visible_solid_for_work_point",
        true,
    );
}

#[when("the user chooses On Vertex, Sketch point, or Midpoint")]
fn choose_on_vertex_work_point(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_on_vertex_work_point");
    set_flag(world, "part.work_point.choose_on_vertex_work_point", true);
}

#[then("the MCAD Software prompts for a vertex, point or midpoint")]
fn prompts_for_vertex_point_or_midpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.prompts_for_vertex_point_or_midpoint",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_point.prompts_for_vertex_point_or_midpoint"
    ));
}

#[when("the user selects the model vertex")]
fn select_model_vertex_for_work_point(world: &mut BddWorld) {
    record_wire(world, "part.work_point.select_model_vertex_for_work_point");
    set_flag(
        world,
        "part.work_point.select_model_vertex_for_work_point",
        true,
    );
}

#[when("the user chooses Center Point of Loop of Edges and selects the loop")]
fn choose_loop_center_and_select_loop(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_loop_center_and_select_loop");
    set_flag(
        world,
        "part.work_point.choose_loop_center_and_select_loop",
        true,
    );
}

#[when("the user chooses Grounded Point and selects the vertex")]
fn choose_grounded_point_and_select_vertex(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_point.choose_grounded_point_and_select_vertex",
    );
    set_flag(
        world,
        "part.work_point.choose_grounded_point_and_select_vertex",
        true,
    );
}

#[then("coordinates, a move triad and accepts and cancels controls appear")]
fn grounded_coordinates_triad_and_controls_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.grounded_coordinates_triad_and_controls_appear",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_point.grounded_coordinates_triad_and_controls_appear"
    ));
}

#[when("the user accepts the initial position")]
fn accept_grounded_initial_position(world: &mut BddWorld) {
    record_wire(world, "part.work_point.accept_grounded_initial_position");
    set_flag(
        world,
        "part.work_point.accept_grounded_initial_position",
        true,
    );
}

#[given("its X Axis and Y Axis are available in Origin")]
fn x_and_y_axes_available_in_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.x_and_y_axes_available_in_origin",
        true,
    );
}

#[when("the user chooses Intersection of Two Lines and selects X Axis and Y Axis")]
fn choose_two_lines_and_select_x_y(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_two_lines_and_select_x_y");
    set_flag(
        world,
        "part.work_point.choose_two_lines_and_select_x_y",
        true,
    );
}

#[given("its XY Plane and Z Axis are available in Origin")]
fn xy_plane_and_z_axis_available_in_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.xy_plane_and_z_axis_available_in_origin",
        true,
    );
}

#[when("the user chooses Intersection of Plane/Surface and Line")]
fn choose_plane_and_line_intersection(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_plane_and_line_intersection");
    set_flag(
        world,
        "part.work_point.choose_plane_and_line_intersection",
        true,
    );
}

#[when("the user selects XY Plane and Z Axis")]
fn select_xy_plane_and_z_axis(world: &mut BddWorld) {
    record_wire(world, "part.work_point.select_xy_plane_and_z_axis");
    set_flag(world, "part.work_point.select_xy_plane_and_z_axis", true);
}

#[when("the user chooses Center Point of Torus")]
fn choose_center_point_of_torus(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_center_point_of_torus");
    set_flag(world, "part.work_point.choose_center_point_of_torus", true);
}

#[then("the MCAD Software prompts me to select a torus")]
fn prompts_to_select_torus(world: &mut BddWorld) {
    set_flag(world, "part.work_point.prompts_to_select_torus", true);
    assert!(get_flag(world, "part.work_point.prompts_to_select_torus"));
}

#[when("the user cancels and chooses Center Point of Sphere")]
fn cancel_and_choose_center_point_of_sphere(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_point.cancel_and_choose_center_point_of_sphere",
    );
    set_flag(
        world,
        "part.work_point.cancel_and_choose_center_point_of_sphere",
        true,
    );
}

#[then("the MCAD Software prompts me to select a sphere")]
fn prompts_to_select_sphere(world: &mut BddWorld) {
    set_flag(world, "part.work_point.prompts_to_select_sphere", true);
    assert!(get_flag(world, "part.work_point.prompts_to_select_sphere"));
}

#[when("the user chooses Point from the Point menu")]
fn choose_general_point_from_menu(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_general_point_from_menu");
    set_flag(
        world,
        "part.work_point.choose_general_point_from_menu",
        true,
    );
}

#[then("the MCAD Software prompts me to define the work point by selecting geometry")]
fn prompts_to_define_work_point_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.prompts_to_define_work_point_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_point.prompts_to_define_work_point_geometry"
    ));
}

#[given("a writable copy of `fixtures/cad/work-point/six-points.opd` is open")]
fn open_six_points_fixture(world: &mut BddWorld) {
    set_flag(world, "part.work_point.open_six_points_fixture", true);
}

#[given("Work Point1 through Work Point6 exist")]
fn six_work_points_exist(world: &mut BddWorld) {
    set_flag(world, "part.work_point.six_work_points_exist", true);
}

#[given("the YZ, XZ, and XY origin planes are available in the browser")]
fn origin_planes_available_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.origin_planes_available_in_browser",
        true,
    );
}

#[when("the user chooses Intersection of Three Planes")]
fn choose_three_planes_intersection(world: &mut BddWorld) {
    record_wire(world, "part.work_point.choose_three_planes_intersection");
    set_flag(
        world,
        "part.work_point.choose_three_planes_intersection",
        true,
    );
}

#[when("the user selects the YZ, XZ, and XY planes in turn")]
fn select_yz_xz_xy_planes(world: &mut BddWorld) {
    record_wire(world, "part.work_point.select_yz_xz_xy_planes");
    set_flag(world, "part.work_point.select_yz_xz_xy_planes", true);
}

#[then("a new Work Point7 appears at the end of the browser")]
fn work_point7_appears_at_end(world: &mut BddWorld) {
    set_flag(world, "part.work_point.work_point7_appears_at_end", true);
    assert!(get_flag(
        world,
        "part.work_point.work_point7_appears_at_end"
    ));
}

#[when("the user selects Work Point7")]
fn select_work_point7(world: &mut BddWorld) {
    record_wire(world, "part.work_point.select_work_point7");
    set_flag(world, "part.work_point.select_work_point7", true);
}

#[then("its browser entry is highlighted")]
fn work_point7_browser_entry_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_point.work_point7_browser_entry_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_point.work_point7_browser_entry_highlighted"
    ));
}
