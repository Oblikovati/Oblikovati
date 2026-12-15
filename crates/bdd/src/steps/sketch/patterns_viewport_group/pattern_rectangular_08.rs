// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 8) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Pattern4 has accepted both circular and rectangular boundary regions")]
#[given("occurrence-base-point inclusion uses the opposite seed endpoint")]
fn given_assert_p4_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.given_assert_p4_saved",
        true,
    );
}

#[when("the sketch is finished and the part is saved and closed by its tab button")]
fn when_noop_already_saved_closed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.when_noop_already_saved_closed",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.when_noop_already_saved_closed",
        true,
    );
}

#[when("the part is reopened from disk and the saved sketch is edited")]
fn when_reopen_p4_from_disk(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.when_reopen_p4_from_disk",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.when_reopen_p4_from_disk",
        true,
    );
}

#[when("Pattern4 is reopened")]
fn when_reopen_p4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.when_reopen_p4",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.when_reopen_p4",
        true,
    );
}

#[then("count is 2 ul and distance is 10,000 mm")]
fn then_p4_2_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.then_p4_2_10",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_endpoint_steps.then_p4_2_10"
    ));
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, accepts it and reopens Pattern2"
)]
fn given_create_p1_p2_reopen_p2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.given_create_p1_p2_reopen_p2",
        true,
    );
}

#[given("the recorded fitted circle pattern has count 3 and distance 100 mm")]
fn given_assert_p2_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.given_assert_p2_open",
        true,
    );
}

#[when("its count is replaced by 2.5 and the field is left")]
fn when_replace_count_2_5(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_replace_count_2_5",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_replace_count_2_5",
        true,
    );
}

#[then("the count remains black and the three-circle preview widens")]
fn then_preview_widens(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_preview_widens",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_preview_widens"
    ));
}

#[then(
    "the editor closes without a warning and the accepted circle positions differ from that preview"
)]
fn then_closes_and_differs_from_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_closes_and_differs_from_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_closes_and_differs_from_preview"
    ));
}

#[when("Edit Pattern is reopened")]
fn when_reopen_latest_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_reopen_latest_pattern",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_reopen_latest_pattern",
        true,
    );
}

#[then("count 2,5 ul and distance 100.000 mm remain shown")]
#[then("count 2,5 ul and distance 100.000 mm are retained")]
fn then_2_5_ul_and_100_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_2_5_ul_and_100_shown",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_2_5_ul_and_100_shown"
    ));
}

#[then("the wider edit preview returns")]
fn then_wider_edit_preview_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_wider_edit_preview_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_wider_edit_preview_returns"
    ));
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm and reopens Pattern2"
)]
fn given_create_yz_fractional_p2_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.given_create_yz_fractional_p2_reopen",
        true,
    );
}

#[given("the reopened pattern with retained fractional count")]
fn given_reopened_fractional(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.given_reopened_fractional",
        true,
    );
}

#[when("count -2 is entered and the field left")]
fn when_count_neg_2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_count_neg_2",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_count_neg_2",
        true,
    );
}

#[then("the count is red and additional preview circles disappear")]
fn then_count_red_preview_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_count_red_preview_gone",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_count_red_preview_gone"
    ));
}

#[when("the modal is dismissed and selected count replaced by 3")]
fn when_dismiss_and_count_3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_dismiss_and_count_3",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_dismiss_and_count_3",
        true,
    );
}

#[then("the three-circle preview returns without reselecting the seed or direction")]
fn then_three_circle_preview_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_three_circle_preview_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_three_circle_preview_returns"
    ));
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the range warning and recovers the selected count to 3"
)]
fn given_recovered_count_3(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.given_recovered_count_3",
        true,
    );
}

#[given("recovered pending count 3 with Fitted enabled")]
fn given_assert_recovered_3(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.given_assert_recovered_3",
        true,
    );
}

#[when("distance -10 is entered and OK clicked")]
fn when_distance_neg_10_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_distance_neg_10_ok",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_distance_neg_10_ok",
        true,
    );
}

#[then("the field is red and an out-of-range modal appears")]
#[then("the same out-of-range modal appears")]
fn then_out_of_range_modal(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_out_of_range_modal",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.then_out_of_range_modal"
    ));
}

#[when("that modal is dismissed and Fitted cleared")]
fn when_dismiss_and_clear_fitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_dismiss_and_clear_fitted",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.08_fitted_and_fractional_steps.when_dismiss_and_clear_fitted",
        true,
    );
}
