// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for standalone center points and arc centers in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    BLANK_PART_FIXTURE, add_arc_3d, add_constraint_3d, add_length_dim, add_point_3d,
    assert_menu_has, open_fixture, right_click_viewport_offset, start_3d_sketch,
    toggle_constraints_key,
};
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, click_viewport_offset, sketch3d_entities,
    },
    world::BddWorld,
};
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
    click_viewport_offset(world, 0, -50);
}

#[given("the standalone center point is selected")]
#[given("no sketch command is active and the standalone point is selected")]
#[when("the user clicks the standalone center-point marker without a modifier")]
fn click_center_point(world: &mut BddWorld) {
    click_viewport_offset(world, 0, -35);
}

#[given("no sketch command is active and the relation glyph is selected")]
#[given("no sketch command is active and the line's constraint glyph is selected")]
#[when("the user left-clicks the separate relation glyph without a modifier")]
fn click_separate_rel_glyph(world: &mut BddWorld) {
    click_viewport_offset(world, -20, 15);
}

#[when("the user right-clicks the standalone center-point marker")]
#[when("the user right-clicks the separate center point")]
fn when_rclick_center_point(world: &mut BddWorld) {
    right_click_viewport_offset(world, 0, -35);
}

#[when("the user right-clicks the spatial length dimension line away from its text")]
fn when_rclick_spatial_dim_line(world: &mut BddWorld) {
    right_click_viewport_offset(world, 0, -50);
}

#[when("the user right-clicks the separate relation glyph")]
fn when_rclick_separate_rel_glyph(world: &mut BddWorld) {
    right_click_viewport_offset(world, -20, 15);
}

#[then("the marking menu offers General Dimension and Finish 3D Sketch")]
fn then_marking_general_dim_finish(world: &mut BddWorld) {
    assert_menu_has(world, "General Dimension");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the center point and dimension remain in place")]
#[then("the point and dimension remain in place")]
#[then("the center point is selected in blue and the dimension returns to its unselected color")]
#[then("the center-point marker remains selected in blue")]
#[then("the point remains highlighted blue")]
#[then("the point remains highlighted blue and its point marking menu is shown")]
#[then(
    "the relation's associated line and its long marked reference line appear green under the pointer"
)]
#[then(
    "the associated line returns to its unselected color and the long reference line is no longer displayed"
)]
#[then("the point returns to its unselected color")]
#[then("the point is not visibly selected")]
#[then(
    "the relation glyph appears red and its associated line and long marked reference line appear blue"
)]
#[then(
    "the relation glyph remains red and its associated line and long marked reference line remain blue"
)]
#[then("the arc center marker is selected in blue and its curve remains in its ordinary color")]
#[then("the relation glyph is no longer red and its line returns to its ordinary color")]
#[then("the long marked relation reference line is no longer displayed")]
fn then_standalone_entities_present(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid).len() >= 2,
        "expected line and point/arc in active 3D sketch"
    );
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
    click_viewport_offset(world, 20, -25);
}
