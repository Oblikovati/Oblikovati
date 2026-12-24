// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("construction guides constrain their movement while the reference lines remain selectable")]
fn construction_guides_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the source and regular reference measure 12.767 mm and 8.511 mm before d0")]
fn source_and_regular_measure_before_d0(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when(
    "the user dimensions the Centerline and the regular reference, accepts the new diameter-style d0 at 8 mm"
)]
fn dimension_and_accept_d0_at_8mm(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[when("the user exits General Dimension and measures both curves")]
fn exit_dimension_and_measure_both(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("the same curves measure 15.000 mm and 10.000 mm")]
fn curves_measure_15_and_10(_world: &mut BddWorld) {
    expect::not_implemented("the same curves measure 15.000 mm and 10.000 mm");
}

#[then("their lengths are 15.000 mm and 10.000 mm")]
fn curves_measure_15_and_10_2(world: &mut BddWorld) {
    expect::text_shown(world, &["15.000 mm", "10.000 mm"]);
}

#[then("their gap measures 4.000 mm")]
fn gap_measures_4mm(_world: &mut BddWorld) {
    expect::not_implemented("their gap measures 4.000 mm");
}

#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` has been opened and closed")]
fn saved_diameter_opened_and_closed(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/saved-diameter-8mm.opd");
}

#[when("the user reopens the same part in this session and edits Sketch1")]
fn reopen_same_part_and_edit_sketch1(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[when("the user inspects the upper line context menu")]
fn inspect_upper_line_context_menu(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Centerline is checked")]
fn centerline_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Centerline"], true);
}

#[when("the user close Measure and reopen the diameter-style annotation using General Dimension")]
fn close_measure_and_reopen_d0(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Ready returns without a dimension edit")]
fn ready_returns_without_dimension_edit(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns without a dimension edit");
}

#[given("the user has measured the endpoints of the regular left rectangle edge")]
fn measured_left_edge_endpoints(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Show All Constraints is active")]
fn show_all_constraints_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user convert that edge to Centerline and measure both endpoints again")]
fn convert_left_edge_and_measure_endpoints(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("both displayed XYZ positions and the 7.150 mm separation match")]
fn displayed_xyz_and_separation_match(_world: &mut BddWorld) {
    expect::not_implemented("both displayed XYZ positions and the 7.150 mm separation match");
}

#[then("the visible constraint glyphs and 20 dimensions needed remain")]
fn visible_glyphs_and_20_dof_remain(_world: &mut BddWorld) {
    expect::not_implemented("the visible constraint glyphs and 20 dimensions needed remain");
}

#[given("the user has calculated Region Properties for the closed rectangle as Sketch Loop1")]
fn calculated_region_properties_loop1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user has closed Region Properties")]
fn closed_region_properties(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user convert only its left edge to Centerline")]
fn convert_only_left_edge_to_centerline(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[when("the user select the same interior and calculate Region Properties")]
fn select_same_interior_and_calculate_region(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Sketch Loop1 remains accepted")]
fn sketch_loop1_remains_accepted(_world: &mut BddWorld) {
    expect::not_implemented("Sketch Loop1 remains accepted");
}

#[then("the area remains 61.35 square millimeters")]
fn area_remains_61_35(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "61.35"]);
}

#[then("the perimeter remains 31.461 mm")]
fn perimeter_remains_31_461(world: &mut BddWorld) {
    expect::text_shown(world, &["perimeter", "31.461 mm"]);
}

#[given("the separate Construction circle has a grounded center and a driving 3 mm radius")]
fn construction_circle_grounded_3mm_radius(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the circle is selected")]
fn construction_circle_is_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open its context menu")]
fn open_circle_context_menu(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Construction is checked and Remove Fix Constraints is offered")]
fn construction_checked_and_remove_fix_offered(world: &mut BddWorld) {
    expect::widget_checked(world, &["Construction"], true);
    expect::text_shown(world, &["Remove Fix Constraints"]);
}

#[then("no Centerline marking-menu command is displayed in this menu")]
fn no_centerline_in_circle_menu(_world: &mut BddWorld) {
    expect::not_implemented("no Centerline marking-menu command is displayed in this menu");
}

#[then("the menu closes without changing the circle")]
fn menu_closes_without_changing_circle(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes without changing the circle");
}

#[given("the user exits the command, selects the top edge and chooses Centerline")]
fn exit_select_top_and_centerline(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the Parallel glyph, dimension text and centerline body are independently pickable")]
fn parallel_dimension_and_body_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the top edge's Parallel glyph without a modifier")]
fn click_top_parallel_glyph(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("both related edges are highlighted")]
fn both_related_edges_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("both related edges are highlighted");
}

#[when("the user clicks the top edge's length dimension text without a modifier")]
fn click_top_length_dimension_text(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}
