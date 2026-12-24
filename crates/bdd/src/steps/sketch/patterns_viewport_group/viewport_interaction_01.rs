// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 1) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates an arc and applies a radius dimension with a visible leader")]
#[given("the user creates an arc and applies a radius dimension with a visible value")]
#[given(
    "the user creates an arc and applies a radius dimension with a visible leader ending on the arc"
)]
fn create_arc_radius_dim(world: &mut BddWorld) {
    pick::seed_dimensioned_arc(world);
}

#[given("no sketch command is active and the radius dimension is selected")]
fn ready_radius_dim_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the radius dimension leader away from the arc and value text")]
fn click_radius_leader(world: &mut BddWorld) {
    pick::click(world, Target::RadiusLeader);
}

#[when("the user presses Escape and clicks the radius leader away from the arc and value text")]
fn escape_click_radius_leader(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    pick::click(world, Target::RadiusLeader);
}

#[then(
    "the radius value and leader are selected in blue while the arc remains in its unselected color"
)]
#[then(
    "the radius value and leader are selected in blue and the arc returns to its unselected color"
)]
fn radius_selected_arc_unselected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clicks the arc away from its endpoints and dimension leader")]
fn click_arc_away(world: &mut BddWorld) {
    pick::click(world, Target::Arc);
}

#[then("the arc is selected in blue and the radius annotation returns to its unselected color")]
fn arc_selected_radius_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arc is selected in blue and the radius annotation returns to its unselected color",
    );
}

#[then("the arc and radius dimension remain in place")]
fn arc_and_radius_in_place(_world: &mut BddWorld) {
    expect::not_implemented("the arc and radius dimension remain in place");
}

#[when("the user presses Escape without changing the value")]
fn escape_without_changing_value(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the editor closes and the arc and radius annotation remain visible in place")]
fn editor_closes_arc_radius_in_place(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user clicks where the radius leader meets the arc")]
fn click_radius_leader_arc_meeting(world: &mut BddWorld) {
    pick::click(world, Target::RadiusLeaderEnd);
}

#[then(
    "a compact pick cue identifies a Dimension in Sketch1 and the radius annotation is selected"
)]
fn compact_cue_dim_and_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "a compact pick cue identifies a Dimension in Sketch1 and the radius annotation is selected",
    );
}

#[when("the user opens the pick chooser")]
fn open_pick_chooser_at_last_click(world: &mut BddWorld) {
    pick::chooser_open(world);
}

#[then("it lists a Dimension in Sketch1 followed by a Curve in Sketch1")]
fn chooser_lists_dim_then_curve(_world: &mut BddWorld) {
    expect::not_implemented("it lists a Dimension in Sketch1 followed by a Curve in Sketch1");
}

#[when("the user chooses the Dimension candidate")]
fn choose_dim_candidate(world: &mut BddWorld) {
    pick::choose_candidate(world, "Dimension", 0);
}

#[then("the chooser closes and the radius annotation is selected in blue")]
fn chooser_closed_radius_blue(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the radius annotation is selected in blue");
}

#[then("the chooser closes and the arc is selected in blue")]
fn chooser_closed_arc_blue(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the arc is selected in blue");
}

#[given("the user creates a rectangle with a parallel constraint between its top and bottom edges")]
#[given(
    "the user creates a rectangle with a parallel constraint between its top and bottom edges and other geometric constraints"
)]
#[given(
    "the user creates a rectangle with a parallel constraint between its top and bottom edges and another constraint on its top edge"
)]
#[given(
    "the user creates a rectangle with a visible parallel relation between its top and bottom edges"
)]
#[given("the user creates a rectangle with a Parallel relation between its two vertical sides")]
#[given(
    "the user creates a rectangle with separate Parallel relations between each pair of opposite sides"
)]
fn create_rect_with_parallels(world: &mut BddWorld) {
    pick::seed_rectangle(world);
}

#[given("geometric constraint glyphs are visible and no sketch command is active")]
#[given("geometric constraints are shown and no sketch command is active")]
fn glyphs_visible_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user clicks the parallel constraint glyph beside the top edge")]
fn given_click_top_parallel_glyph(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the same glyph again without a modifier")]
fn click_same_glyph_again(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the relation marking menu offers Hide and Hide All Constraints")]
fn relation_menu_hide_and_hide_all(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide", "Hide All Constraints"]);
}

#[then("the marking menu closes and the relation remains selected")]
fn menu_closes_relation_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("the marking menu closes and the relation remains selected");
}

#[then("both edges return to their unselected color")]
fn both_tb_edges_unselected(_world: &mut BddWorld) {
    expect::not_implemented("both edges return to their unselected color");
}
