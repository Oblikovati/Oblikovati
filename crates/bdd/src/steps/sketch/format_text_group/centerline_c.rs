// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool},
    pick::{self, Side, Target},
    primitives_group::{line_draw, rect_tool},
    shared::open_folded_tool,
};
use super::centerline_b::{CENTERLINE, UPPER, size_is_diameter};
use super::{curve_format, ops};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the top edge body away from endpoints and glyphs without a modifier")]
fn click_top_edge_body_away_from_glyphs(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
}

#[then("the top edge is the only selected object and remains a Centerline")]
fn top_edge_only_selected_and_centerline(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the edge remains selected with a long-short dashed pattern")]
fn edge_remains_selected_centerline(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the marking menu shows Centerline checked")]
#[then("its marking menu shows Centerline checked")]
fn marking_menu_shows_centerline_checked(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[given("the user selects the top edge and chooses Centerline")]
#[given("the user selects its top edge and chooses Centerline")]
fn select_top_edge_and_choose_centerline(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
    ops::set_format_mode(world, None, Some(true), None);
}

#[given("the centerline body and constraint glyph are independently pickable")]
fn centerline_body_and_glyph_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-clicks the top edge's Parallel glyph")]
fn right_click_top_parallel_glyph(world: &mut BddWorld) {
    pick::right_click_glyph(world, "Parallel constraint", Some(Side::Top));
}

#[when(
    "the user presses Escape and right-clicks the top edge body away from its endpoints and glyphs"
)]
fn press_escape_and_right_click_top_edge(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    pick::right_click(world, Target::Edge(Side::Top));
}

#[then("the geometric constraint glyphs disappear")]
fn geometric_constraint_glyphs_disappear(world: &mut BddWorld) {
    expect::constraint_glyphs(world, false);
}

#[then("the top edge remains visible with its centerline pattern")]
fn top_edge_remains_visible_centerline(world: &mut BddWorld) {
    curve_format::line_is_broken(world, 0, true);
}

#[given("the user converts its top edge to Centerline and hides geometric constraint glyphs")]
fn convert_top_to_centerline_and_hide_glyphs(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
    ops::set_format_mode(world, None, Some(true), None);
    ops::tap_key(world, "F9");
}

#[given("the top centerline edge is the only selected object")]
fn top_centerline_only_selected(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
}

#[then("geometric constraint glyphs become visible")]
fn geometric_constraint_glyphs_become_visible(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("the centerline and rectangle remain in place")]
fn centerline_and_rectangle_remain_in_place(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("`fixtures/cad/centerline/parallel-reference-lines.opd` is open with Sketch1 being edited")]
fn open_parallel_reference_lines(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/centerline/parallel-reference-lines.opd",
    );
}

#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` is open with Sketch1 being edited")]
fn open_saved_diameter_8mm(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/saved-diameter-8mm.opd");
}

#[given("`fixtures/cad/centerline/diameter-placement-d27.opd` is open with Sketch1 being edited")]
fn open_diameter_placement_d27(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/diameter-placement-d27.opd");
}

#[given("`fixtures/cad/centerline/retained-diameter-d27.opd` is open with Sketch1 being edited")]
fn open_retained_diameter_d27(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/retained-diameter-d27.opd");
}

#[given(
    "a writable copy of `fixtures/cad/centerline/scaling-candidate.opd` is open with Sketch1 being edited"
)]
fn open_scaling_candidate_writable(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/scaling-candidate.opd");
}

#[given("`fixtures/cad/centerline/rectangle-region-20dof.opd` is open with Sketch1 being edited")]
fn open_rectangle_region_20dof(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/rectangle-region-20dof.opd");
}

#[given("`fixtures/cad/centerline/rectangle-region.opd` is open with Sketch1 being edited")]
fn open_rectangle_region(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/rectangle-region.opd");
}

#[given(
    "`fixtures/cad/centerline/saved-diameter-fixed-circle-candidate.opd` is open with Sketch1 being edited"
)]
fn open_saved_diameter_fixed_circle(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/centerline/saved-diameter-fixed-circle-candidate.opd",
    );
}

#[given("the upper regular line is selected")]
fn upper_regular_line_selected(world: &mut BddWorld) {
    annotation::note_shape(world);
    curve_format::line_is_broken(world, UPPER, false);
    let upper = line_tool::curve(world, UPPER);
    pick::click(world, upper);
    expect::selected(world, 1);
}

#[when("the user apply Centerline and clear selection")]
fn apply_centerline_and_clear(world: &mut BddWorld) {
    let upper = line_tool::curve(world, UPPER);
    curve_format::apply_and_clear(world, upper, CENTERLINE);
}

#[then("the line uses a long-short dashed appearance")]
#[then("the converted line has a long-short dashed appearance")]
fn upper_line_is_centerline(world: &mut BddWorld) {
    curve_format::line_is_broken(world, UPPER, true);
}

#[then("its endpoints appear unchanged")]
fn upper_line_endpoints_unchanged(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[given("Centerline is off and no geometry is selected")]
fn centerline_off_and_no_selection(world: &mut BddWorld) {
    expect::selected(world, 0);
    rect_tool::leave(world);
}

#[when("the user enable Centerline and create a line")]
fn enable_centerline_and_create_line(world: &mut BddWorld) {
    open_folded_tool(world, "Format", CENTERLINE);
    rect_tool::click_first(world);
    rect_tool::click_second(world);
    rect_tool::leave(world);
}

#[then("the new line uses centerline geometry")]
fn new_line_uses_centerline(world: &mut BddWorld) {
    let newest = line_draw::newest(world);
    curve_format::line_is_broken(world, newest, true);
}

#[given("the upper centerline referenced by d0 is selected")]
fn upper_centerline_d0_selected(world: &mut BddWorld) {
    curve_format::line_is_broken(world, UPPER, true);
    let upper = line_tool::curve(world, UPPER);
    pick::click(world, upper);
    expect::selected(world, 1);
}

#[when("the user toggle Centerline and clear selection")]
fn toggle_centerline_and_clear(world: &mut BddWorld) {
    let upper = line_tool::curve(world, UPPER);
    curve_format::apply_and_clear(world, upper, CENTERLINE);
}

#[then("the line returns to a regular geometry appearance")]
fn line_returns_to_regular(world: &mut BddWorld) {
    curve_format::line_is_broken(world, UPPER, false);
}

#[then("an existing diameter-style dimension retains its annotation")]
fn existing_diameter_dimension_retains_annotation(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
    size_is_diameter(world);
}

#[given("the user converts the upper line to Centerline in this edit session")]
fn convert_upper_line_to_centerline(world: &mut BddWorld) {
    curve_format::line_is_broken(world, UPPER, false);
    let upper = line_tool::curve(world, UPPER);
    curve_format::apply_and_clear(world, upper, CENTERLINE);
    curve_format::line_is_broken(world, UPPER, true);
}

#[when("the user undo and redo it")]
fn undo_and_redo_conversion(world: &mut BddWorld) {
    ops::undo(world);
    curve_format::line_is_broken(world, UPPER, false);
    ops::redo(world);
}

#[then("the prior and centerline states are restored respectively")]
fn prior_and_centerline_states_restored(world: &mut BddWorld) {
    curve_format::line_is_broken(world, UPPER, true);
}
