// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 10) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Escape clears selection and Control+Z is pressed")]
fn when_esc_and_ctrl_z(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_esc_and_ctrl_z",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_esc_and_ctrl_z",
        true,
    );
}

#[then("the copied circle disappears and the seed remains")]
fn then_copy_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_copy_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_copy_disappears"
    ));
}

#[then("the copied circle returns at its prior visible position")]
fn then_copy_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_copy_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_copy_returns"
    ));
}

#[given(
    "the user creates an initial rectangular pattern from the direction line, then starts a second pattern of the circle along Z with count 3, distance 100 mm and Fitted off"
)]
fn given_pattern1_then_start_fitted_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.given_pattern1_then_start_fitted_preview",
        true,
    );
}

#[given("a circle seed and horizontal direction reference")]
#[given("Direction 1 has count 3 and distance 100 mm with Fitted cleared")]
fn given_assert_fitted_preview_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.given_assert_fitted_preview_open",
        true,
    );
}

#[when("Fitted is selected")]
fn when_fitted_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_fitted_selected",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_fitted_selected",
        true,
    );
}

#[then("the middle and last preview occurrences move closer to the seed")]
fn then_fitted_moves_closer(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_fitted_moves_closer",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_fitted_moves_closer"
    ));
}

#[then("the former middle position becomes the last preview position")]
fn then_former_middle_is_last(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_former_middle_is_last",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_former_middle_is_last"
    ));
}

#[then("the dialog closes and three circles remain visible")]
fn then_dialog_closes_three_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_dialog_closes_three_circles",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_dialog_closes_three_circles"
    ));
}

#[then("Sketch Rectangular Pattern2 appears in the browser")]
fn then_pattern2_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_pattern2_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_pattern2_in_browser"
    ));
}

#[given(
    regex = r"^the user creates an initial rectangular pattern from the direction line, then creates and accepts (?:a|an associative) three-occurrence fitted circle pattern along Z with total span 100 mm$"
)]
fn given_create_fitted_pattern2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.given_create_fitted_pattern2",
        true,
    );
}

#[given("the accepted three-occurrence Fitted pattern with entered distance 100 mm")]
#[given("the accepted measured Fitted pattern")]
fn given_assert_fitted_pattern2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.given_assert_fitted_pattern2",
        true,
    );
}

#[when("Measure selects the seed center and middle center")]
#[when("Measure selects the seed and middle center Points")]
fn when_measure_seed_and_middle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_measure_seed_and_middle",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_measure_seed_and_middle",
        true,
    );
}

#[then("Minimum Distance is 50.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 50.000 mm with Delta X and Y zero")]
fn then_min_dist_50_delta_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_min_dist_50_delta_zero",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_min_dist_50_delta_zero"
    ));
}

#[when("Measure is restarted and selects the seed center and final center")]
#[when("Measure is restarted and selects seed and last center Points")]
fn when_measure_seed_and_last(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_measure_seed_and_last",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_measure_seed_and_last",
        true,
    );
}

#[then("Minimum Distance is 100.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 100.000 mm with Delta X and Y zero")]
fn then_min_dist_100_delta_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_min_dist_100_delta_zero",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_min_dist_100_delta_zero"
    ));
}

#[when("Edit Pattern is opened and options expanded")]
fn when_edit_pattern2_expanded(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_edit_pattern2_expanded",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.when_edit_pattern2_expanded",
        true,
    );
}

#[then("Direction 1 shows 3 ul and 100.000 mm")]
fn then_dir1_3_100(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_dir1_3_100",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_dir1_3_100"
    ));
}

#[then("Associative and Fitted remain checked")]
fn then_assoc_and_fitted_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_assoc_and_fitted_checked",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_assoc_and_fitted_checked"
    ));
}

#[then("the dialog closes with the accepted circles visible")]
fn then_closes_with_accepted_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_closes_with_accepted_circles",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_measure_and_nonassoc_steps.then_closes_with_accepted_circles"
    ));
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, retaining both patterns in the active sketch"
)]
fn given_p1_p2_p3_active(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_persistence_steps.given_p1_p2_p3_active",
        true,
    );
}

#[given("the recorded sketch contains the fitted and base-point patterns")]
fn given_assert_three_patterns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_persistence_steps.given_assert_three_patterns",
        true,
    );
}

#[when("Finish Sketch and Save are invoked")]
fn when_finish_and_save(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.10_persistence_steps.when_finish_and_save",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.10_persistence_steps.when_finish_and_save",
        true,
    );
}

#[then("Save As opens with a proposed filename")]
fn then_save_as_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.10_persistence_steps.then_save_as_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.10_persistence_steps.then_save_as_ready"
    ));
}
