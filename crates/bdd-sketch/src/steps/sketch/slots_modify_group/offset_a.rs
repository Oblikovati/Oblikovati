// SPDX-License-Identifier: GPL-2.0-only
//! Offset of a circle (#4306, #4430): the position by pointer, the typed distance, and the switches.

use super::{
    common,
    offset_tool::{self, CONSTRAIN, TARGET},
};
use crate::steps::{
    expect,
    sketch::{
        dimensions_group::annotation,
        measure_tool,
        pick::{self, Target},
        trace,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The place in the scenario state for the center that Measure shows for the outer circle.
const OUTER_CENTER: &str = "offset_outer_center";
/// Pixels for each millimeter in the view with the menu.
const MENU_VIEW: f64 = 20.0;
const CENTER_ROW: &str = "Center Point ";

#[given(
    regex = r"^a copy of `(fixtures/cad/sketch-offset/[^`]+\.opd)` is open with Sketch1 being edited in FRONT view$"
)]
fn open_sketch_offset_front(world: &mut BddWorld, relative: String) {
    common::open_fixture_on_sketch(world, &relative, "Sketch1");
    common::set_view_orientation(world, "FRONT");
}

#[given("the user opens Offset and enables Loop Select and Constrain Offset")]
fn open_offset_enable_both(world: &mut BddWorld) {
    offset_tool::open(world);
    for name in [offset_tool::LOOP_SELECT, CONSTRAIN] {
        offset_tool::set_switch(world, name, true);
    }
    offset_tool::asks_for_source(world);
}

#[given("the source circle has center (-20, 0) mm and radius 6 mm")]
#[given("the circle has a displayed radius of 6.000 mm")]
#[given("an editable sketch contains the observed circle of displayed radius 6.000 mm")]
fn verify_source_circle_6mm(world: &mut BddWorld) {
    offset_tool::has_source_circle(world);
}

#[given("a separate outward placement target is at (-10.0433, 0) mm in sketch coordinates")]
fn verify_outward_target(world: &mut BddWorld) {
    let rows = common::active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point");
    let mut places = points.flat_map(common::entity_points_cm);
    let is_target = |[x, y]: [f64; 2]| (x - TARGET[0]).hypot(y - TARGET[1]) < trace::SAME_CM;
    assert!(places.any(is_target), "expected a point at {TARGET:?} cm");
}

#[when("the user selects the circle and opens the context menu outside it")]
fn select_circle_open_menu_outside(world: &mut BddWorld) {
    // The menu is wide, thus the circle must be larger than the menu.
    let (center, _) = offset_tool::circles(world)[0];
    pick::look_at_scale(world, center, MENU_VIEW);
    offset_tool::select(world, Target::CirclePerimeter);
    pick::hover(world, Target::At(TARGET));
    offset_tool::open_menu(world, Target::At(TARGET));
}

#[then("an outward circle preview and the context menu are visible")]
fn outward_preview_and_menu_visible(world: &mut BddWorld) {
    expect::menu_open(world, true);
    offset_tool::circle_is_previewed(world, true);
}

#[then("Loop Select and Constrain Offset are checked")]
#[then("Constrain Offset and Loop Select are checked")]
fn both_offset_options_checked(world: &mut BddWorld) {
    offset_tool::switches_are(world, [true, true]);
}

#[then("the menu closes and the preview remains")]
fn menu_closes_preview_remains(world: &mut BddWorld) {
    expect::menu_open(world, false);
    offset_tool::asks_for_position(world);
    offset_tool::circle_is_previewed(world, true);
}

#[then("Offset ends, the preview disappears and the source circle remains")]
fn offset_ends_preview_gone_source_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    offset_tool::circle_is_previewed(world, false);
    offset_tool::has_source_circle(world);
    trace::is_unchanged(world);
}

#[when("the user invoke Offset, select the circle and place an offset at the target point")]
fn invoke_offset_select_circle_place_target(world: &mut BddWorld) {
    offset_tool::open(world);
    offset_tool::select(world, Target::CirclePerimeter);
    pick::click(world, Target::At(TARGET));
}

#[then("a larger circle appears and Offset requests another source curve")]
#[then("a circle is committed and Offset requests another source curve")]
fn larger_circle_appears_requests_curve(world: &mut BddWorld) {
    trace::has_new(world, "circle", 1);
    let circles = offset_tool::circles(world);
    assert!(
        circles[1].1 > circles[0].1,
        "expected a larger circle, got {circles:?}"
    );
    offset_tool::asks_for_source(world);
}

#[when("the user press Escape and measure the new circle")]
#[when("the user exit Offset and measure the new circle")]
#[when("the user press Escape and measure the inner circle")]
fn exit_offset_and_measure_new_circle(world: &mut BddWorld) {
    offset_tool::measure_circle(world, 1);
    let center = center_row(world);
    world.sketch.kv.insert(OUTER_CENTER.into(), center);
}

fn center_row(world: &BddWorld) -> String {
    let rows = measure_tool::rows(world);
    let center = rows.iter().find(|row| row.starts_with(CENTER_ROW));
    center
        .unwrap_or_else(|| panic!("Measure: expected {CENTER_ROW:?} in {rows:?}"))
        .clone()
}

#[then("its displayed radius is 9.957 mm and its diameter is 19.913 mm")]
fn measure_outer_radius_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 9.957 mm", "Diameter 19.913 mm"]);
}

#[then("its length is 62.560 mm and its sweep is 360.00 degrees")]
fn measure_outer_length_sweep(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 62.560 mm", "Angle 360.00 deg"]);
}

#[then("the outer circle disappears")]
fn outer_circle_disappears(world: &mut BddWorld) {
    trace::went_away(world);
    offset_tool::has_source_circle(world);
}

#[then("the outer circle returns")]
fn outer_circle_returns(world: &mut BddWorld) {
    trace::came_back(world);
    assert_eq!(offset_tool::circles(world).len(), 2, "circles after Redo");
}

#[when("the user undo and measure the source circle")]
fn undo_and_measure_source_circle(world: &mut BddWorld) {
    common::undo_step(world);
    trace::went_away(world);
    offset_tool::measure_circle(world, 0);
}

#[then("its displayed radius is 6.000 mm and its diameter is 12.000 mm")]
fn measure_source_radius_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 6.000 mm", "Diameter 12.000 mm"]);
}

#[then("its displayed center matches the outer circle's center")]
fn source_center_matches_outer(world: &mut BddWorld) {
    let outer = world.sketch.kv.get(OUTER_CENTER).cloned();
    assert_eq!(Some(center_row(world)), outer, "center of the outer circle");
}

#[when("the user selects the circle and turns Constrain Offset off in the context menu")]
fn select_circle_turn_constrain_off(world: &mut BddWorld) {
    offset_tool::select(world, Target::CirclePerimeter);
    offset_tool::set_switch(world, CONSTRAIN, false);
}

#[when("the user reopen the context menu")]
fn reopen_offset_context_menu(world: &mut BddWorld) {
    offset_tool::open_menu(world, Target::Empty);
}

#[then("Constrain Offset is unchecked and Loop Select is checked")]
fn constrain_off_loop_on(world: &mut BddWorld) {
    offset_tool::switches_are(world, [true, false]);
}

#[when("the user dismisses the menu and places an outward offset at the target point")]
fn dismiss_menu_place_outward(world: &mut BddWorld) {
    offset_tool::dismiss_menu(world);
    pick::click(world, Target::At(TARGET));
}

#[when("the user close Measure, undo the new circle and reopen Offset's context menu")]
fn close_measure_undo_reopen_offset_menu(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
    trace::went_away(world);
    offset_tool::open(world);
    offset_tool::open_menu(world, Target::Empty);
}

#[then("Constrain Offset remains unchecked")]
fn constrain_remains_unchecked(world: &mut BddWorld) {
    offset_tool::switches_are(world, [true, false]);
}

#[when("the user enable Constrain Offset and reopen the context menu")]
fn enable_constrain_reopen_menu(world: &mut BddWorld) {
    crate::steps::sketch::curve_format::choose_row(world, CONSTRAIN);
    offset_tool::open_menu(world, Target::Empty);
}

#[when("the user selects the circle and enters 0 as the offset distance")]
fn select_circle_enter_zero(world: &mut BddWorld) {
    offset_tool::select(world, Target::CirclePerimeter);
    offset_tool::type_distance(world, "0");
}

#[then("the input remains red and Offset still requests an offset position")]
fn input_red_offset_requests_position(world: &mut BddWorld) {
    offset_tool::is_red(world, "0");
    offset_tool::is_refused(world);
}

#[then("no modal warning appears")]
fn no_modal_warning(world: &mut BddWorld) {
    offset_tool::no_warning(world);
}

#[when("the user replace the input with 2 mm and press Enter")]
fn replace_input_with_2mm_enter(world: &mut BddWorld) {
    offset_tool::replace_distance(world, "2 mm");
}

#[then("an inner circle and a 2 mm annotation appear")]
fn inner_circle_and_2mm_annotation(world: &mut BddWorld) {
    trace::has_new(world, "circle", 1);
    annotation::shown(world, &["2"]);
}

#[then("Offset requests another source curve")]
fn offset_requests_another_source_curve(world: &mut BddWorld) {
    offset_tool::asks_for_source(world);
}

#[then("its displayed radius is 4.000 mm and its diameter is 8.000 mm")]
fn measure_inner_4mm_8mm(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.000 mm", "Diameter 8.000 mm"]);
}

#[given("the user starts Offset on the 6 mm circle and selects its inward side")]
fn start_offset_6mm_inward(world: &mut BddWorld) {
    offset_tool::open(world);
    offset_tool::select(world, Target::CirclePerimeter);
    point_inside(world);
}

/// Between the center and the curve, thus the result is a smaller circle.
fn point_inside(world: &mut BddWorld) {
    let ([x, y], radius) = offset_tool::circles(world)[0];
    pick::hover(world, Target::At([x + 0.6 * radius, y]));
}

#[given("Offset is active on the observed circle of displayed radius 6.000 mm")]
fn offset_active_on_6mm_circle(world: &mut BddWorld) {
    offset_tool::has_source_circle(world);
    offset_tool::asks_for_position(world);
}

#[given("the inward offset position is being selected")]
fn inward_position_being_selected(world: &mut BddWorld) {
    let distance = expect::number_in_field(world, "Distance");
    assert!(
        (0.0..6.0).contains(&distance),
        "distance to the pointer: got {distance} mm"
    );
}

#[when("the user enter 6 mm and press Enter")]
fn enter_6mm_and_press_enter(world: &mut BddWorld) {
    offset_tool::type_distance(world, "6 mm");
    common::tap_key_step(world, "Return");
}

#[then("Offset continues to request an offset position")]
#[then("Offset requests an offset position")]
#[then("Offset still requests an offset position")]
#[then("the status requests an offset position")]
fn offset_continues_requesting_position(world: &mut BddWorld) {
    offset_tool::asks_for_position(world);
}

#[then("no modal warning or visibly separated circle appears")]
#[then("no modal warning or visibly separated result appears")]
#[then("no modal warning or separated inner result is visible")]
fn no_modal_or_separated_result(world: &mut BddWorld) {
    offset_tool::is_refused(world);
}

#[then("Offset ends and the source circle remains")]
fn offset_ends_source_circle_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    offset_tool::has_source_circle(world);
    trace::is_unchanged(world);
}

#[given("the inward side of the circle is used for offset placement")]
fn inward_side_prepared(world: &mut BddWorld) {
    // The next step moves the pointer; without a source, no side exists yet.
    offset_tool::has_source_circle(world);
}

#[when("the user invoke Offset, select the circle and enter -2")]
fn invoke_offset_select_circle_enter_neg2(world: &mut BddWorld) {
    start_offset_6mm_inward(world);
    offset_tool::type_distance(world, "-2");
}

#[then("-2 is displayed in red")]
fn neg2_displayed_in_red(world: &mut BddWorld) {
    offset_tool::is_red(world, "-2");
}

#[then("the value remains red and Offset continues to request an offset position")]
fn value_remains_red_and_requests_position(world: &mut BddWorld) {
    offset_tool::is_red(world, "-2");
    offset_tool::is_refused(world);
}

#[when("the user replace the value with 7 mm and press Enter")]
fn replace_value_with_7mm_enter(world: &mut BddWorld) {
    offset_tool::replace_distance(world, "7 mm");
}
