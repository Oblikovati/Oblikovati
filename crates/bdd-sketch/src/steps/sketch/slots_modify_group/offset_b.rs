// SPDX-License-Identifier: GPL-2.0-only
//! Offset of the closed profile and of single lines (#4306, #4430).

use super::{
    common,
    offset_tool::{self, LOOP_SELECT},
};
use crate::steps::{
    expect,
    sketch::{
        curve_format,
        dimensions_group::annotation,
        measure_tool,
        pick::{self, Target},
        trace,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// Between a side of the tapered profile and the pointer, in centimeters.
const BESIDE: f64 = 0.1;
/// The same for the smaller view of the other fixture: a pointer near a curve snaps to it.
const FAR: f64 = 0.3;
/// Two lengths nearer than this are equal, in centimeters.
const SAME_CM: f64 = 1.0e-4; // tol:test

#[given("the connected profile has an 11 mm right vertical edge")]
#[given("the reconstructed connected profile is visible")]
fn verify_connected_profile(world: &mut BddWorld) {
    let side = offset_tool::right_side(world);
    let length = side[1][1] - side[0][1];
    assert!(
        (length - 1.1).abs() < SAME_CM,
        "right side: expected 1.1 cm, got {length}"
    );
    offset_tool::line_is_visible(world, side, true);
}

#[given(
    "a disposable copy of `fixtures/cad/sketch-offset/tapered-profile.opd` is open with Sketch1 being edited"
)]
fn open_tapered_profile(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-offset/tapered-profile.opd");
}

#[when("the user selects its right vertical edge")]
fn select_right_vertical_edge(world: &mut BddWorld) {
    offset_tool::select_right_side(world);
}

/// Left of the right side, thus in the profile.
fn beside_right_side(world: &BddWorld) -> [f64; 2] {
    let [x, y] = trace::place_on(offset_tool::right_side(world));
    [x - BESIDE, y]
}

#[then("the connected profile previews and Offset requests an offset position")]
fn connected_profile_previews(world: &mut BddWorld) {
    let at = beside_right_side(world);
    pick::hover(world, Target::At(at));
    offset_tool::asks_for_position(world);
    // Both inclined sides go up or down by 3 mm for each 4 mm; their middles tell the full loop.
    inner_line_is_shown(world, true);
}

/// The right side and the lower side of the profile that is [`BESIDE`] in the tapered profile.
fn inner_line_is_shown(world: &mut BddWorld, shown: bool) {
    let [[right, low], [_, high]] = offset_tool::right_side(world);
    let x = right - BESIDE;
    // The offset of a side with the slope 3/4 moves up by 5/4 of the distance.
    let level = |at: f64| low + (at - right) * 0.75 + BESIDE * 1.25;
    let inner_low = level(x);
    let side = [[x, inner_low], [x, high + low - inner_low]];
    offset_tool::line_is_visible(world, side, shown);
    let left = [BESIDE, level(BESIDE)];
    offset_tool::line_is_visible(world, [left, [x, inner_low]], shown);
}

#[when("the user open and dismiss the context menu and type 1")]
fn open_dismiss_menu_type_1(world: &mut BddWorld) {
    offset_tool::open_menu(world, Target::Empty);
    offset_tool::dismiss_menu(world);
    world.type_text("1").expect("type 1");
}

#[then("the command-alias input displays 1")]
fn command_alias_displays_1(world: &mut BddWorld) {
    expect::text_shown(world, &["Command alias input: 1"]);
}

#[then("the preview disappears and the sketch returns to Ready")]
fn preview_disappears_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    inner_line_is_shown(world, false);
    trace::is_unchanged(world);
}

#[when("the user disables Loop Select in the context menu")]
#[when("the user disables Loop Select")]
fn disable_loop_select(world: &mut BddWorld) {
    offset_tool::set_switch(world, LOOP_SELECT, false);
}

#[when("the user select the profile's right vertical edge")]
fn select_profile_right_edge_no_loop(world: &mut BddWorld) {
    let at = offset_tool::on(offset_tool::right_side(world));
    pick::click(world, at);
}

#[then("the prompt requests Continue")]
fn prompt_requests_continue(world: &mut BddWorld) {
    offset_tool::asks_for_continue(world);
}

#[when("the user choose Continue from the marking menu")]
#[when("the user choose Continue")]
fn choose_continue(world: &mut BddWorld) {
    offset_tool::open_menu(world, Target::Empty);
    common::click_ui(world, offset_tool::CONTINUE);
    offset_tool::asks_for_position(world);
}

/// The place for the single line: right of the profile.
fn right_of_profile(world: &BddWorld) -> [f64; 2] {
    let [x, y] = trace::place_on(offset_tool::right_side(world));
    [x + FAR, y]
}

#[then("a single vertical offset line previews")]
fn single_vertical_line_previews(world: &mut BddWorld) {
    let at = right_of_profile(world);
    let side = offset_tool::right_side(world);
    pick::hover(world, Target::At(at));
    offset_tool::line_is_visible(world, side.map(|[x, y]| [x + FAR, y]), true);
    trace::is_unchanged(world);
}

#[when("the user place the line with the pointer and exit Offset")]
fn place_line_with_pointer_exit_offset(world: &mut BddWorld) {
    let at = right_of_profile(world);
    pick::click(world, Target::At(at));
    trace::has_new(world, "line", 1);
    offset_tool::leave(world);
}

#[then("the line remains")]
fn line_remains(world: &mut BddWorld) {
    trace::has_new(world, "line", 1);
}

#[when("the user open Measure and select the new line")]
fn open_measure_select_new_line(world: &mut BddWorld) {
    let new_line = offset_tool::right_side(world);
    measure_tool::select(world, &[offset_tool::on(new_line)]);
}

#[then("its displayed length is 11.000 mm")]
fn displayed_length_11mm(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 11.000 mm"]);
}

#[then("the line disappears")]
fn line_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("the line returns")]
fn line_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[when("the user undo and reopen Offset's context menu")]
fn undo_and_reopen_offset_menu(world: &mut BddWorld) {
    common::undo_step(world);
    trace::went_away(world);
    offset_tool::open(world);
    offset_tool::open_menu(world, Target::Empty);
}

#[then("Loop Select is unchecked and Constrain Offset is checked")]
fn loop_off_constrain_on(world: &mut BddWorld) {
    offset_tool::switches_are(world, [false, true]);
}

#[when("the user enable Loop Select and reopen the menu")]
fn enable_loop_select_reopen_menu(world: &mut BddWorld) {
    curve_format::choose_row(world, LOOP_SELECT);
    offset_tool::open_menu(world, Target::Empty);
    // The next step has its binding in the application area, and that one sees only the command.
    offset_tool::switches_are(world, [true, true]);
}

#[when("the user enter 1 mm in the focused distance field and press Enter")]
fn enter_1mm_focused_field_press_enter(world: &mut BddWorld) {
    offset_tool::type_distance(world, "1 mm");
    common::tap_key_step(world, "Return");
}

#[then("an inner profile is committed and Offset requests another source curve")]
fn inner_profile_committed_requests_curve(world: &mut BddWorld) {
    trace::has_new(world, "line", 4);
    annotation::shown(world, &["1"]);
    offset_tool::asks_for_source(world);
}

#[when("the user exit Offset and measure the inner and source right curves")]
fn exit_offset_measure_inner_and_source_right(world: &mut BddWorld) {
    offset_tool::leave(world);
    let mut upright = offset_tool::upright_lines(world);
    let source = upright.pop().expect("the right side of the source");
    let inner = upright.pop().expect("the right side of the result");
    measure_tool::select(world, &[inner, source].map(offset_tool::on));
}

#[then("their displayed lengths are 10.000 mm and 11.000 mm respectively")]
fn displayed_lengths_10_and_11(world: &mut BddWorld) {
    let rows = measure_tool::rows(world);
    let lengths = rows.iter().filter(|row| row.starts_with("Length "));
    let lengths: Vec<&str> = lengths.map(String::as_str).collect();
    assert_eq!(
        lengths,
        ["Length 10.000 mm", "Length 11.000 mm"],
        "{rows:?}"
    );
}

#[then("their minimum distance is 1.000 mm and their angle is 0.00 degrees")]
fn minimum_distance_1mm_angle_0(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 1.000 mm", "Angle 0.00 deg"]);
}

#[then("the inner profile and its annotation disappear")]
#[then("the trial profile and annotation disappear")]
fn inner_profile_and_annotation_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    annotation::absent(world, "1");
}

#[then("the inner profile and annotation return")]
fn inner_profile_and_annotation_return(world: &mut BddWorld) {
    trace::came_back(world);
    annotation::shown(world, &["1"]);
}

#[when("the user selects its right vertical edge and enters 4 mm")]
fn select_right_edge_enter_4mm(world: &mut BddWorld) {
    offset_tool::select_right_side(world);
    offset_tool::type_distance(world, "4 mm");
}

#[when("the user replace the selected value with 1 mm and press Enter")]
fn replace_selected_with_1mm_enter(world: &mut BddWorld) {
    offset_tool::replace_distance(world, "1 mm");
}

#[when("the user exit Offset and undo")]
fn exit_offset_and_undo(world: &mut BddWorld) {
    offset_tool::leave(world);
    common::undo_step(world);
}

#[given("the sketch contains a horizontal curve and a disconnected diagonal")]
fn verify_horizontal_and_diagonal(world: &mut BddWorld) {
    offset_tool::free_lines(world);
}

#[when("the user select the horizontal curve and then the disconnected diagonal")]
fn select_horizontal_then_diagonal(world: &mut BddWorld) {
    let [level, oblique] = offset_tool::free_lines(world);
    pick::click(world, offset_tool::on(level));
    offset_tool::asks_for_continue(world);
    pick::click(world, offset_tool::on(oblique));
}

#[then("only the horizontal curve is visibly selected")]
fn only_horizontal_selected(world: &mut BddWorld) {
    let [level, oblique] = offset_tool::free_lines(world);
    offset_tool::is_picked(world, level, true);
    offset_tool::is_picked(world, oblique, false);
}

/// The horizontal line, moved up to the pointer.
fn level_preview(world: &BddWorld) -> [[f64; 2]; 2] {
    let [level, _] = offset_tool::free_lines(world);
    level.map(|[x, y]| [x, y + FAR])
}

#[then("a parallel horizontal preview and live distance field appear")]
fn parallel_horizontal_preview_and_hud(world: &mut BddWorld) {
    let preview = level_preview(world);
    pick::hover(world, offset_tool::on(preview));
    offset_tool::line_is_visible(world, preview, true);
    let distance = expect::number_in_field(world, "Distance");
    assert!(
        (distance - FAR * 10.0).abs() < 0.2,
        "distance: got {distance} mm"
    );
}

#[then("the preview disappears without a committed offset")]
fn preview_disappears_no_commit(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let preview = level_preview(world);
    offset_tool::line_is_visible(world, preview, false);
    trace::is_unchanged(world);
}
