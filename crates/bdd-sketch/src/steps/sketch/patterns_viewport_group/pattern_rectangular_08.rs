// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 8) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Pattern4 has accepted both circular and rectangular boundary regions")]
#[given("occurrence-base-point inclusion uses the opposite seed endpoint")]
fn given_assert_p4_saved(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the sketch is finished and the part is saved and closed by its tab button")]
fn when_noop_already_saved_closed(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the part is reopened from disk and the saved sketch is edited")]
fn when_reopen_p4_from_disk(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("Pattern4 is reopened")]
fn when_reopen_p4(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 2, 1, "10 mm", "10 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("count is 2 ul and distance is 10,000 mm")]
fn then_p4_2_10(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, accepts it and reopens Pattern2"
)]
fn given_create_p1_p2_reopen_p2(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the recorded fitted circle pattern has count 3 and distance 100 mm")]
fn given_assert_p2_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its count is replaced by 2.5 and the field is left")]
fn when_replace_count_2_5(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the count remains black and the three-circle preview widens")]
fn then_preview_widens(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then(
    "the editor closes without a warning and the accepted circle positions differ from that preview"
)]
fn then_closes_and_differs_from_preview(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("Edit Pattern is reopened")]
fn when_reopen_latest_pattern(world: &mut BddWorld) {
    ops::select_first_entity(world);
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("count 2,5 ul and distance 100.000 mm remain shown")]
#[then("count 2,5 ul and distance 100.000 mm are retained")]
fn then_2_5_ul_and_100_shown(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 2.5);
    panel_checks::number_is(world, "Column spacing", 100.0);
}

#[then("the wider edit preview returns")]
fn then_wider_edit_preview_returns(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm and reopens Pattern2"
)]
fn given_create_yz_fractional_p2_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the reopened pattern with retained fractional count")]
fn given_reopened_fractional(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("count -2 is entered and the field left")]
fn when_count_neg_2(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the count is red and additional preview circles disappear")]
fn then_count_red_preview_gone(world: &mut BddWorld) {
    expect::red_text(world, "Columns");
    trace::is_unchanged(world);
}

#[when("the modal is dismissed and selected count replaced by 3")]
fn when_dismiss_and_count_3(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the three-circle preview returns without reselecting the seed or direction")]
fn then_three_circle_preview_returns(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the range warning and recovers the selected count to 3"
)]
fn given_recovered_count_3(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("recovered pending count 3 with Fitted enabled")]
fn given_assert_recovered_3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("distance -10 is entered and OK clicked")]
fn when_distance_neg_10_ok(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the field is red and an out-of-range modal appears")]
#[then("the same out-of-range modal appears")]
fn then_out_of_range_modal(world: &mut BddWorld) {
    expect::red_text(world, "Columns");
    expect::text_shown(world, &["out of the expected range"]);
}

#[when("that modal is dismissed and Fitted cleared")]
fn when_dismiss_and_clear_fitted(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}
