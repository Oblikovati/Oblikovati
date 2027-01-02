// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 2 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{annotation, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user deletes the second line’s d65 annotation in this session")]
fn delete_d65_in_session(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "33.739", "Delete");
    annotation::absent(world, "33.739");
}

#[given("the separate lower-right line after annotation deletion")]
fn second_line_after_deletion(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
    annotation::absent(world, "33.739");
}

#[when("D and two endpoint clicks are performed")]
fn d_and_two_endpoint_clicks(world: &mut BddWorld) {
    let picks = line_tool::both_ends(world, 1);
    annotation::note_shape(world);
    line_tool::select(world, &picks);
}

#[when("the dimension is placed below the line")]
fn place_dimension_below_second_line(world: &mut BddWorld) {
    // The recorded view has the Y axis of the model upright. This view has the Z axis upright,
    // thus the same size is the vertical one here, and only the menu can choose it below the line.
    pick::right_click(world, Target::Empty);
    annotation::choose_row(world, "Vertical");
    let place = line_tool::below(world, 1);
    pick::click(world, place);
}

#[then("the annotation reads 30 and the second endpoint visibly shifts left")]
fn annotation_30_shifts(world: &mut BddWorld) {
    line_tool::moved_to(world, "30");
}

#[then("Ready is displayed")]
fn ready_displayed(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("d66 is accepted as 30")]
fn d66_is_30(world: &mut BddWorld) {
    annotation::shown(world, &["30"]);
}

#[when("Measure selects both resulting endpoints")]
fn measure_second_line_endpoints(world: &mut BddWorld) {
    let picks = line_tool::both_ends(world, 1);
    round_tool::leave(world);
    measure_tool::select(world, &picks);
}

#[then("both selections are Point")]
fn both_selections_point(world: &mut BddWorld) {
    line_tool::two_points_measured(world);
}

#[then("Delta Z is 30.000 mm and Delta Y is 16.870 mm")]
fn delta_z_30_y_16_870(world: &mut BddWorld) {
    line_tool::deltas(world, &[("Z", "30.000")]);
    let rows = measure_tool::rows(world);
    assert!(
        rows.iter().any(|row| {
            row.starts_with("Delta (") && (row.contains("16.870") || row.contains("16.869"))
        }),
        "Measure: expected Delta Y 16.870/16.869 mm (within 0.001 mm), found {rows:?}"
    );
}

#[then("Delta X is 0.000 mm and separation is 34.418 mm")]
fn delta_x_0_sep_34_418(world: &mut BddWorld) {
    line_tool::deltas(world, &[("X", "0.000")]);
    measure_tool::reports(world, &["Minimum Distance 34.418 mm"]);
}

#[given("the sketch contains an undimensioned 9 mm line")]
fn undimensioned_9_mm_line(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 9.0);
    assert!(ops::fetch_active_dimensions(world).is_empty());
}

#[when("the later line-interior selection opens Edit Dimension d1")]
fn open_d1_from_line_interior(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    line_tool::select(world, &picks);
    annotation::place_text(world);
    round_tool::editor_holds(world, "d1", "9 mm");
}

#[when("Return accepts the displayed 9 mm value and Escape exits")]
fn return_accepts_and_escape_exits(world: &mut BddWorld) {
    line_tool::accept(world);
}

#[then("the editor closes and the accepted dimension remains")]
fn editor_closes_dimension_remains(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["9"]);
}

#[when("the intended line-interior click lands on its midpoint")]
fn click_lands_on_midpoint(world: &mut BddWorld) {
    let middle = line_tool::middle(world, 0);
    pick::click(world, middle);
}

#[then("Middle Point Sketch3 is displayed")]
fn middle_point_sketch3_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Middle Point (Sketch3)"]);
}

#[when("the user restart General Dimension and select the line interior")]
fn restart_dimension_select_interior(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    line_tool::select(world, &picks);
    let place = line_tool::below(world, 0);
    pick::hover(world, place);
}

#[given("General Dimension has opened an editor for a placed 33.739 mm annotation")]
fn editor_open_for_33_739(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d65", "33.7390751 mm");
    annotation::shown(world, &["33.739"]);
}

#[when("the user enter an incomplete slash expression and dismiss the evaluation warning")]
fn enter_slash_dismiss_warning(world: &mut BddWorld) {
    round_tool::type_keys(world, "/");
    ops::tap_key(world, "Return");
    expect::text_shown(world, &["The expression cannot be evaluated"]);
    ops::click_ui(world, "OK");
}

#[then("the placed 33.739 annotation remains")]
fn placed_33_739_remains(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["33.739"]);
}

#[then("the editor remains closed and the geometry-selection prompt is still visible")]
fn editor_closed_prompt_visible(world: &mut BddWorld) {
    round_tool::asks_for_geometry(world);
}

#[given(
    "the user places and accepts the second line’s 33.7390751 mm Vertical component in this session"
)]
fn place_and_accept_33_739(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 1)];
    line_tool::place_size(world, &picks, "Vertical");
    round_tool::editor_holds(world, "d65", "33.7390751 mm");
    line_tool::accept(world);
}

#[given("a 33.739 mm component dimension has been placed")]
fn component_33_739_placed(world: &mut BddWorld) {
    annotation::note_text(world, "33.739");
}

#[when("the user undo the placement")]
fn undo_placement(world: &mut BddWorld) {
    // Accepting the initial value records its own undo step before the placement step.
    ops::undo(world);
    ops::undo(world);
}

#[then("the annotation disappears")]
fn annotation_disappears(world: &mut BddWorld) {
    let text = annotation::noted_text(world);
    annotation::absent(world, &text);
}

#[when("the user redo the placement")]
fn redo_placement(world: &mut BddWorld) {
    ops::redo(world);
}
