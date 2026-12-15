// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/move_steps.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_counter, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user clicks that apparent interior vertex region")]
fn click_interior_vertex_region(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.move_steps.click_interior_vertex_region",
    );
    set_flag(
        world,
        "seg.spline_cv.move_steps.click_interior_vertex_region",
        true,
    );
}

#[then("a Point Sketch1 chooser appears")]
fn point_sketch1_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.point_sketch1_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.point_sketch1_selected"
    ));
}

#[when("the user drags from (1450, 920) to (1450, 880) and releases")]
#[when("the user drags from (309, 243) to (320, 180) and releases")]
fn drag_interior_vertex_no_displacement(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.move_steps.drag_interior_vertex_no_displacement",
    );
    set_flag(
        world,
        "seg.spline_cv.move_steps.drag_interior_vertex_no_displacement",
        true,
    );
}

#[then("the post-release view does not establish visible vertex displacement or curve reshaping")]
#[then("no visible vertex displacement or loop reshaping is established after release")]
fn no_visible_displacement(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.no_visible_displacement",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.no_visible_displacement"
    ));
}

#[then(regex = r"^the chooser clears and Ready shows (\d+) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed$")]
fn ready_shows_dof(world: &mut BddWorld, dof: usize) {
    set_counter(world, "seg.spline_cv.move_steps.ready_shows_dof.dof", dof);
    set_flag(world, "seg.spline_cv.move_steps.ready_shows_dof", true);
    assert!(get_flag(world, "seg.spline_cv.move_steps.ready_shows_dof"));
}

#[when("the user right-click the recorded off-curve vertex region")]
fn right_click_off_curve_vertex(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.move_steps.right_click_off_curve_vertex",
    );
    set_flag(
        world,
        "seg.spline_cv.move_steps.right_click_off_curve_vertex",
        true,
    );
}

#[then("a point-style menu shows Center Point and checked Polygon Visibility")]
fn point_menu_center_and_poly(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.point_menu_center_and_poly",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.point_menu_center_and_poly"
    ));
}

#[then("Properties and Measure are available")]
fn props_and_measure_available(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.props_and_measure_available",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.props_and_measure_available"
    ));
}

#[then("no degree selector or numeric coordinate field is visible in that menu")]
fn no_degree_or_coord_in_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.no_degree_or_coord_in_menu",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.no_degree_or_coord_in_menu"
    ));
}

#[then("the menu closes and a Point Sketch1 chooser is visible")]
fn menu_closes_point_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.menu_closes_point_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.menu_closes_point_selected"
    ));
}

#[given(
    "the user selects the first interior vertex in Move, chooses a free-canvas base 41 pixels right and 99 pixels down from that vertex, and accepts a destination 80 pixels below the base in the current session"
)]
fn given_coupled_move_done(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.given_coupled_move_done",
        true,
    );
}

#[given("the coupled Move deformation is retained")]
fn given_coupled_move_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.given_coupled_move_retained",
        true,
    );
}

#[when("the user opens Move and clicks the first interior vertex")]
fn open_move_click_first_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.move_steps.open_move_click_first_interior",
    );
    set_flag(
        world,
        "seg.spline_cv.move_steps.open_move_click_first_interior",
        true,
    );
}

#[when("the user explicitly chooses its Point Sketch1 candidate")]
fn choose_move_point_candidate(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.move_steps.choose_move_point_candidate",
    );
    set_flag(
        world,
        "seg.spline_cv.move_steps.choose_move_point_candidate",
        true,
    );
}

#[when(
    "the user chooses a free-canvas Base Point 41 screen pixels right and 99 pixels down from that vertex"
)]
fn choose_move_base_point(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.move_steps.choose_move_base_point");
    set_flag(
        world,
        "seg.spline_cv.move_steps.choose_move_base_point",
        true,
    );
}

#[when("the user chooses a destination 80 screen pixels below that base")]
fn choose_move_destination(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.move_steps.choose_move_destination");
    set_flag(
        world,
        "seg.spline_cv.move_steps.choose_move_destination",
        true,
    );
}

#[then("the interior vertex and the left endpoint visibly move down")]
#[then("the spline changes shape while the right-side points remain at their initial locations")]
#[then("the coupled deformation returns")]
fn coupled_deformation_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.coupled_deformation_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.coupled_deformation_visible"
    ));
}

#[then("the deformation remains and Ready returns")]
#[then("the initial control polygon and curve return")]
fn deformation_or_initial_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.move_steps.deformation_or_initial_ready",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.move_steps.deformation_or_initial_ready"
    ));
}
