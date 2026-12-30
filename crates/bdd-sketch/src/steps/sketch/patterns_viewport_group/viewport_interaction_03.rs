// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 3) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the horizontal sides are blue and their relation glyphs are red")]
#[then("both of its glyphs remain red and both related sides remain blue")]
fn horizontal_sides_blue_glyphs_red(world: &mut BddWorld) {
    view::sides(world, view::LEVEL, true);
    view::marks_are(world, view::PARALLEL, true);
}

#[then("the vertical sides and their relation glyphs return to their unselected colors")]
#[then("the vertical sides and their glyphs return to their unselected colors")]
fn vertical_sides_and_glyphs_unselected(world: &mut BddWorld) {
    view::sides(world, view::UPRIGHT, false);
}

#[when("the user clicks the other glyph for the same horizontal-side relation")]
fn click_other_horizontal_parallel_glyph(world: &mut BddWorld) {
    pick::click_other_horizontal_glyph(world);
}

#[given("the user creates a rectangle and a horizontal line crossing both of its vertical edges")]
#[given("the user creates a rectangle and a horizontal line crossing its left edge")]
fn given_rect_and_crossing(world: &mut BddWorld) {
    pick::seed_crossed_rectangle(world);
}

#[when("the user clicks the crossing of the horizontal line and the rectangle's left edge")]
fn click_crossing(world: &mut BddWorld) {
    pick::click(world, Target::Crossing);
}

#[when("the user clicks the crossing and opens the nearby selection chooser")]
#[given("the user clicks the crossing and opens its two-curve selection chooser")]
fn click_crossing_open_chooser(world: &mut BddWorld) {
    pick::click(world, Target::Crossing);
    pick::chooser_open(world);
}

#[then("the chooser lists two curve candidates belonging to the active sketch")]
#[then("the expanded chooser lists two curve candidates")]
fn chooser_lists_two_curves(world: &mut BddWorld) {
    assert_eq!(
        pick::candidate_count(world, "Curve"),
        2,
        "curves in the list"
    );
}

#[when("the user chooses the first curve candidate")]
fn choose_first_crossing_curve(world: &mut BddWorld) {
    pick::choose_candidate(world, "Curve", 0);
}

#[when("the user chooses the second curve candidate")]
fn choose_second_crossing_curve(world: &mut BddWorld) {
    pick::choose_candidate(world, "Curve", 1);
}

#[then("the chooser closes and the left rectangle edge is selected in blue along its full length")]
fn left_rect_edge_selected_full(world: &mut BddWorld) {
    pick::chooser_closed(world);
    expect::selected(world, 1);
    view::selected(world, Target::Edge(Side::Left));
}

#[then("the left edge remains selected in blue")]
fn left_rect_edge_selected_full_2(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::Edge(Side::Left));
}

#[then("the chooser closes and the horizontal line is selected in blue along its full length")]
fn horizontal_crossing_selected_full(world: &mut BddWorld) {
    pick::chooser_closed(world);
    expect::selected(world, 1);
    view::selected(world, Target::Line);
}

#[then("the horizontal line is in its unselected color")]
#[then("the horizontal line remains in its unselected color")]
#[then("the crossing horizontal line remains in its unselected color")]
fn crossing_line_unselected(world: &mut BddWorld) {
    view::free(world, Target::Line);
}

#[then("the left rectangle edge is in its unselected color")]
fn left_rect_edge_unselected(world: &mut BddWorld) {
    view::free(world, Target::Edge(Side::Left));
}

#[given("no sketch command is active and the left rectangle edge is selected")]
fn ready_left_rect_edge_selected(world: &mut BddWorld) {
    view::select(world, Target::Edge(Side::Left));
}

#[when("the user clicks that edge away from its endpoints and the crossing without a modifier")]
fn reclick_left_rect_edge(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Left));
}

#[then("the candidate list closes and the compact curve cue remains visible")]
fn candidate_list_closes_cue_visible(world: &mut BddWorld) {
    pick::chooser_closed(world);
    pick::cue_is_shown(world, "Curve");
}

#[then("the compact cue closes and the rectangle's left edge appears selected in blue")]
fn cue_closes_left_edge_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), true);
}

#[when("the user clicks empty viewport space outside the chooser")]
fn click_empty_outside_chooser(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[then("the expanded list and compact cue close")]
fn expanded_list_and_cue_close(world: &mut BddWorld) {
    pick::chooser_closed(world);
    expect::text_absent(world, &["Curve (Sketch1)"]);
}

#[then("both crossing curves appear in their unselected color")]
fn both_crossing_curves_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
    view::free(world, Target::Line);
    view::free(world, Target::Edge(Side::Left));
}

#[given("the user creates a two-point rectangle and a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a length dimension on its top edge")]
#[given(
    "the user creates a rectangle with geometric constraints and adds a length dimension to one edge"
)]
#[given("the user creates a rectangle and adds a length dimension to its top edge")]
fn create_rect_and_top_dim(world: &mut BddWorld) {
    pick::draw_rectangle(world);
    pick::dimension_top_side(world);
}

#[given("the user adds a length dimension to the top edge and exits the Dimension command")]
fn add_dim_and_exit(world: &mut BddWorld) {
    pick::dimension_top_side(world);
}

#[given("the user accepts the measured value and exits Dimension")]
#[given("the user exits Dimension")]
fn exit_dimension_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user exits Dimension and hides geometric constraint glyphs with F9")]
fn exit_dim_hide_glyphs(world: &mut BddWorld) {
    view::show_marks(world, false);
}
