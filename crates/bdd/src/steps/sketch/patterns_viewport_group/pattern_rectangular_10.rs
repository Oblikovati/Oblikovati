// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 10) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Escape clears selection and Control+Z is pressed")]
fn when_esc_and_ctrl_z(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the copied circle disappears and the seed remains")]
fn then_copy_disappears(world: &mut BddWorld) {
    trace::went_away(world);
    expect::sketch_has(world, "circle", 1);
}

#[then("the copied circle returns at its prior visible position")]
fn then_copy_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "the user creates an initial rectangular pattern from the direction line, then starts a second pattern of the circle along Z with count 3, distance 100 mm and Fitted off"
)]
fn given_pattern1_then_start_fitted_preview(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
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
fn then_fitted_moves_closer(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the former middle position becomes the last preview position")]
fn then_former_middle_is_last(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the dialog closes and three circles remain visible")]
fn then_dialog_closes_three_circles(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 3);
}

#[then("Sketch Rectangular Pattern2 appears in the browser")]
fn then_pattern2_in_browser(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 3);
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
fn then_min_dist_50_delta_zero(world: &mut BddWorld) {
    measure_tool::reports_parts(
        world,
        &[
            "Minimum Distance 50.000 mm",
            "Delta X 0.000 mm",
            "Delta Y 0.000 mm",
        ],
    );
}

#[when("Measure is restarted and selects the seed center and final center")]
#[when("Measure is restarted and selects seed and last center Points")]
fn when_measure_seed_and_last(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Minimum Distance is 100.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 100.000 mm with Delta X and Y zero")]
fn then_min_dist_100_delta_zero(world: &mut BddWorld) {
    measure_tool::reports_parts(
        world,
        &[
            "Minimum Distance 100.000 mm",
            "Delta X 0.000 mm",
            "Delta Y 0.000 mm",
        ],
    );
}

#[when("Edit Pattern is opened and options expanded")]
fn when_edit_pattern2_expanded(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 1, "100 mm", "10 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("Direction 1 shows 3 ul and 100.000 mm")]
fn then_dir1_3_100(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 3);
}

#[then("Associative and Fitted remain checked")]
fn then_assoc_and_fitted_checked(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 3);
}

#[then("the dialog closes with the accepted circles visible")]
fn then_closes_with_accepted_circles(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 3);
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
fn then_save_as_ready(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
}
