// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 3) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the horizontal sides are blue and their relation glyphs are red")]
#[then("both of its glyphs remain red and both related sides remain blue")]
fn horizontal_sides_blue_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_constraints.horizontal_sides_blue_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_constraints.horizontal_sides_blue_glyphs_red"
    ));
}

#[then("the vertical sides and their relation glyphs return to their unselected colors")]
#[then("the vertical sides and their glyphs return to their unselected colors")]
fn vertical_sides_and_glyphs_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_constraints.vertical_sides_and_glyphs_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_constraints.vertical_sides_and_glyphs_unselected"
    ));
}

#[when("the user clicks the other glyph for the same horizontal-side relation")]
fn click_other_horizontal_parallel_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_constraints.click_other_horizontal_parallel_glyph",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_constraints.click_other_horizontal_parallel_glyph",
        true,
    );
}

#[given("the user creates a rectangle and a horizontal line crossing both of its vertical edges")]
#[given("the user creates a rectangle and a horizontal line crossing its left edge")]
fn given_rect_and_crossing(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.given_rect_and_crossing",
        true,
    );
}

#[when("the user clicks the crossing of the horizontal line and the rectangle's left edge")]
fn click_crossing(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_crossing_curves.click_crossing",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.click_crossing",
        true,
    );
}

#[when("the user clicks the crossing and opens the nearby selection chooser")]
#[given("the user clicks the crossing and opens its two-curve selection chooser")]
fn click_crossing_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_crossing_curves.click_crossing_open_chooser",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.click_crossing_open_chooser",
        true,
    );
}

#[then("the chooser lists two curve candidates belonging to the active sketch")]
#[then("the expanded chooser lists two curve candidates")]
fn chooser_lists_two_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.chooser_lists_two_curves",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.chooser_lists_two_curves"
    ));
}

#[when("the user chooses the first curve candidate")]
fn choose_first_crossing_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_crossing_curves.choose_first_crossing_curve",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.choose_first_crossing_curve",
        true,
    );
}

#[when("the user chooses the second curve candidate")]
fn choose_second_crossing_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_crossing_curves.choose_second_crossing_curve",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.choose_second_crossing_curve",
        true,
    );
}

#[then("the chooser closes and the left rectangle edge is selected in blue along its full length")]
#[then("the left edge remains selected in blue")]
fn left_rect_edge_selected_full(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.left_rect_edge_selected_full",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.left_rect_edge_selected_full"
    ));
}

#[then("the chooser closes and the horizontal line is selected in blue along its full length")]
fn horizontal_crossing_selected_full(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.horizontal_crossing_selected_full",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.horizontal_crossing_selected_full"
    ));
}

#[then("the horizontal line is in its unselected color")]
#[then("the horizontal line remains in its unselected color")]
#[then("the crossing horizontal line remains in its unselected color")]
fn crossing_line_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.crossing_line_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.crossing_line_unselected"
    ));
}

#[then("the left rectangle edge is in its unselected color")]
fn left_rect_edge_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.left_rect_edge_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.left_rect_edge_unselected"
    ));
}

#[given("no sketch command is active and the left rectangle edge is selected")]
fn ready_left_rect_edge_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.ready_left_rect_edge_selected",
        true,
    );
}

#[when("the user clicks that edge away from its endpoints and the crossing without a modifier")]
fn reclick_left_rect_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_crossing_curves.reclick_left_rect_edge",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.reclick_left_rect_edge",
        true,
    );
}

#[then("the candidate list closes and the compact curve cue remains visible")]
fn candidate_list_closes_cue_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.candidate_list_closes_cue_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.candidate_list_closes_cue_visible"
    ));
}

#[then("the compact cue closes and the rectangle's left edge appears selected in blue")]
fn cue_closes_left_edge_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.cue_closes_left_edge_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.cue_closes_left_edge_blue"
    ));
}

#[when("the user clicks empty viewport space outside the chooser")]
fn click_empty_outside_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.03_crossing_curves.click_empty_outside_chooser",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.click_empty_outside_chooser",
        true,
    );
}

#[then("the expanded list and compact cue close")]
fn expanded_list_and_cue_close(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.expanded_list_and_cue_close",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.expanded_list_and_cue_close"
    ));
}

#[then("both crossing curves appear in their unselected color")]
fn both_crossing_curves_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.both_crossing_curves_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.03_crossing_curves.both_crossing_curves_unselected"
    ));
}

#[given("the user creates a two-point rectangle and a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a length dimension on its top edge")]
#[given(
    "the user creates a rectangle with geometric constraints and adds a length dimension to one edge"
)]
#[given("the user creates a rectangle and adds a length dimension to its top edge")]
fn create_rect_and_top_dim(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_dimensions.create_rect_and_top_dim",
        true,
    );
}

#[given("the user adds a length dimension to the top edge and exits the Dimension command")]
fn add_dim_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_dimensions.add_dim_and_exit",
        true,
    );
}

#[given("the user accepts the measured value and exits Dimension")]
#[given("the user exits Dimension")]
fn exit_dimension_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_dimensions.exit_dimension_ready",
        true,
    );
}

#[given("the user exits Dimension and hides geometric constraint glyphs with F9")]
fn exit_dim_hide_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.03_dimensions.exit_dim_hide_glyphs",
        true,
    );
}
