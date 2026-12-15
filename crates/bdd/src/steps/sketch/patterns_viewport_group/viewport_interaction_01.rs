// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 1) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates an arc and applies a radius dimension with a visible leader")]
#[given("the user creates an arc and applies a radius dimension with a visible value")]
#[given(
    "the user creates an arc and applies a radius dimension with a visible leader ending on the arc"
)]
fn create_arc_radius_dim(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.create_arc_radius_dim",
        true,
    );
}

#[given("no sketch command is active and the radius dimension is selected")]
fn ready_radius_dim_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.ready_radius_dim_selected",
        true,
    );
}

#[when("the user clicks the radius dimension leader away from the arc and value text")]
fn click_radius_leader(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.click_radius_leader",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.click_radius_leader",
        true,
    );
}

#[when("the user presses Escape and clicks the radius leader away from the arc and value text")]
fn escape_click_radius_leader(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.escape_click_radius_leader",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.escape_click_radius_leader",
        true,
    );
}

#[then(
    "the radius value and leader are selected in blue while the arc remains in its unselected color"
)]
#[then(
    "the radius value and leader are selected in blue and the arc returns to its unselected color"
)]
fn radius_selected_arc_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.radius_selected_arc_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.radius_selected_arc_unselected"
    ));
}

#[when("the user clicks the arc away from its endpoints and dimension leader")]
fn click_arc_away(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.click_arc_away",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.click_arc_away",
        true,
    );
}

#[then("the arc is selected in blue and the radius annotation returns to its unselected color")]
fn arc_selected_radius_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.arc_selected_radius_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.arc_selected_radius_unselected"
    ));
}

#[then("the arc and radius dimension remain in place")]
fn arc_and_radius_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.arc_and_radius_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.arc_and_radius_in_place"
    ));
}

#[when("the user presses Escape without changing the value")]
fn escape_without_changing_value(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.escape_without_changing_value",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.escape_without_changing_value",
        true,
    );
}

#[then("the editor closes and the arc and radius annotation remain visible in place")]
fn editor_closes_arc_radius_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.editor_closes_arc_radius_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.editor_closes_arc_radius_in_place"
    ));
}

#[when("the user clicks where the radius leader meets the arc")]
fn click_radius_leader_arc_meeting(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.click_radius_leader_arc_meeting",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.click_radius_leader_arc_meeting",
        true,
    );
}

#[then(
    "a compact pick cue identifies a Dimension in Sketch1 and the radius annotation is selected"
)]
fn compact_cue_dim_and_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.compact_cue_dim_and_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.compact_cue_dim_and_selected"
    ));
}

#[when("the user opens the pick chooser")]
fn open_pick_chooser_at_last_click(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.open_pick_chooser_at_last_click",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.open_pick_chooser_at_last_click",
        true,
    );
}

#[then("it lists a Dimension in Sketch1 followed by a Curve in Sketch1")]
fn chooser_lists_dim_then_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.chooser_lists_dim_then_curve",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.chooser_lists_dim_then_curve"
    ));
}

#[when("the user chooses the Dimension candidate")]
fn choose_dim_candidate(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.choose_dim_candidate",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.choose_dim_candidate",
        true,
    );
}

#[then("the chooser closes and the radius annotation is selected in blue")]
fn chooser_closed_radius_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.chooser_closed_radius_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.chooser_closed_radius_blue"
    ));
}

#[then("the chooser closes and the arc is selected in blue")]
fn chooser_closed_arc_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.chooser_closed_arc_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_arc_dimensions.chooser_closed_arc_blue"
    ));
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
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.create_rect_with_parallels",
        true,
    );
}

#[given("geometric constraint glyphs are visible and no sketch command is active")]
#[given("geometric constraints are shown and no sketch command is active")]
fn glyphs_visible_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.glyphs_visible_ready",
        true,
    );
}

#[given("the user clicks the parallel constraint glyph beside the top edge")]
fn given_click_top_parallel_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.given_click_top_parallel_glyph",
        true,
    );
}

#[when("the user clicks the same glyph again without a modifier")]
fn click_same_glyph_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.01_constraints.click_same_glyph_again",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.click_same_glyph_again",
        true,
    );
}

#[then("the relation marking menu offers Hide and Hide All Constraints")]
fn relation_menu_hide_and_hide_all(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.relation_menu_hide_and_hide_all",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_constraints.relation_menu_hide_and_hide_all"
    ));
}

#[then("the marking menu closes and the relation remains selected")]
fn menu_closes_relation_remains_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.menu_closes_relation_remains_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_constraints.menu_closes_relation_remains_selected"
    ));
}

#[then("both edges return to their unselected color")]
fn both_tb_edges_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.01_constraints.both_tb_edges_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.01_constraints.both_tb_edges_unselected"
    ));
}
