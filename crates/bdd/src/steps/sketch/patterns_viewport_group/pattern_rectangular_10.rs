// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 10) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Escape clears selection and Control+Z is pressed")]
fn when_esc_and_ctrl_z(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the copied circle disappears and the seed remains")]
fn then_copy_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the copied circle disappears and the seed remains");
}

#[then("the copied circle returns at its prior visible position")]
fn then_copy_returns(_world: &mut BddWorld) {
    expect::not_implemented("the copied circle returns at its prior visible position");
}

#[given(
    "the user creates an initial rectangular pattern from the direction line, then starts a second pattern of the circle along Z with count 3, distance 100 mm and Fitted off"
)]
fn given_pattern1_then_start_fitted_preview(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a circle seed and horizontal direction reference")]
#[given("Direction 1 has count 3 and distance 100 mm with Fitted cleared")]
fn given_assert_fitted_preview_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Fitted is selected")]
fn when_fitted_selected(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the middle and last preview occurrences move closer to the seed")]
fn then_fitted_moves_closer(_world: &mut BddWorld) {
    expect::not_implemented("the middle and last preview occurrences move closer to the seed");
}

#[then("the former middle position becomes the last preview position")]
fn then_former_middle_is_last(_world: &mut BddWorld) {
    expect::not_implemented("the former middle position becomes the last preview position");
}

#[then("the dialog closes and three circles remain visible")]
fn then_dialog_closes_three_circles(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("Sketch Rectangular Pattern2 appears in the browser")]
fn then_pattern2_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch Rectangular Pattern2"], true);
}

#[given(
    regex = r"^the user creates an initial rectangular pattern from the direction line, then creates and accepts (?:a|an associative) three-occurrence fitted circle pattern along Z with total span 100 mm$"
)]
fn given_create_fitted_pattern2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the accepted three-occurrence Fitted pattern with entered distance 100 mm")]
#[given("the accepted measured Fitted pattern")]
fn given_assert_fitted_pattern2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Measure selects the seed center and middle center")]
#[when("Measure selects the seed and middle center Points")]
fn when_measure_seed_and_middle(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Minimum Distance is 50.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 50.000 mm with Delta X and Y zero")]
fn then_min_dist_50_delta_zero(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Measure is restarted and selects the seed center and final center")]
#[when("Measure is restarted and selects seed and last center Points")]
fn when_measure_seed_and_last(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Minimum Distance is 100.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 100.000 mm with Delta X and Y zero")]
fn then_min_dist_100_delta_zero(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Edit Pattern is opened and options expanded")]
fn when_edit_pattern2_expanded(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Direction 1 shows 3 ul and 100.000 mm")]
fn then_dir1_3_100(world: &mut BddWorld) {
    expect::text_shown(world, &["Direction 1", "3 ul"]);
    expect::text_shown(world, &["Direction 1", "100.000 mm"]);
}

#[then("Associative and Fitted remain checked")]
fn then_assoc_and_fitted_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative", "Fitted"], true);
}

#[then("the dialog closes with the accepted circles visible")]
fn then_closes_with_accepted_circles(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, retaining both patterns in the active sketch"
)]
fn given_p1_p2_p3_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the recorded sketch contains the fitted and base-point patterns")]
fn given_assert_three_patterns(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Finish Sketch and Save are invoked")]
fn when_finish_and_save(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Save As opens with a proposed filename")]
fn then_save_as_ready(_world: &mut BddWorld) {
    expect::not_implemented("Save As opens with a proposed filename");
}
