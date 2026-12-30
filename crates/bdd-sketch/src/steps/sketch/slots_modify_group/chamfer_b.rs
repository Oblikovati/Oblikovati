// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_b) Cucumber steps (#4306).

use super::{
    chamfer_tool::{self, ANGLE, DISTANCE, SECOND},
    common,
};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user inspect left driver d55")]
fn when_inspect_d55(world: &mut BddWorld) {
    chamfer_tool::edit_named(world, "d55", "1");
}

#[then("its editor shows 1 mm")]
fn then_editor_shows_1mm(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
    expect::text_shown(world, &["1 mm"]);
}

#[given("Chamfer is open with distance 1 mm")]
fn given_chamfer_1mm(world: &mut BddWorld) {
    chamfer_tool::open(world);
    chamfer_tool::enter(world, &[(DISTANCE, "1")]);
}

#[when("the user enable the lower-left control and click both lower corner points")]
fn when_enable_link_click_lower_corners(world: &mut BddWorld) {
    // The panel must have this option. Without it, the step tells which control is missing.
    common::click_ui(world, "Equal");
    chamfer_tool::click_corners(world, "bottom");
}

#[then("both lower chamfers appear")]
fn then_both_lower_chamfers_appear(world: &mut BddWorld) {
    trace::has_more(world, "line", 2);
}

#[when("the user inspect the lower-right dimensions")]
fn when_inspect_lower_right_dims(world: &mut BddWorld) {
    // The fixture has d59; the linked dimensions show the sign for a reference.
    chamfer_tool::edit_named(world, "d62", "fx:1");
}

#[then("d62 contains expression d61 and d61 contains expression d59")]
fn then_d62_d61_d59_chain(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d62", "d61");
    chamfer_tool::edit_named(world, "d61", "fx:1");
    round_tool::editor_holds(world, "d61", "d59");
}

#[when("the user select the separate lower-left annotation confirmed as d59")]
fn when_select_d59(world: &mut BddWorld) {
    round_tool::leave(world);
    chamfer_tool::edit_named(world, "d59", "1");
}

#[when("the user replace 1 mm with 2 and accept")]
fn when_replace_1mm_with_2_accept(world: &mut BddWorld) {
    annotation::type_value(world, "2");
}

#[then("both lower chamfers enlarge and dependent annotations show fx:2")]
fn then_both_lower_enlarge_fx2(world: &mut BddWorld) {
    trace::is_changed(world);
    annotation::shown(world, &["fx:2"]);
}

#[given(
    "this session has been prepared with the captured Chamfer values of 2 mm, 2 mm and 45 degrees for the respective methods"
)]
fn prepare_captured_values(world: &mut BddWorld) {
    let distance = (DISTANCE, "2");
    for sizes in [
        vec![distance, (SECOND, "2")],
        vec![distance, (ANGLE, "45")],
        vec![distance],
    ] {
        chamfer_tool::create(world, &sizes, ["top", "left"]);
        common::undo_step(world);
        trace::is_reverted(world);
    }
}

#[when("the user open Chamfer")]
fn when_open_chamfer(world: &mut BddWorld) {
    chamfer_tool::open(world);
}

#[then("the single-distance method shows Distance 2 mm")]
fn then_single_distance_2mm(world: &mut BddWorld) {
    panel_checks::number_is(world, "Distance", 2.0);
    chamfer_tool::has_no_field(world, &[SECOND, ANGLE]);
}

#[when("the user select the two-distance method")]
fn when_select_two_distance(world: &mut BddWorld) {
    common::click_ui(world, chamfer_tool::TWO_DISTANCES);
}

#[then("Distance1 and Distance2 each show 2 mm")]
fn then_two_distance_2mm(world: &mut BddWorld) {
    panel_checks::number_is(world, "Distance", 2.0);
    panel_checks::number_is(world, "Second distance", 2.0);
}

#[when("the user select the distance-and-angle method")]
fn when_select_distance_angle(world: &mut BddWorld) {
    common::click_ui(world, chamfer_tool::DISTANCE_ANGLE);
}

#[then("Distance shows 2 mm and Angle shows 45 degrees")]
fn then_distance_2_angle_45(world: &mut BddWorld) {
    panel_checks::number_is(world, DISTANCE, 2.0);
    panel_checks::number_is(world, ANGLE, 45.0);
}

#[when("the user return to the single-distance method")]
fn when_return_single_distance(world: &mut BddWorld) {
    common::click_ui(world, chamfer_tool::SINGLE_DISTANCE);
}

#[then("the single Distance control is displayed")]
fn then_single_distance_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance"]);
    chamfer_tool::has_no_field(world, &[SECOND, ANGLE]);
}

#[given("the upper-left rectangular junction is square")]
#[given("the rectangle has a square upper-left corner")]
fn given_upper_left_square(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
}

#[when("the user open Chamfer and retain single distance 2 mm")]
fn when_open_chamfer_single_2mm(world: &mut BddWorld) {
    chamfer_tool::open(world);
    panel_checks::number_is(world, DISTANCE, 2.0);
}

#[when("the user select the horizontal segment followed by the upper vertical segment")]
fn when_select_top_then_left(world: &mut BddWorld) {
    chamfer_tool::click_edges(world, "top", "left");
}

#[then("a diagonal and distance annotations appear immediately")]
fn then_diagonal_and_annotations(world: &mut BddWorld) {
    trace::has_more(world, "line", 1);
    annotation::shown(world, &["2"]);
}

#[then("the Chamfer dialog remains open")]
fn then_chamfer_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
}

#[when("the user click OK")]
fn when_click_ok(world: &mut BddWorld) {
    common::click_ui(world, "OK");
}

#[then("the dialog closes and the diagonal remains")]
fn then_dialog_closes_diagonal_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], false);
    trace::has_more(world, "line", 1);
}

#[given(
    "the user creates and commits a 2 mm single-distance chamfer at the upper-left corner in this session"
)]
fn given_created_2mm_chamfer(world: &mut BddWorld) {
    chamfer_tool::create(world, &[(DISTANCE, "2")], ["top", "left"]);
}

#[when("the user undo the operation")]
fn when_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the square junction and full vertical source return")]
fn then_square_junction_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[when("the user redo the operation")]
fn when_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the diagonal and annotations return")]
fn then_diagonal_and_annotations_return(world: &mut BddWorld) {
    trace::came_back(world);
    annotation::shown(world, &["2"]);
}

#[given(
    "the user creates and accepts a distance-and-angle chamfer with Distance 2 mm and Angle 30 degrees in this session"
)]
fn given_created_distance_angle_chamfer(world: &mut BddWorld) {
    let sizes = [(DISTANCE, "2"), (ANGLE, "30")];
    chamfer_tool::create(world, &sizes, ["top", "left"]);
}

#[when("the user reopen Chamfer in the same session")]
#[when("the user reopen Chamfer")]
fn when_reopen_chamfer(world: &mut BddWorld) {
    chamfer_tool::open(world);
}

#[then("the distance-and-angle method shows Distance 2 mm and Angle 30 degrees")]
fn then_distance_2_angle_30(world: &mut BddWorld) {
    expect::widget_checked(world, &[chamfer_tool::DISTANCE_ANGLE], true);
    panel_checks::number_is(world, "Distance", 2.0);
    panel_checks::number_is(world, "Angle", 30.0);
}

#[when("the user open Chamfer and press Escape before selection")]
fn when_open_chamfer_escape_before_select(world: &mut BddWorld) {
    chamfer_tool::open(world);
    common::tap_key_step(world, "Escape");
}

#[then("the dialog closes without a visible corner change")]
fn then_dialog_closes_no_corner_change(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], false);
    trace::is_unchanged(world);
}
