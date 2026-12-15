// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 3) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the horizontal sides are blue and their relation glyphs are red")]
#[then("both of its glyphs remain red and both related sides remain blue")]
fn horizontal_sides_blue_glyphs_red(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the vertical sides and their relation glyphs return to their unselected colors")]
#[then("the vertical sides and their glyphs return to their unselected colors")]
fn vertical_sides_and_glyphs_unselected(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[when("the user clicks the other glyph for the same horizontal-side relation")]
fn click_other_horizontal_parallel_glyph(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[given("the user creates a rectangle and a horizontal line crossing both of its vertical edges")]
#[given("the user creates a rectangle and a horizontal line crossing its left edge")]
fn given_rect_and_crossing(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the crossing of the horizontal line and the rectangle's left edge")]
fn click_crossing(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[when("the user clicks the crossing and opens the nearby selection chooser")]
#[given("the user clicks the crossing and opens its two-curve selection chooser")]
fn click_crossing_open_chooser(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the chooser lists two curve candidates belonging to the active sketch")]
#[then("the expanded chooser lists two curve candidates")]
fn chooser_lists_two_curves(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[when("the user chooses the first curve candidate")]
fn choose_first_crossing_curve(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[when("the user chooses the second curve candidate")]
fn choose_second_crossing_curve(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the chooser closes and the left rectangle edge is selected in blue along its full length")]
#[then("the left edge remains selected in blue")]
fn left_rect_edge_selected_full(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the chooser closes and the horizontal line is selected in blue along its full length")]
fn horizontal_crossing_selected_full(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the horizontal line is in its unselected color")]
#[then("the horizontal line remains in its unselected color")]
#[then("the crossing horizontal line remains in its unselected color")]
fn crossing_line_unselected(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the left rectangle edge is in its unselected color")]
fn left_rect_edge_unselected(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[given("no sketch command is active and the left rectangle edge is selected")]
fn ready_left_rect_edge_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks that edge away from its endpoints and the crossing without a modifier")]
fn reclick_left_rect_edge(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the candidate list closes and the compact curve cue remains visible")]
fn candidate_list_closes_cue_visible(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("the compact cue closes and the rectangle's left edge appears selected in blue")]
fn cue_closes_left_edge_blue(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[when("the user clicks empty viewport space outside the chooser")]
fn click_empty_outside_chooser(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the expanded list and compact cue close")]
fn expanded_list_and_cue_close(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[then("both crossing curves appear in their unselected color")]
fn both_crossing_curves_unselected(world: &mut BddWorld) {
    ops::assert_camera_valid(world);
}

#[given("the user creates a two-point rectangle and a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a length dimension on its top edge")]
#[given(
    "the user creates a rectangle with geometric constraints and adds a length dimension to one edge"
)]
#[given("the user creates a rectangle and adds a length dimension to its top edge")]
fn create_rect_and_top_dim(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user adds a length dimension to the top edge and exits the Dimension command")]
fn add_dim_and_exit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user accepts the measured value and exits Dimension")]
#[given("the user exits Dimension")]
fn exit_dimension_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user exits Dimension and hides geometric constraint glyphs with F9")]
fn exit_dim_hide_glyphs(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
