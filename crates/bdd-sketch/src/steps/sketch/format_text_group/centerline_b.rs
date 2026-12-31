// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool, round_tool},
    measure_tool,
    pick::{self, Side, Target},
    shared::{click_ui, close_and_reopen, open_folded_tool},
};
use super::centerline_a::{dimension_pair, measure_pair, pair_measures};
use super::{curve_format, ops};
use crate::steps::expect;
use crate::steps::sketch::relation_checks;
use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
use cucumber::{given, then, when};
use std::time::Duration;

pub(super) const CENTERLINE: &str = "Centerline";
/// The places of the two parallel lines in the fixtures.
pub(super) const UPPER: usize = 0;
pub(super) const LOWER: usize = 1;
/// The place of the left side in the rectangle of the region fixtures.
const LEFT: usize = 3;
/// The center of that rectangle, in centimeters.
const INSIDE: Target = Target::At([-0.7, -0.67]);
const REPORT_TIME: Duration = Duration::from_secs(3);
const ENDS_BEFORE: &str = "ends_before";
const ENDS_AFTER: &str = "ends_after";

/// The size of the pair is a diameter: its line spans both sides of the centerline.
pub(super) fn size_is_diameter(world: &BddWorld) {
    let rows = ops::fetch_dimensions(world);
    let first = rows.first().expect("a dimension in the sketch");
    assert!(first.linear_diameter, "expected a diameter, got {first:?}");
}

/// The Measure rows for the two ends of the left side.
fn measure_left_ends(world: &mut BddWorld) -> String {
    let ends = line_tool::both_ends(world, LEFT);
    measure_tool::select(world, &ends);
    line_tool::two_points_measured(world);
    measure_tool::rows(world).join("\n")
}

fn convert_left_edge(world: &mut BddWorld) {
    let left = line_tool::curve(world, LEFT);
    curve_format::apply_and_clear(world, left, CENTERLINE);
    curve_format::line_is_broken(world, LEFT, true);
}

/// The area in the report of Region Properties, in square millimeters.
fn shown_area(world: &BddWorld) -> f64 {
    let read = || {
        let nodes = world.query_widgets().ok()?;
        let area = |node: &A11yNode| {
            let (_, report) = node.name.split_once("area ")?;
            report.split_once(" mm^2")?.0.parse().ok()
        };
        nodes.iter().find_map(area)
    };
    wait_for(REPORT_TIME, read).expect("Region Properties: expected an area in mm^2")
}

fn calculate_rectangle(world: &mut BddWorld) {
    round_tool::leave(world);
    open_folded_tool(world, "Format", "Region Properties");
    pick::click(world, INSIDE);
    expect::text_shown(world, &["Sketch Loop1"]);
    click_ui(world, "Calculate");
}

#[given("construction guides constrain their movement while the reference lines remain selectable")]
fn construction_guides_present(world: &mut BddWorld) {
    let rows = ops::active_sketch_entities(world);
    assert!(
        rows.iter()
            .any(|row| row.construction && row.kind == "line"),
        "guides: expected construction lines in {rows:?}"
    );
}

#[given("the source and regular reference measure 12.767 mm and 8.511 mm before d0")]
fn source_and_regular_measure_before_d0(world: &mut BddWorld) {
    line_tool::is_long(world, UPPER, 12.767);
    line_tool::is_long(world, LOWER, 8.511);
}

#[when(
    "the user dimensions the Centerline and the regular reference, accepts the new diameter-style d0 at 8 mm"
)]
fn dimension_and_accept_d0_at_8mm(world: &mut BddWorld) {
    dimension_pair(world);
    annotation::type_value(world, "8");
    annotation::shown(world, &["8"]);
    size_is_diameter(world);
}

#[when("the user exits General Dimension and measures both curves")]
fn exit_dimension_and_measure_both(world: &mut BddWorld) {
    round_tool::leave(world);
    measure_pair(world);
}

#[then("the same curves measure 15.000 mm and 10.000 mm")]
fn curves_measure_15_and_10(world: &mut BddWorld) {
    line_tool::is_long(world, UPPER, 15.0);
    line_tool::is_long(world, LOWER, 10.0);
}

#[then("their lengths are 15.000 mm and 10.000 mm")]
fn curves_measure_15_and_10_2(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 15.000 mm", "Length 10.000 mm"]);
}

#[then("their gap measures 4.000 mm")]
fn gap_measures_4mm(world: &mut BddWorld) {
    pair_measures(world, "4.000");
}

#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` has been opened and closed")]
fn saved_diameter_opened_and_closed(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/centerline/saved-diameter-8mm.opd");
    annotation::shown(world, &["8"]);
}

#[when("the user reopens the same part in this session and edits Sketch1")]
fn reopen_same_part_and_edit_sketch1(world: &mut BddWorld) {
    close_and_reopen(world, "Sketch1");
}

#[when("the user inspects the upper line context menu")]
fn inspect_upper_line_context_menu(world: &mut BddWorld) {
    let upper = line_tool::curve(world, UPPER);
    curve_format::open_menu(world, upper);
}

#[then("Centerline is checked")]
fn centerline_is_checked(world: &mut BddWorld) {
    curve_format::row_is_checked(world, CENTERLINE);
}

#[when("the user close Measure and reopen the diameter-style annotation using General Dimension")]
fn close_measure_and_reopen_d0(world: &mut BddWorld) {
    measure_tool::close(world);
    annotation::note_shape(world);
    round_tool::reopen(world, "8");
}

#[then("Ready returns without a dimension edit")]
fn ready_returns_without_dimension_edit(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shape_unmoved(world);
    annotation::shown(world, &["8"]);
}

#[given("the user has measured the endpoints of the regular left rectangle edge")]
fn measured_left_edge_endpoints(world: &mut BddWorld) {
    let rows = measure_left_ends(world);
    world.sketch.kv.insert(ENDS_BEFORE.into(), rows);
    measure_tool::close(world);
}

#[given("Show All Constraints is active")]
fn show_all_constraints_active(world: &mut BddWorld) {
    ops::tap_key(world, "F8");
    expect::constraint_glyphs(world, true);
}

#[when("the user convert that edge to Centerline and measure both endpoints again")]
fn convert_left_edge_and_measure_endpoints(world: &mut BddWorld) {
    convert_left_edge(world);
    let rows = measure_left_ends(world);
    world.sketch.kv.insert(ENDS_AFTER.into(), rows);
}

#[then("both displayed XYZ positions and the 7.150 mm separation match")]
fn displayed_xyz_and_separation_match(world: &mut BddWorld) {
    let rows = |name: &str| world.sketch.kv.get(name).cloned();
    assert_eq!(
        rows(ENDS_AFTER),
        rows(ENDS_BEFORE),
        "Measure rows of the ends"
    );
    measure_tool::reports(world, &["Minimum Distance 7.150 mm"]);
}

#[then("the visible constraint glyphs and 20 dimensions needed remain")]
fn visible_glyphs_and_20_dof_remain(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
    expect::dimensions_needed(world, 20);
}

#[given("the user has calculated Region Properties for the closed rectangle as Sketch Loop1")]
fn calculated_region_properties_loop1(world: &mut BddWorld) {
    calculate_rectangle(world);
    area_remains_61_35(world);
    perimeter_remains_31_461(world);
}

#[given("the user has closed Region Properties")]
fn closed_region_properties(world: &mut BddWorld) {
    round_tool::leave(world);
    expect::panel_open(world, &["Region Properties"], false);
}

#[when("the user convert only its left edge to Centerline")]
fn convert_only_left_edge_to_centerline(world: &mut BddWorld) {
    convert_left_edge(world);
}

#[when("the user select the same interior and calculate Region Properties")]
fn select_same_interior_and_calculate_region(world: &mut BddWorld) {
    calculate_rectangle(world);
}

#[then("Sketch Loop1 remains accepted")]
fn sketch_loop1_remains_accepted(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch Loop1"]);
}

#[then("the area remains 61.35 square millimeters")]
fn area_remains_61_35(world: &mut BddWorld) {
    let area = shown_area(world);
    assert!(
        (area - 61.35).abs() < 0.005,
        "area: expected 61.35 mm^2 with two decimals, got {area}"
    );
}

#[then("the perimeter remains 31.461 mm")]
fn perimeter_remains_31_461(world: &mut BddWorld) {
    expect::text_shown(world, &["perimeter 31.461 mm"]);
}

#[given("the separate Construction circle has a grounded center and a driving 3 mm radius")]
fn construction_circle_grounded_3mm_radius(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 3.0);
    curve_format::circle_is_broken(world, true);
}

#[given("the circle is selected")]
fn construction_circle_is_selected(world: &mut BddWorld) {
    pick::click(world, Target::CirclePerimeter);
    expect::selected(world, 1);
    annotation::note_shape(world);
}

#[when("the user open its context menu")]
fn open_circle_context_menu(world: &mut BddWorld) {
    let entities = ops::active_sketch_entities(world);
    let has_circle = entities.iter().any(|e| e.kind == "circle");
    let has_spline = entities
        .iter()
        .any(|e| e.kind.to_ascii_lowercase().contains("spline"));
    if has_spline && !has_circle {
        super::super::splines_ellipse_group::spline_draw::right_click_curve(world);
        return;
    }
    curve_format::open_menu(world, Target::CirclePerimeter);
}

#[then("Construction is checked and Remove Fix Constraints is offered")]
fn construction_checked_and_remove_fix_offered(world: &mut BddWorld) {
    curve_format::row_is_checked(world, "Construction");
    curve_format::row_is_offered(world, "Remove Fix Constraints");
}

#[then("no Centerline marking-menu command is displayed in this menu")]
fn no_centerline_in_circle_menu(world: &mut BddWorld) {
    curve_format::row_is_absent(world, CENTERLINE);
}

#[then("the menu closes without changing the circle")]
fn menu_closes_without_changing_circle(world: &mut BddWorld) {
    expect::menu_open(world, false);
    annotation::shape_unmoved(world);
    curve_format::circle_is_broken(world, true);
}

#[given("the user exits the command, selects the top edge and chooses Centerline")]
fn exit_select_top_and_centerline(world: &mut BddWorld) {
    curve_format::convert_top_edge(world, CENTERLINE);
    ops::tap_key(world, "F8");
    expect::constraint_glyphs(world, true);
}

#[given("the Parallel glyph, dimension text and centerline body are independently pickable")]
fn parallel_dimension_and_body_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the top edge's Parallel glyph without a modifier")]
fn click_top_parallel_glyph(world: &mut BddWorld) {
    pick::click_glyph(world, "Parallel constraint", Some(Side::Top));
}

#[then("both related edges are highlighted")]
fn both_related_edges_highlighted(world: &mut BddWorld) {
    // The glyph below the pointer shows its geometry in green. The top edge was selected before the
    // click on the glyph, and it keeps the color of the selection.
    relation_checks::edges_are_green(world, [Side::Bottom]);
    pick::target_has_selection_color(world, Target::Edge(Side::Top), true);
}

#[when("the user clicks the top edge's length dimension text without a modifier")]
fn click_top_length_dimension_text(world: &mut BddWorld) {
    pick::click(world, Target::DimensionText);
}
