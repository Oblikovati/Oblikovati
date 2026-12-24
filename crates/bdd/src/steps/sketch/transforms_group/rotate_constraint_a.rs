// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (constraint_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Rotate, enables single-selection optimization, disables Copy and selects the ellipse"
)]
fn open_rotate_opt_ellipse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("Precise Input is enabled and X/Y mode is selected")]
fn precise_enabled_xy_mode(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("X 0 and Y 0 are entered and accepted with Return")]
fn precise_x0_y0_return(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("a question offers removal of constraints to other geometry")]
#[then("the constraint-removal question appears")]
fn constraint_removal_question_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("No is selected")]
fn constraint_removal_no(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("minus followed by 4 and 5 is entered")]
fn enter_minus_4_5(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("the field shows positive 45 rather than negative 45")]
fn field_shows_positive_45(_world: &mut BddWorld) {
    expect::not_implemented("the field shows positive 45 rather than negative 45");
}

#[then("Rotate reports that selected geometry could not be rotated")]
#[then("the selected-geometry-could-not-be-rotated error appears")]
fn rotate_rejection_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Cancel is clicked in the error")]
fn rejection_cancel_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Rotate returns to geometry selection with Angle blank and Apply disabled")]
#[then("Rotate returns to geometry selection with blank Angle and disabled Apply")]
fn rotate_returns_to_geometry_blank(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Ready returns with the ellipse at its prior visible position")]
fn ready_returns_ellipse_prior(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the ellipse at its prior visible position");
}

#[given("the user opens Rotate and sets both expanded constraint policies to Prompt")]
fn open_rotate_policies_prompt(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("both policies are changed to Never")]
fn policies_changed_never(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("the ellipse and visible origin region are selected")]
fn ellipse_and_origin_selected(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("the angle field becomes available without a constraint-removal question")]
fn angle_available_without_question(_world: &mut BddWorld) {
    expect::not_implemented(
        "the angle field becomes available without a constraint-removal question",
    );
}

#[when("4 and 5 are entered separately and Apply is clicked")]
fn enter_4_5_and_apply(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("both policies are restored to Prompt and Done is clicked")]
fn policies_restored_prompt_done(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[given("Rotate is open without selected geometry")]
fn rotate_open_no_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("the angle field arrow is clicked")]
fn angle_field_arrow_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Select Feature Dimension, Parameters and recent values are offered")]
fn angle_menu_offers_items(_world: &mut BddWorld) {
    expect::not_implemented("Select Feature Dimension, Parameters and recent values are offered");
}

#[when("Parameters is selected")]
fn parameters_selected_from_menu(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Parameters opens with the model-parameter table")]
fn parameters_opens_table(_world: &mut BddWorld) {
    expect::not_implemented("Parameters opens with the model-parameter table");
}

#[when("Done is clicked without editing a parameter")]
fn done_without_editing_param(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Rotate remains open with blank Angle and disabled Apply")]
fn rotate_remains_open_blank_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Rotate remains open with blank Angle and disabled Apply");
}

#[then("the status requests a dimension reference")]
fn status_requests_dimension_ref(_world: &mut BddWorld) {
    expect::not_implemented("the status requests a dimension reference");
}

#[then("Rotate closes without a committed rotation")]
fn rotate_closes_no_commit(_world: &mut BddWorld) {
    expect::not_implemented("Rotate closes without a committed rotation");
}

#[given(
    "the user opens Rotate, enables optimization, disables Copy and selects the upper horizontal line"
)]
fn open_rotate_opt_upper_horizontal(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("its left endpoint is chosen as rotation center")]
fn upper_left_endpoint_center(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}
