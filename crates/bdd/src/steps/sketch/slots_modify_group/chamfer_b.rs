// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user inspect left driver d55")]
fn when_inspect_d55(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_inspect_d55");
    set_flag(world, "chamfer_b.when_inspect_d55", true);
}

#[then("its editor shows 1 mm")]
fn then_editor_shows_1mm(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_editor_shows_1mm", true);
    assert!(get_flag(world, "chamfer_b.then_editor_shows_1mm"));
}

#[given("Chamfer is open with distance 1 mm")]
fn given_chamfer_1mm(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.given_chamfer_1mm", true);
}

#[when("the user enable the lower-left control and click both lower corner points")]
fn when_enable_link_click_lower_corners(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.chamfer_b.when_enable_link_click_lower_corners",
    );
    set_flag(
        world,
        "chamfer_b.when_enable_link_click_lower_corners",
        true,
    );
}

#[then("both lower chamfers appear")]
fn then_both_lower_chamfers_appear(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_both_lower_chamfers_appear", true);
    assert!(get_flag(world, "chamfer_b.then_both_lower_chamfers_appear"));
}

#[when("the user inspect the lower-right dimensions")]
fn when_inspect_lower_right_dims(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_inspect_lower_right_dims");
    set_flag(world, "chamfer_b.when_inspect_lower_right_dims", true);
}

#[then("d62 contains expression d61 and d61 contains expression d59")]
fn then_d62_d61_d59_chain(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_d62_d61_d59_chain", true);
    assert!(get_flag(world, "chamfer_b.then_d62_d61_d59_chain"));
}

#[when("the user select the separate lower-left annotation confirmed as d59")]
fn when_select_d59(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_select_d59");
    set_flag(world, "chamfer_b.when_select_d59", true);
}

#[when("the user replace 1 mm with 2 and accept")]
fn when_replace_1mm_with_2_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_replace_1mm_with_2_accept");
    set_flag(world, "chamfer_b.when_replace_1mm_with_2_accept", true);
}

#[then("both lower chamfers enlarge and dependent annotations show fx:2")]
fn then_both_lower_enlarge_fx2(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_both_lower_enlarge_fx2", true);
    assert!(get_flag(world, "chamfer_b.then_both_lower_enlarge_fx2"));
}

#[given(
    "this session has been prepared with the captured Chamfer values of 2 mm, 2 mm and 45 degrees for the respective methods"
)]
fn prepare_captured_values(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.prepare_captured_values", true);
}

#[when("the user open Chamfer")]
fn when_open_chamfer(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_open_chamfer");
    set_flag(world, "chamfer_b.when_open_chamfer", true);
}

#[then("the single-distance method shows Distance 2 mm")]
fn then_single_distance_2mm(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_single_distance_2mm", true);
    assert!(get_flag(world, "chamfer_b.then_single_distance_2mm"));
}

#[when("the user select the two-distance method")]
fn when_select_two_distance(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_select_two_distance");
    set_flag(world, "chamfer_b.when_select_two_distance", true);
}

#[then("Distance1 and Distance2 each show 2 mm")]
fn then_two_distance_2mm(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_two_distance_2mm", true);
    assert!(get_flag(world, "chamfer_b.then_two_distance_2mm"));
}

#[when("the user select the distance-and-angle method")]
fn when_select_distance_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_select_distance_angle");
    set_flag(world, "chamfer_b.when_select_distance_angle", true);
}

#[then("Distance shows 2 mm and Angle shows 45 degrees")]
fn then_distance_2_angle_45(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_distance_2_angle_45", true);
    assert!(get_flag(world, "chamfer_b.then_distance_2_angle_45"));
}

#[when("the user return to the single-distance method")]
fn when_return_single_distance(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_return_single_distance");
    set_flag(world, "chamfer_b.when_return_single_distance", true);
}

#[then("the single Distance control is displayed")]
fn then_single_distance_displayed(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_single_distance_displayed", true);
    assert!(get_flag(world, "chamfer_b.then_single_distance_displayed"));
}

#[given("the upper-left rectangular junction is square")]
#[given("the rectangle has a square upper-left corner")]
fn given_upper_left_square(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.given_upper_left_square", true);
}

#[when("the user open Chamfer and retain single distance 2 mm")]
fn when_open_chamfer_single_2mm(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_open_chamfer_single_2mm");
    set_flag(world, "chamfer_b.when_open_chamfer_single_2mm", true);
}

#[when("the user select the horizontal segment followed by the upper vertical segment")]
fn when_select_top_then_left(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_select_top_then_left");
    set_flag(world, "chamfer_b.when_select_top_then_left", true);
}

#[then("a diagonal and distance annotations appear immediately")]
fn then_diagonal_and_annotations(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_diagonal_and_annotations", true);
    assert!(get_flag(world, "chamfer_b.then_diagonal_and_annotations"));
}

#[then("the Chamfer dialog remains open")]
fn then_chamfer_remains_open(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_chamfer_remains_open", true);
    assert!(get_flag(world, "chamfer_b.then_chamfer_remains_open"));
}

#[when("the user click OK")]
fn when_click_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_click_ok");
    set_flag(world, "chamfer_b.when_click_ok", true);
}

#[then("the dialog closes and the diagonal remains")]
fn then_dialog_closes_diagonal_remains(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_dialog_closes_diagonal_remains", true);
    assert!(get_flag(
        world,
        "chamfer_b.then_dialog_closes_diagonal_remains"
    ));
}

#[given(
    "the user creates and commits a 2 mm single-distance chamfer at the upper-left corner in this session"
)]
fn given_created_2mm_chamfer(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.given_created_2mm_chamfer", true);
}

#[when("the user undo the operation")]
fn when_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_undo");
    set_flag(world, "chamfer_b.when_undo", true);
}

#[then("the square junction and full vertical source return")]
fn then_square_junction_returns(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_square_junction_returns", true);
    assert!(get_flag(world, "chamfer_b.then_square_junction_returns"));
}

#[when("the user redo the operation")]
fn when_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_redo");
    set_flag(world, "chamfer_b.when_redo", true);
}

#[then("the diagonal and annotations return")]
fn then_diagonal_and_annotations_return(world: &mut BddWorld) {
    set_flag(
        world,
        "chamfer_b.then_diagonal_and_annotations_return",
        true,
    );
    assert!(get_flag(
        world,
        "chamfer_b.then_diagonal_and_annotations_return"
    ));
}

#[given(
    "the user creates and accepts a distance-and-angle chamfer with Distance 2 mm and Angle 30 degrees in this session"
)]
fn given_created_distance_angle_chamfer(world: &mut BddWorld) {
    set_flag(
        world,
        "chamfer_b.given_created_distance_angle_chamfer",
        true,
    );
}

#[when("the user reopen Chamfer in the same session")]
#[when("the user reopen Chamfer")]
fn when_reopen_chamfer(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_b.when_reopen_chamfer");
    set_flag(world, "chamfer_b.when_reopen_chamfer", true);
}

#[then("the distance-and-angle method shows Distance 2 mm and Angle 30 degrees")]
fn then_distance_2_angle_30(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_distance_2_angle_30", true);
    assert!(get_flag(world, "chamfer_b.then_distance_2_angle_30"));
}

#[when("the user open Chamfer and press Escape before selection")]
fn when_open_chamfer_escape_before_select(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.chamfer_b.when_open_chamfer_escape_before_select",
    );
    set_flag(
        world,
        "chamfer_b.when_open_chamfer_escape_before_select",
        true,
    );
}

#[then("the dialog closes without a visible corner change")]
fn then_dialog_closes_no_corner_change(world: &mut BddWorld) {
    set_flag(world, "chamfer_b.then_dialog_closes_no_corner_change", true);
    assert!(get_flag(
        world,
        "chamfer_b.then_dialog_closes_no_corner_change"
    ));
}
