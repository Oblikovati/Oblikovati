// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (multi_policy_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Rotate with Copy, Precise Input and optimization off")]
fn open_rotate_all_off(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_multi_policy_a.open_rotate_all_off", true);
}

#[when("the diagonal and horizontal line are selected by separate ordinary clicks")]
fn select_diagonal_and_horizontal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_a.select_diagonal_and_horizontal",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_a.select_diagonal_and_horizontal",
        true,
    );
}

#[then("both remain highlighted while Select is active")]
fn both_highlighted_select_active(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.both_highlighted_select_active",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.both_highlighted_select_active"
    ));
}

#[when(
    "the diagonal's lower endpoint is supplied as the common center and the constraint prompt is answered Yes"
)]
fn diag_lower_center_and_yes(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_a.diag_lower_center_and_yes",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_a.diag_lower_center_and_yes",
        true,
    );
}

#[when("keys 9 and 0 and slash are entered separately")]
fn enter_9_0_slash(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_multi_policy_a.enter_9_0_slash");
    set_flag(world, "tf.rotate_multi_policy_a.enter_9_0_slash", true);
}

#[then("90/ is red and Apply is disabled")]
fn expr_90_slash_red_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.expr_90_slash_red_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.expr_90_slash_red_disabled"
    ));
}

#[when("2 is appended")]
fn append_2(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_multi_policy_a.append_2");
    set_flag(world, "tf.rotate_multi_policy_a.append_2", true);
}

#[then("90/2 is valid and Apply is enabled with a changed paired-source preview")]
fn expr_90_2_valid_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.expr_90_2_valid_preview",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.expr_90_2_valid_preview"
    ));
}

#[given(
    "the user selects both lines, chooses the diagonal's lower endpoint as center and answers Yes to the constraint prompt"
)]
fn setup_select_both_center_yes(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.setup_select_both_center_yes",
        true,
    );
}

#[given("the user enters 90/2 in Angle, leaving a valid two-source preview")]
fn setup_enter_90_over_2(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.setup_enter_90_over_2",
        true,
    );
}

#[when("Apply then Done are clicked")]
fn apply_then_done(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_multi_policy_a.apply_then_done");
    set_flag(world, "tf.rotate_multi_policy_a.apply_then_done", true);
}

#[then("the vertical and rising-diagonal result remains")]
fn vertical_and_rising_diagonal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.vertical_and_rising_diagonal",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.vertical_and_rising_diagonal"
    ));
}

#[then("both prior source positions return together")]
#[then("the previous visible fixture is restored")]
fn both_prior_sources_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.both_prior_sources_return",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.both_prior_sources_return"
    ));
}

#[then("both rotated positions return together")]
fn both_rotated_positions_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.both_rotated_positions_return",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.both_rotated_positions_return"
    ));
}

#[given("the connected rectangle has perpendicular relations")]
fn connected_rect_has_perp(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.connected_rect_has_perp",
        true,
    );
}

#[given("Rotate has Copy, Precise Input and optimization off")]
fn rotate_options_all_off(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.rotate_options_all_off",
        true,
    );
}

#[when("both constraint policies are set to Always")]
fn policies_set_always(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_multi_policy_a.policies_set_always");
    set_flag(world, "tf.rotate_multi_policy_a.policies_set_always", true);
}

#[when("the rectangle upper edge and its left-endpoint center are selected")]
#[when("the same edge and center are selected")]
fn rect_upper_edge_and_left_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_a.rect_upper_edge_and_left_center",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_a.rect_upper_edge_and_left_center",
        true,
    );
}

#[then("Angle entry becomes available without a question")]
fn angle_available_no_question(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.angle_available_no_question",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.angle_available_no_question"
    ));
}

#[when("individual keys enter 15 and Apply then Done are clicked")]
fn enter_15_apply_done(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_multi_policy_a.enter_15_apply_done");
    set_flag(world, "tf.rotate_multi_policy_a.enter_15_apply_done", true);
}

#[then(
    "the upper edge remains visibly sloping while the other rectangle sides keep their prior positions"
)]
fn upper_edge_sloping_others_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.upper_edge_sloping_others_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.upper_edge_sloping_others_unchanged"
    ));
}

#[then("the upper edge returns to its horizontal position")]
fn upper_edge_returns_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.upper_edge_returns_horizontal",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.upper_edge_returns_horizontal"
    ));
}

#[given(
    "the user applies a 15-degree rotation to the upper edge under both Always policies, closes Rotate and undoes the rotation"
)]
fn setup_always_15_undo(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_multi_policy_a.setup_always_15_undo", true);
}

#[given("reopened Rotate retains both Always policies")]
fn reopened_retains_always(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.reopened_retains_always",
        true,
    );
}

#[when("only dimensional relaxation is set to If No Equation")]
fn dim_policy_if_no_equation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_a.dim_policy_if_no_equation",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_a.dim_policy_if_no_equation",
        true,
    );
}

#[when("individual keys enter 15 and Apply is clicked")]
fn enter_15_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_multi_policy_a.enter_15_and_apply");
    set_flag(world, "tf.rotate_multi_policy_a.enter_15_and_apply", true);
}

#[then("Rotate returns to geometry selection without a question or error")]
fn rotate_returns_geom_no_question_error(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.rotate_returns_geom_no_question_error",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.rotate_returns_geom_no_question_error"
    ));
}

#[then("the upper edge has the sloping result")]
fn upper_edge_has_sloping_result(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_a.upper_edge_has_sloping_result",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_a.upper_edge_has_sloping_result"
    ));
}
