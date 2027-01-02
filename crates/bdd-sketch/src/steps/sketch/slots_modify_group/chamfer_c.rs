// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_c) Cucumber steps (#4306).

use super::{
    boundary,
    chamfer_tool::{self, ANGLE, DISTANCE, SECOND},
    common,
    fillet_b::rect_edge_mid,
};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user reopen Chamfer and choose two-distance mode")]
fn when_reopen_two_distance(world: &mut BddWorld) {
    chamfer_tool::open(world);
    chamfer_tool::choose_method(world, &[(SECOND, "2")]);
}

#[when("the user set Distance1 to 1 with Distance2 at 2 mm")]
fn when_set_d1_1_d2_2(world: &mut BddWorld) {
    chamfer_tool::enter(world, &[(DISTANCE, "1"), (SECOND, "2")]);
}

#[when("the user select only the top edge then press Escape")]
fn when_select_top_then_escape(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let top = rect_edge_mid(world, "top");
    pick::click(world, Target::At(top));
    common::tap_key_step(world, "Escape");
}

#[then("the corner remains square")]
fn then_corner_remains_square(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("two-distance mode and the values 1 and 2 are retained")]
fn then_two_distance_1_2_retained(world: &mut BddWorld) {
    expect::widget_checked(world, &[chamfer_tool::TWO_DISTANCES], true);
    panel_checks::number_is(world, "Distance", 1.0);
    panel_checks::number_is(world, "Second distance", 2.0);
}

#[given("Chamfer is open in two-distance mode with values 1 and 2 mm")]
fn given_chamfer_two_distance_1_2(world: &mut BddWorld) {
    let sizes = [(DISTANCE, "1"), (SECOND, "2")];
    chamfer_tool::open(world);
    chamfer_tool::choose_method(world, &sizes);
    chamfer_tool::enter(world, &sizes);
}

#[when("the user select the top edge first and left edge second")]
fn when_select_top_first_left_second(world: &mut BddWorld) {
    chamfer_tool::click_edges(world, "top", "left");
}

#[then("a diagonal replaces the upper-left corner immediately")]
fn then_diagonal_replaces_upper_left(world: &mut BddWorld) {
    trace::has_more(world, "line", 1);
}

#[then("the diagonal and distance annotations remain")]
fn then_diagonal_and_distance_annotations_remain(world: &mut BddWorld) {
    trace::has_more(world, "line", 1);
    annotation::shown(world, &["1", "2"]);
}

#[when("the user measure the diagonal as a Curve")]
fn when_measure_diagonal(world: &mut BddWorld) {
    chamfer_tool::measure_diagonal(world);
}

#[then("its length is 2.236 mm")]
fn then_diagonal_length_2236(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["2.236 mm"]);
}

#[when("the user also select the adjacent horizontal edge")]
fn when_select_adjacent_horizontal_in_measure(world: &mut BddWorld) {
    let top = chamfer_tool::on_edge(world, "top");
    pick::click(world, top);
}

#[then("its length is 4.000 mm and the pair angle is 116.57 degrees")]
fn then_top_len_4_angle_11657(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["4.000 mm"]);
    measure_tool::reports_parts(world, &["116.57"]);
}

#[then("minimum distance is 0.000 mm and maximum distance is 5.385 mm")]
fn then_min_0_max_5385(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000 mm", "5.385 mm"]);
}

#[when("the user close Measure and undo then redo")]
fn when_close_measure_undo_redo(world: &mut BddWorld) {
    // The next step sees only the last state, thus this step sees the corner between the two.
    boundary::close_report(world);
    common::undo_step(world);
    trace::is_reverted(world);
    common::redo_step(world);
}

#[then("the square and diagonal corner outlines appear respectively")]
fn then_diagonal_restored_after_redo(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("the earlier upper-right fillet remains")]
fn then_upper_right_fillet_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("the user open Chamfer and select the distance-and-angle method")]
fn when_open_chamfer_distance_angle(world: &mut BddWorld) {
    chamfer_tool::open(world);
    chamfer_tool::choose_method(world, &[(ANGLE, "30")]);
}

#[when("the user retain Distance 2 mm and enter Angle 30 one character at a time")]
fn when_retain_2mm_enter_angle_30(world: &mut BddWorld) {
    panel_checks::number_is(world, DISTANCE, 2.0);
    chamfer_tool::enter(world, &[(ANGLE, "30")]);
}

#[when("the user select the top edge followed by the right edge")]
fn when_select_top_then_right(world: &mut BddWorld) {
    chamfer_tool::click_edges(world, "top", "right");
}

#[then("a diagonal replaces the upper-right corner immediately")]
fn then_diagonal_replaces_upper_right(world: &mut BddWorld) {
    trace::has_more(world, "line", 1);
}

#[then("the Chamfer dialog remains open with distance and angle annotations visible")]
fn then_chamfer_open_with_distance_and_angle(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
    annotation::shown(world, &["2", "30.00"]);
}

#[when("the user press Escape with the point chooser visible")]
fn when_escape_with_point_chooser(world: &mut BddWorld) {
    pick::chooser_open(world);
    common::tap_key_step(world, "Escape");
}

#[then("the chooser disappears and the Chamfer dialog remains visible")]
fn then_chooser_gone_dialog_visible(world: &mut BddWorld) {
    pick::chooser_closed(world);
    expect::panel_open(world, &["Chamfer"], true);
}

#[then("the square corner is restored and the new annotations disappear")]
fn then_square_corner_and_annotations_gone(world: &mut BddWorld) {
    trace::is_reverted(world);
    annotation::absent(world, "30.00");
}

#[given("Chamfer is open in single-distance mode")]
#[given("Chamfer is open in single-distance mode on the square lower-right corner")]
fn given_chamfer_single_mode(world: &mut BddWorld) {
    chamfer_tool::open(world);
}

#[when("the user replace the distance with 0")]
fn when_replace_distance_0(world: &mut BddWorld) {
    chamfer_tool::enter(world, &[(DISTANCE, "0")]);
}

#[then("the value is red")]
fn then_value_is_red(world: &mut BddWorld) {
    // Polygon uses the same words for its number of sides.
    let field = ["Distance", "Sides"]
        .into_iter()
        .find(|name| world.find_widget(name).is_ok());
    expect::red_text(world, field.unwrap_or("Distance"));
}

#[when("the user select the left and bottom source edges")]
fn when_select_left_and_bottom(world: &mut BddWorld) {
    chamfer_tool::click_edges(world, "left", "bottom");
}

#[then("a warning states The expression evaluates out of the expected range")]
fn then_range_warning_shown(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["The expression evaluates out of the expected range"],
    );
}

#[then("no new diagonal is visible")]
fn then_no_new_diagonal(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the user dismiss the warning")]
fn when_dismiss_warning(world: &mut BddWorld) {
    common::click_ui(world, "OK");
}

#[then("0 is selected in the distance field")]
fn then_zero_selected_in_distance(world: &mut BddWorld) {
    expect::field_value(world, DISTANCE, "0");
    widget_state::has_focus(world, DISTANCE);
}

#[when("the user type 1 and select the edges again")]
fn when_type_1_and_reselect(world: &mut BddWorld) {
    chamfer_tool::enter(world, &[(DISTANCE, "1")]);
    chamfer_tool::click_edges(world, "left", "bottom");
}

#[then("a diagonal replaces the corner")]
fn then_diagonal_replaces_corner(world: &mut BddWorld) {
    trace::has_more(world, "line", 1);
}

#[given(
    regex = r"^a copy of `fixtures/cad/(centerline|sketch-chamfer)/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_chamfer_fixture(world: &mut BddWorld, folder: String, fixture: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/{}/{}.opd", folder, fixture));
}
