// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (extra_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the retained result shows driven length 86.049")]
#[then("the changed line remains")]
fn retained_changed_line_if_no_eq(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("two horizontal lines are visible above the ellipse")]
fn two_horizontal_lines_above_ellipse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Scale is open with no geometry selected")]
#[given("Scale is open")]
fn scale_is_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the user choose Measure from the factor menu")]
fn choose_measure_from_factor_menu(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the status bar requests an item to measure without opening a separate window")]
fn status_requests_measure_no_window(_world: &mut BddWorld) {
    expect::not_implemented(
        "the status bar requests an item to measure without opening a separate window",
    );
}

#[when("the user click the upper horizontal line")]
fn click_upper_horizontal_line(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor field contains a red clipped value ending in mm")]
fn factor_red_ending_in_mm(_world: &mut BddWorld) {
    expect::not_implemented("the factor field contains a red clipped value ending in mm");
}

#[when("the user hover the factor field")]
fn hover_factor_field(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the warning says Expected [ul] but found [mm]")]
fn warning_expected_ul_found_mm(_world: &mut BddWorld) {
    expect::not_implemented("the warning says Expected [ul] but found [mm]");
}

#[then("Scale closes and the status returns to Ready without applying the factor")]
fn scale_closes_ready_no_apply(_world: &mut BddWorld) {
    expect::not_implemented(
        "Scale closes and the status returns to Ready without applying the factor",
    );
}

#[given("a writable copy of `fixtures/cad/scale/two-sketches.opd` is open")]
fn open_two_sketches(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/scale/two-sketches.opd");
}

#[given("Sketch1 is hidden and Sketch2 is being edited")]
fn sketch1_hidden_sketch2_edited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Select Feature Dimension and click inactive hidden Sketch1 in the browser")]
fn select_feature_dim_click_hidden_sketch1(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor stays blank and no new dimension set is displayed")]
fn factor_stays_blank_no_dims(_world: &mut BddWorld) {
    expect::not_implemented("the factor stays blank and no new dimension set is displayed");
}

#[then("Scale closes while the feature-first instruction persists")]
fn scale_closes_feature_instruction_persists(_world: &mut BddWorld) {
    expect::not_implemented("Scale closes while the feature-first instruction persists");
}
