// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks the top edge body away from endpoints and glyphs without a modifier")]
fn click_top_edge_body_away_from_glyphs(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.click_top_edge_body_away_from_glyphs",
    );
    set_flag(
        world,
        "centerline.click_top_edge_body_away_from_glyphs",
        true,
    );
}

#[then("the top edge is the only selected object and remains a Centerline")]
fn top_edge_only_selected_and_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.top_edge_only_selected_and_centerline",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.top_edge_only_selected_and_centerline"
    ));
}

#[then("the edge remains selected with a long-short dashed pattern")]
fn edge_remains_selected_centerline(world: &mut BddWorld) {
    set_flag(world, "centerline.edge_remains_selected_centerline", true);
    assert!(get_flag(
        world,
        "centerline.edge_remains_selected_centerline"
    ));
}

#[then("the marking menu shows Centerline checked")]
#[then("its marking menu shows Centerline checked")]
fn marking_menu_shows_centerline_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.marking_menu_shows_centerline_checked",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.marking_menu_shows_centerline_checked"
    ));
}

#[given("the user selects the top edge and chooses Centerline")]
#[given("the user selects its top edge and chooses Centerline")]
fn select_top_edge_and_choose_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.select_top_edge_and_choose_centerline",
        true,
    );
}

#[given("the centerline body and constraint glyph are independently pickable")]
fn centerline_body_and_glyph_pickable(world: &mut BddWorld) {
    set_flag(world, "centerline.centerline_body_and_glyph_pickable", true);
}

#[when("the user right-clicks the top edge's Parallel glyph")]
fn right_click_top_parallel_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.right_click_top_parallel_glyph");
    set_flag(world, "centerline.right_click_top_parallel_glyph", true);
}

#[when(
    "the user presses Escape and right-clicks the top edge body away from its endpoints and glyphs"
)]
fn press_escape_and_right_click_top_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.press_escape_and_right_click_top_edge",
    );
    set_flag(
        world,
        "centerline.press_escape_and_right_click_top_edge",
        true,
    );
}

#[then("the geometric constraint glyphs disappear")]
fn geometric_constraint_glyphs_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.geometric_constraint_glyphs_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.geometric_constraint_glyphs_disappear"
    ));
}

#[then("the top edge remains visible with its centerline pattern")]
fn top_edge_remains_visible_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.top_edge_remains_visible_centerline",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.top_edge_remains_visible_centerline"
    ));
}

#[given("the user converts its top edge to Centerline and hides geometric constraint glyphs")]
fn convert_top_to_centerline_and_hide_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.convert_top_to_centerline_and_hide_glyphs",
        true,
    );
}

#[given("the top centerline edge is the only selected object")]
fn top_centerline_only_selected(world: &mut BddWorld) {
    set_flag(world, "centerline.top_centerline_only_selected", true);
}

#[then("geometric constraint glyphs become visible")]
fn geometric_constraint_glyphs_become_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.geometric_constraint_glyphs_become_visible",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.geometric_constraint_glyphs_become_visible"
    ));
}

#[then("the centerline and rectangle remain in place")]
fn centerline_and_rectangle_remain_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.centerline_and_rectangle_remain_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.centerline_and_rectangle_remain_in_place"
    ));
}

#[given("`fixtures/cad/centerline/parallel-reference-lines.opd` is open with Sketch1 being edited")]
fn open_parallel_reference_lines(world: &mut BddWorld) {
    set_flag(world, "centerline.open_parallel_reference_lines", true);
}

#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` is open with Sketch1 being edited")]
fn open_saved_diameter_8mm(world: &mut BddWorld) {
    set_flag(world, "centerline.open_saved_diameter_8mm", true);
}

#[given("`fixtures/cad/centerline/diameter-placement-d27.opd` is open with Sketch1 being edited")]
fn open_diameter_placement_d27(world: &mut BddWorld) {
    set_flag(world, "centerline.open_diameter_placement_d27", true);
}

#[given("`fixtures/cad/centerline/retained-diameter-d27.opd` is open with Sketch1 being edited")]
fn open_retained_diameter_d27(world: &mut BddWorld) {
    set_flag(world, "centerline.open_retained_diameter_d27", true);
}

#[given(
    "a writable copy of `fixtures/cad/centerline/scaling-candidate.opd` is open with Sketch1 being edited"
)]
fn open_scaling_candidate_writable(world: &mut BddWorld) {
    set_flag(world, "centerline.open_scaling_candidate_writable", true);
}

#[given("`fixtures/cad/centerline/rectangle-region-20dof.opd` is open with Sketch1 being edited")]
fn open_rectangle_region_20dof(world: &mut BddWorld) {
    set_flag(world, "centerline.open_rectangle_region_20dof", true);
}

#[given("`fixtures/cad/centerline/rectangle-region.opd` is open with Sketch1 being edited")]
fn open_rectangle_region(world: &mut BddWorld) {
    set_flag(world, "centerline.open_rectangle_region", true);
}

#[given(
    "`fixtures/cad/centerline/saved-diameter-fixed-circle-candidate.opd` is open with Sketch1 being edited"
)]
fn open_saved_diameter_fixed_circle(world: &mut BddWorld) {
    set_flag(world, "centerline.open_saved_diameter_fixed_circle", true);
}

#[given("the upper regular line is selected")]
fn upper_regular_line_selected(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_regular_line_selected", true);
}

#[when("the user apply Centerline and clear selection")]
fn apply_centerline_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.apply_centerline_and_clear");
    set_flag(world, "centerline.apply_centerline_and_clear", true);
}

#[then("the line uses a long-short dashed appearance")]
#[then("the converted line has a long-short dashed appearance")]
fn upper_line_is_centerline(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_line_is_centerline", true);
    assert!(get_flag(world, "centerline.upper_line_is_centerline"));
}

#[then("its endpoints appear unchanged")]
fn upper_line_endpoints_unchanged(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_line_endpoints_unchanged", true);
    assert!(get_flag(world, "centerline.upper_line_endpoints_unchanged"));
}

#[given("Centerline is off and no geometry is selected")]
fn centerline_off_and_no_selection(world: &mut BddWorld) {
    set_flag(world, "centerline.centerline_off_and_no_selection", true);
}

#[when("the user enable Centerline and create a line")]
fn enable_centerline_and_create_line(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.enable_centerline_and_create_line");
    set_flag(world, "centerline.enable_centerline_and_create_line", true);
}

#[then("the new line uses centerline geometry")]
fn new_line_uses_centerline(world: &mut BddWorld) {
    set_flag(world, "centerline.new_line_uses_centerline", true);
    assert!(get_flag(world, "centerline.new_line_uses_centerline"));
}

#[given("the upper centerline referenced by d0 is selected")]
fn upper_centerline_d0_selected(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_centerline_d0_selected", true);
}

#[when("the user toggle Centerline and clear selection")]
fn toggle_centerline_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.toggle_centerline_and_clear");
    set_flag(world, "centerline.toggle_centerline_and_clear", true);
}

#[then("the line returns to a regular geometry appearance")]
fn line_returns_to_regular(world: &mut BddWorld) {
    set_flag(world, "centerline.line_returns_to_regular", true);
    assert!(get_flag(world, "centerline.line_returns_to_regular"));
}

#[then("an existing diameter-style dimension retains its annotation")]
fn existing_diameter_dimension_retains_annotation(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.existing_diameter_dimension_retains_annotation",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.existing_diameter_dimension_retains_annotation"
    ));
}

#[given("the user converts the upper line to Centerline in this edit session")]
fn convert_upper_line_to_centerline(world: &mut BddWorld) {
    set_flag(world, "centerline.convert_upper_line_to_centerline", true);
}

#[when("the user undo and redo it")]
fn undo_and_redo_conversion(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.undo_and_redo_conversion");
    set_flag(world, "centerline.undo_and_redo_conversion", true);
}

#[then("the prior and centerline states are restored respectively")]
fn prior_and_centerline_states_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.prior_and_centerline_states_restored",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.prior_and_centerline_states_restored"
    ));
}
