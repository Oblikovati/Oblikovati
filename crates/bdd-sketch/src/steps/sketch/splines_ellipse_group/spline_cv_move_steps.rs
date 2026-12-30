// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/move_steps.rs`, #4306).

use super::{
    super::{dimensions_group::annotation, format_text_group::curve_format, pick},
    cv_planar, spline_draw,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{then, when};

/// Pointer positions along a drag: more than one, so that the application sees a movement.
const DRAG_STEPS: usize = 8;

#[when("the user clicks that apparent interior vertex region")]
fn click_interior_vertex_region(world: &mut BddWorld) {
    spline_draw::click_middle_point(world);
}

#[then("a Point Sketch1 chooser appears")]
fn point_sketch1_selected(world: &mut BddWorld) {
    pick::cue_is_shown(world, "Point");
}

#[when("the user drags from (1450, 920) to (1450, 880) and releases")]
fn drag_interior_vertex_up(world: &mut BddWorld) {
    drag_middle_vertex(world, [0, -40]);
}

#[when("the user drags from (309, 243) to (320, 180) and releases")]
fn drag_loop_vertex_up(world: &mut BddWorld) {
    drag_middle_vertex(world, [11, -63]);
}

/// Drag the interior vertex by `offset` pixels with the left button.
fn drag_middle_vertex(world: &mut BddWorld, offset: [i16; 2]) {
    annotation::note_shape(world);
    let from = pick::pixel_at(world, spline_draw::middle_point_cm(world));
    let to = [0, 1].map(|axis| from[axis] + offset[axis]);
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the vertex");
}

#[then("the post-release view does not establish visible vertex displacement or curve reshaping")]
#[then("no visible vertex displacement or loop reshaping is established after release")]
fn no_visible_displacement(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[then(regex = r"^the chooser clears and Ready shows (\d+) dimensions needed$")]
fn ready_shows_dof(world: &mut BddWorld, count: i64) {
    expect::text_absent(world, &["Show candidates"]);
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, count);
}

#[then(regex = r"^Ready shows (\d+) dimensions needed$")]
fn ready_shows_dimensions_needed(world: &mut BddWorld, count: i64) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, count);
}

#[when("the user right-click the recorded off-curve vertex region")]
fn right_click_off_curve_vertex(world: &mut BddWorld) {
    spline_draw::right_click_middle_point(world);
}

#[then("a point-style menu shows Center Point and checked Polygon Visibility")]
fn point_menu_center_and_poly(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Center Point"]);
    cv_planar::polygon_row_is_checked(world);
}

#[then("Properties and Measure are available")]
fn props_and_measure_available(world: &mut BddWorld) {
    for row in ["Properties", "Measure"] {
        curve_format::row_is_offered(world, row);
    }
}

#[then("no degree selector or numeric coordinate field is visible in that menu")]
fn no_degree_or_coord_in_menu(world: &mut BddWorld) {
    for row in ["Degree", "X", "Y"] {
        curve_format::row_is_absent(world, row);
    }
}

#[then("the menu closes and a Point Sketch1 chooser is visible")]
fn menu_closes_point_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    pick::cue_is_shown(world, "Point");
}
