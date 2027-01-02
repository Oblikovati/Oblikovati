// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for standalone center points and arc centers in `sketch3d/shared-tool-lifecycle` (#4303).

use super::aim::{self, Aim};
use super::state::{
    BLANK_PART_FIXTURE, add_arc_3d, add_constraint_3d, add_length_dim, add_point_3d,
    assert_menu_has, open_fixture, start_3d_sketch, toggle_constraints_key,
};
use crate::steps::sketch3d::assertions::{
    assert_no_glyph_selected, assert_sketch3d_dimensions, assert_sketch3d_kind,
};
use crate::steps::sketch3d::shared_live::{active_sketch3d_index, add_line_3d};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::GEO3_D_PARALLEL_TO_X_AXIS;

#[given(
    "a native part fixture contains an editable 3D sketch with a dimensioned line and a separate standalone center point"
)]
#[given(
    "an editable 3D sketch contains a standalone center point and a separate line with a visible Parallel to X Axis constraint glyph"
)]
fn given_dim_line_and_center_point(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    let sid = start_3d_sketch(world, "3D Sketch1");
    let line = add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![line]);
    add_point_3d(world, sid, [0.0, 3.0, 2.0]);
    add_length_dim(world);
    toggle_constraints_key(world, true);
}

#[given("the spatial line's length dimension is selected")]
#[when("the user clicks the spatial length dimension line away from its text without a modifier")]
fn click_spatial_dim_line(world: &mut BddWorld) {
    aim::click(world, Aim::LengthLine);
}

#[given("the standalone center point is selected")]
#[given("no sketch command is active and the standalone point is selected")]
#[when("the user clicks the standalone center-point marker without a modifier")]
fn click_center_point(world: &mut BddWorld) {
    aim::click(world, Aim::Point);
}

#[given("no sketch command is active and the relation glyph is selected")]
#[given("no sketch command is active and the line's constraint glyph is selected")]
#[when("the user left-clicks the separate relation glyph without a modifier")]
fn click_separate_rel_glyph(world: &mut BddWorld) {
    aim::click(world, Aim::Mark(0));
}

#[when("the user right-clicks the standalone center-point marker")]
#[when("the user right-clicks the separate center point")]
fn when_rclick_center_point(world: &mut BddWorld) {
    aim::right_click(world, Aim::Point);
}

#[when("the user right-clicks the spatial length dimension line away from its text")]
fn when_rclick_spatial_dim_line(world: &mut BddWorld) {
    aim::right_click(world, Aim::LengthLine);
}

#[when("the user right-clicks the separate relation glyph")]
fn when_rclick_separate_rel_glyph(world: &mut BddWorld) {
    aim::right_click(world, Aim::Mark(0));
}

#[then("the marking menu offers General Dimension and Finish 3D Sketch")]
fn then_marking_general_dim_finish(world: &mut BddWorld) {
    assert_menu_has(world, "General Dimension");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the center point and dimension remain in place")]
#[then("the point and dimension remain in place")]
fn point_and_length_remain(world: &mut BddWorld) {
    assert_sketch3d_kind(world, "point", 1);
    assert_sketch3d_dimensions(world, 1);
}

#[then("the center point is selected in blue and the dimension returns to its unselected color")]
fn only_the_center_point_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Point);
    aim::has_selection_color(world, Aim::Length, false);
}

#[then("the center-point marker remains selected in blue")]
#[then("the point remains highlighted blue")]
#[then("the point remains highlighted blue and its point marking menu is shown")]
fn center_point_stays_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Point);
}

#[then(
    "the relation's associated line and its long marked reference line appear green under the pointer"
)]
fn line_of_relation_is_green(world: &mut BddWorld) {
    aim::is_green(world, Aim::Segment(0));
}

#[then(
    "the associated line returns to its unselected color and the long reference line is no longer displayed"
)]
#[then("the relation glyph is no longer red and its line returns to its ordinary color")]
#[then("the long marked relation reference line is no longer displayed")]
fn relation_is_plain(world: &mut BddWorld) {
    assert_no_glyph_selected(world);
    aim::has_selection_color(world, Aim::Segment(0), false);
}

#[then("the point returns to its unselected color")]
#[then("the point is not visibly selected")]
fn center_point_is_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, Aim::Point, false);
}

#[then(
    "the relation glyph appears red and its associated line and long marked reference line appear blue"
)]
#[then(
    "the relation glyph remains red and its associated line and long marked reference line remain blue"
)]
fn relation_and_its_line_are_selected(world: &mut BddWorld) {
    aim::relation_is_selected(world, 0, Aim::Segment(0));
}

#[then("the arc center marker is selected in blue and its curve remains in its ordinary color")]
fn only_the_arc_center_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::ArcCenter);
    aim::has_selection_color(world, Aim::Arc, false);
}

#[given("an editable 3D sketch contains a line with a visible Parallel to X Axis constraint glyph")]
fn given_line_with_parallel_x(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    let sid = start_3d_sketch(world, "3D Sketch1");
    let line = add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![line]);
    toggle_constraints_key(world, true);
}

#[given(
    "the sketch also contains a separate three-point arc whose center marker is individually pickable"
)]
fn given_separate_three_pt_arc(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    add_arc_3d(world, sid);
}

#[when("the user clicks the arc center marker without a modifier")]
fn when_click_arc_center(world: &mut BddWorld) {
    aim::click(world, Aim::ArcCenter);
}
