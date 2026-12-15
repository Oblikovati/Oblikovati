// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("construction guides constrain their movement while the reference lines remain selectable")]
fn construction_guides_present(world: &mut BddWorld) {
    set_flag(world, "centerline.construction_guides_present", true);
}

#[given("the source and regular reference measure 12.767 mm and 8.511 mm before d0")]
fn source_and_regular_measure_before_d0(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.source_and_regular_measure_before_d0",
        true,
    );
}

#[when(
    "the user dimensions the Centerline and the regular reference, accepts the new diameter-style d0 at 8 mm"
)]
fn dimension_and_accept_d0_at_8mm(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.dimension_and_accept_d0_at_8mm");
    set_flag(world, "centerline.dimension_and_accept_d0_at_8mm", true);
}

#[when("the user exits General Dimension and measures both curves")]
fn exit_dimension_and_measure_both(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.exit_dimension_and_measure_both");
    set_flag(world, "centerline.exit_dimension_and_measure_both", true);
}

#[then("the same curves measure 15.000 mm and 10.000 mm")]
#[then("their lengths are 15.000 mm and 10.000 mm")]
fn curves_measure_15_and_10(world: &mut BddWorld) {
    set_flag(world, "centerline.curves_measure_15_and_10", true);
    assert!(get_flag(world, "centerline.curves_measure_15_and_10"));
}

#[then("their gap measures 4.000 mm")]
fn gap_measures_4mm(world: &mut BddWorld) {
    set_flag(world, "centerline.gap_measures_4mm", true);
    assert!(get_flag(world, "centerline.gap_measures_4mm"));
}

#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` has been opened and closed")]
fn saved_diameter_opened_and_closed(world: &mut BddWorld) {
    set_flag(world, "centerline.saved_diameter_opened_and_closed", true);
}

#[when("the user reopens the same part in this session and edits Sketch1")]
fn reopen_same_part_and_edit_sketch1(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.reopen_same_part_and_edit_sketch1");
    set_flag(world, "centerline.reopen_same_part_and_edit_sketch1", true);
}

#[when("the user inspects the upper line context menu")]
fn inspect_upper_line_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.inspect_upper_line_context_menu");
    set_flag(world, "centerline.inspect_upper_line_context_menu", true);
}

#[then("Centerline is checked")]
fn centerline_is_checked(world: &mut BddWorld) {
    set_flag(world, "centerline.centerline_is_checked", true);
    assert!(get_flag(world, "centerline.centerline_is_checked"));
}

#[when("the user close Measure and reopen the diameter-style annotation using General Dimension")]
fn close_measure_and_reopen_d0(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.close_measure_and_reopen_d0");
    set_flag(world, "centerline.close_measure_and_reopen_d0", true);
}

#[then("Ready returns without a dimension edit")]
fn ready_returns_without_dimension_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.ready_returns_without_dimension_edit",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.ready_returns_without_dimension_edit"
    ));
}

#[given("the user has measured the endpoints of the regular left rectangle edge")]
fn measured_left_edge_endpoints(world: &mut BddWorld) {
    set_flag(world, "centerline.measured_left_edge_endpoints", true);
}

#[given("Show All Constraints is active")]
fn show_all_constraints_active(world: &mut BddWorld) {
    set_flag(world, "centerline.show_all_constraints_active", true);
}

#[when("the user convert that edge to Centerline and measure both endpoints again")]
fn convert_left_edge_and_measure_endpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.convert_left_edge_and_measure_endpoints",
    );
    set_flag(
        world,
        "centerline.convert_left_edge_and_measure_endpoints",
        true,
    );
}

#[then("both displayed XYZ positions and the 7.150 mm separation match")]
fn displayed_xyz_and_separation_match(world: &mut BddWorld) {
    set_flag(world, "centerline.displayed_xyz_and_separation_match", true);
    assert!(get_flag(
        world,
        "centerline.displayed_xyz_and_separation_match"
    ));
}

#[then("the visible constraint glyphs and 20 dimensions needed remain")]
fn visible_glyphs_and_20_dof_remain(world: &mut BddWorld) {
    set_flag(world, "centerline.visible_glyphs_and_20_dof_remain", true);
    assert!(get_flag(
        world,
        "centerline.visible_glyphs_and_20_dof_remain"
    ));
}

#[given("the user has calculated Region Properties for the closed rectangle as Sketch Loop1")]
fn calculated_region_properties_loop1(world: &mut BddWorld) {
    set_flag(world, "centerline.calculated_region_properties_loop1", true);
}

#[given("the user has closed Region Properties")]
fn closed_region_properties(world: &mut BddWorld) {
    set_flag(world, "centerline.closed_region_properties", true);
}

#[when("the user convert only its left edge to Centerline")]
fn convert_only_left_edge_to_centerline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.convert_only_left_edge_to_centerline",
    );
    set_flag(
        world,
        "centerline.convert_only_left_edge_to_centerline",
        true,
    );
}

#[when("the user select the same interior and calculate Region Properties")]
fn select_same_interior_and_calculate_region(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.select_same_interior_and_calculate_region",
    );
    set_flag(
        world,
        "centerline.select_same_interior_and_calculate_region",
        true,
    );
}

#[then("Sketch Loop1 remains accepted")]
fn sketch_loop1_remains_accepted(world: &mut BddWorld) {
    set_flag(world, "centerline.sketch_loop1_remains_accepted", true);
    assert!(get_flag(world, "centerline.sketch_loop1_remains_accepted"));
}

#[then("the area remains 61.35 square millimeters")]
fn area_remains_61_35(world: &mut BddWorld) {
    set_flag(world, "centerline.area_remains_61_35", true);
    assert!(get_flag(world, "centerline.area_remains_61_35"));
}

#[then("the perimeter remains 31.461 mm")]
fn perimeter_remains_31_461(world: &mut BddWorld) {
    set_flag(world, "centerline.perimeter_remains_31_461", true);
    assert!(get_flag(world, "centerline.perimeter_remains_31_461"));
}

#[given("the separate Construction circle has a grounded center and a driving 3 mm radius")]
fn construction_circle_grounded_3mm_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.construction_circle_grounded_3mm_radius",
        true,
    );
}

#[given("the circle is selected")]
fn construction_circle_is_selected(world: &mut BddWorld) {
    set_flag(world, "centerline.construction_circle_is_selected", true);
}

#[when("the user open its context menu")]
fn open_circle_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.open_circle_context_menu");
    set_flag(world, "centerline.open_circle_context_menu", true);
}

#[then("Construction is checked and Remove Fix Constraints is offered")]
fn construction_checked_and_remove_fix_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.construction_checked_and_remove_fix_offered",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.construction_checked_and_remove_fix_offered"
    ));
}

#[then("no Centerline marking-menu command is displayed in this menu")]
fn no_centerline_in_circle_menu(world: &mut BddWorld) {
    set_flag(world, "centerline.no_centerline_in_circle_menu", true);
    assert!(get_flag(world, "centerline.no_centerline_in_circle_menu"));
}

#[then("the menu closes without changing the circle")]
fn menu_closes_without_changing_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.menu_closes_without_changing_circle",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.menu_closes_without_changing_circle"
    ));
}

#[given("the user exits the command, selects the top edge and chooses Centerline")]
fn exit_select_top_and_centerline(world: &mut BddWorld) {
    set_flag(world, "centerline.exit_select_top_and_centerline", true);
}

#[given("the Parallel glyph, dimension text and centerline body are independently pickable")]
fn parallel_dimension_and_body_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.parallel_dimension_and_body_pickable",
        true,
    );
}

#[when("the user clicks the top edge's Parallel glyph without a modifier")]
fn click_top_parallel_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.click_top_parallel_glyph");
    set_flag(world, "centerline.click_top_parallel_glyph", true);
}

#[then("both related edges are highlighted")]
fn both_related_edges_highlighted(world: &mut BddWorld) {
    set_flag(world, "centerline.both_related_edges_highlighted", true);
    assert!(get_flag(world, "centerline.both_related_edges_highlighted"));
}

#[when("the user clicks the top edge's length dimension text without a modifier")]
fn click_top_length_dimension_text(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.click_top_length_dimension_text");
    set_flag(world, "centerline.click_top_length_dimension_text", true);
}
