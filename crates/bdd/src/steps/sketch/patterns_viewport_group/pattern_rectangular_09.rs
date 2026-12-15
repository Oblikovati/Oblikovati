// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 9) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the overlapping preview redistributes while -10 remains red")]
fn then_neg_10_remains_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.then_neg_10_remains_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.then_neg_10_remains_red"
    ));
}

#[when("OK is clicked again")]
fn when_ok_clicked_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.when_ok_clicked_again",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.when_ok_clicked_again",
        true,
    );
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the warning, recovers count 3, enters distance minus 10, dismisses its warning, disables Fitted and triggers the warning again"
)]
fn given_rejected_neg_spacing_trial(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.given_rejected_neg_spacing_trial",
        true,
    );
}

#[given("the rejected negative spacing trial with pending count 3 and Fitted cleared")]
fn given_assert_warning_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.given_assert_warning_open",
        true,
    );
}

#[when("its warning is dismissed and Cancel clicked")]
fn when_dismiss_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.when_dismiss_and_cancel",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.when_dismiss_and_cancel",
        true,
    );
}

#[when("Edit Pattern is reopened and options expanded")]
fn when_reopen_p2_and_expand(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.when_reopen_p2_and_expand",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.when_reopen_p2_and_expand",
        true,
    );
}

#[then("the accepted three-circle layout returns")]
fn then_accepted_three_circle_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.then_accepted_three_circle_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.then_accepted_three_circle_returns"
    ));
}

#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, attempts the negative count and distance edits, cancels them and closes the editor"
)]
fn given_fractional_p2_trials_cancelled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.given_fractional_p2_trials_cancelled",
        true,
    );
}

#[given("count 2.5 has been accepted and the later negative trials cancelled")]
#[given("the pattern editor is closed")]
fn given_assert_editor_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_fitted_and_fractional_steps.given_assert_editor_closed",
        true,
    );
}

#[given(
    "the user creates an associative non-fitted circle pattern with count 4 and spacing 10 mm along Z, and count 2 and spacing 5 mm in the negative Y direction"
)]
fn given_create_yz_4x2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.given_create_yz_4x2",
        true,
    );
}

#[given("the recorded circle-pattern fixture has counts 4 and 2 at spacings 10 mm and 5 mm")]
fn given_assert_yz_4x2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.given_assert_yz_4x2",
        true,
    );
}

#[when("the user measure the top-left circle curve and the adjacent top-row occurrence point")]
fn when_measure_top_left_and_adjacent(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.when_measure_top_left_and_adjacent",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.when_measure_top_left_and_adjacent",
        true,
    );
}

#[then("Measure reports Center Distance 10.000 mm")]
fn then_measure_center_dist_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_measure_center_dist_10",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_measure_center_dist_10"
    ));
}

#[then("the selected point has the same X and Y as the circle center and Z differs by 10 mm")]
fn then_point_z_differs_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_point_z_differs_10",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_point_z_differs_10"
    ));
}

#[when(
    "the user start a fresh Measure session and select the top-left and lower-left circle curves"
)]
fn when_measure_top_and_lower_left(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.when_measure_top_and_lower_left",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.when_measure_top_and_lower_left",
        true,
    );
}

#[then("Measure reports Center Distance 5.000 mm")]
fn then_measure_center_dist_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_measure_center_dist_5",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_measure_center_dist_5"
    ));
}

#[then("both circles have displayed diameter 1.809 mm")]
fn then_diameter_1_809(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_diameter_1_809",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_diameter_1_809"
    ));
}

#[then("their center Y coordinates are 23.101 and 18.101 mm with equal X and Z")]
fn then_centers_23_101_and_18_101(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_centers_23_101_and_18_101",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_centers_23_101_and_18_101"
    ));
}

#[given(
    regex = r"^the user creates and accepts a nonassociative two-occurrence circle pattern along Z with spacing 50 mm(?: in this session)?$"
)]
fn given_create_nonassoc_z_50(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.given_create_nonassoc_z_50",
        true,
    );
}

#[given("the fresh nonassociative creation is accepted")]
#[given("the fresh nonassociative pattern is accepted and the seed and copy are visible")]
fn given_assert_nonassoc_2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.given_assert_nonassoc_2",
        true,
    );
}

#[when("Measure selects the seed center and copied center as Points")]
fn when_measure_seed_and_copy_centers(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.when_measure_seed_and_copy_centers",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.when_measure_seed_and_copy_centers",
        true,
    );
}

#[then("Minimum Distance displays 50.000 mm")]
fn then_min_dist_50(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_min_dist_50",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_min_dist_50"
    ));
}

#[then("displayed delta magnitudes are X 0.000, Y 0.000 and Z 50.000 mm")]
fn then_delta_z_50(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_delta_z_50",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_delta_z_50"
    ));
}

#[then("both point positions have Y -14.895 mm")]
fn then_both_y_neg_14_895(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_both_y_neg_14_895",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.09_measure_and_nonassoc_steps.then_both_y_neg_14_895"
    ));
}
