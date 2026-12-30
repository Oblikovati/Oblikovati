// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Rotate for two sources, an expression, and the constraint policies in the live window (rotate-17, rotate-18, rotate-20, rotate-21) (#4430).

use super::{ops, rotate_picks, rotate_state, rotate_tool};
use crate::{
    steps::{expect, sketch::assertions},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Rotate with Copy, Precise Input and optimization off")]
fn open_rotate_all_off(world: &mut BddWorld) {
    rotate_tool::open_plain(world);
}

#[when("the diagonal and horizontal line are selected by separate ordinary clicks")]
fn select_diagonal_and_horizontal(world: &mut BddWorld) {
    let pair = rotate_picks::pair(world);
    rotate_tool::pick_lines(world, &pair);
}

#[then("both remain highlighted while Select is active")]
fn both_highlighted_select_active(world: &mut BddWorld) {
    rotate_picks::asks_for_geometry(world);
    rotate_picks::are_highlighted(world);
}

#[when(
    "the diagonal's lower endpoint is supplied as the common center and the constraint prompt is answered Yes"
)]
fn diag_lower_center_and_yes(world: &mut BddWorld) {
    rotate_picks::about_lower_end(world);
    rotate_tool::answer(world, "Yes");
}

#[when("keys 9 and 0 and slash are entered separately")]
fn enter_9_0_slash(world: &mut BddWorld) {
    rotate_tool::enter_angle(world, &["9", "0", "/"]);
}

#[then("90/ is red and Apply is disabled")]
fn expr_90_slash_red_disabled(world: &mut BddWorld) {
    rotate_tool::refuses(world, "90/");
}

#[when("2 is appended")]
fn append_2(world: &mut BddWorld) {
    rotate_tool::press(world, &["2"]);
}

#[then("90/2 is valid and Apply is enabled with a changed paired-source preview")]
fn expr_90_2_valid_preview(world: &mut BddWorld) {
    expect::field_value(world, rotate_tool::ANGLE, "90/2");
    expect::widget_enabled(world, &["Apply"], true);
    expect::normal_text(world, rotate_tool::ANGLE);
    rotate_tool::preview_is_at(world, 45.0);
}

#[given(
    "the user selects both lines, chooses the diagonal's lower endpoint as center and answers Yes to the constraint prompt"
)]
fn setup_select_both_center_yes(world: &mut BddWorld) {
    let pair = rotate_picks::pair(world);
    rotate_tool::pick_lines(world, &pair);
    rotate_picks::about_lower_end(world);
    rotate_tool::answer(world, "Yes");
}

#[given("the user enters 90/2 in Angle, leaving a valid two-source preview")]
fn setup_enter_90_over_2(world: &mut BddWorld) {
    rotate_tool::enter_angle(world, &["9", "0", "/", "2"]);
    rotate_tool::preview_is_at(world, 45.0);
}

#[when("Apply then Done are clicked")]
fn apply_then_done(world: &mut BddWorld) {
    rotate_tool::apply(world);
    rotate_tool::is_blank(world);
    rotate_tool::finish(world);
}

#[then("the vertical and rising-diagonal result remains")]
fn vertical_and_rising_diagonal(world: &mut BddWorld) {
    rotate_state::is_turned(world, 45.0);
}

#[then("both prior source positions return together")]
#[then("the previous visible fixture is restored")]
fn both_prior_sources_return(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[then("both rotated positions return together")]
fn both_rotated_positions_return(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given("the connected rectangle has perpendicular relations")]
fn connected_rect_has_perp(world: &mut BddWorld) {
    ops::assert_entity_kind_count(world, "line", 4);
    assertions::assert_sketch_constraint_kind(world, "perpendicular", 1);
}

#[given("Rotate has Copy, Precise Input and optimization off")]
fn rotate_options_all_off(world: &mut BddWorld) {
    rotate_tool::open_plain(world);
}

#[when("both constraint policies are set to Always")]
fn policies_set_always(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Always");
}

#[when("the rectangle upper edge and its left-endpoint center are selected")]
#[when("the same edge and center are selected")]
fn rect_upper_edge_and_left_center(world: &mut BddWorld) {
    rotate_picks::only_upper_line(world);
    rotate_picks::about_left_end(world);
}

#[then("Angle entry becomes available without a question")]
fn angle_available_no_question(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, false);
    rotate_tool::is_at_zero(world);
}

#[when("individual keys enter 15 and Apply then Done are clicked")]
fn enter_15_apply_done(world: &mut BddWorld) {
    rotate_tool::enter_angle(world, &["1", "5"]);
    rotate_tool::apply(world);
    rotate_tool::is_blank(world);
    rotate_tool::finish(world);
}

#[then(
    "the upper edge remains visibly sloping while the other rectangle sides keep their prior positions"
)]
fn upper_edge_sloping_others_unchanged(world: &mut BddWorld) {
    rotate_state::is_turned(world, 15.0);
}

#[then("the upper edge returns to its horizontal position")]
fn upper_edge_returns_horizontal(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given(
    "the user applies a 15-degree rotation to the upper edge under both Always policies, closes Rotate and undoes the rotation"
)]
fn setup_always_15_undo(world: &mut BddWorld) {
    rotate_tool::open_plain(world);
    rotate_tool::set_policies(world, "Always");
    rotate_picks::only_upper_line(world);
    rotate_picks::about_left_end(world);
    enter_15_apply_done(world);
    rotate_state::is_turned(world, 15.0);
    ops::undo(world);
    rotate_state::is_at(world, 1);
    // The next rotation starts from the restored rectangle.
    rotate_state::note(world);
}

#[given("reopened Rotate retains both Always policies")]
fn reopened_retains_always(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_tool::show_policies(world);
    for policy in [rotate_tool::DIMENSIONS, rotate_tool::RELATIONS] {
        expect::field_value(world, policy, "Always");
    }
}

#[when("only dimensional relaxation is set to If No Equation")]
fn dim_policy_if_no_equation(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation");
    expect::field_value(world, rotate_tool::RELATIONS, "Always");
}

#[when("individual keys enter 15 and Apply is clicked")]
fn enter_15_and_apply(world: &mut BddWorld) {
    rotate_tool::enter_angle(world, &["1", "5"]);
    rotate_tool::apply(world);
}

#[then("Rotate returns to geometry selection without a question or error")]
fn rotate_returns_geom_no_question_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &[rotate_tool::PANEL]);
    rotate_picks::asks_for_geometry(world);
    rotate_tool::is_blank(world);
}

#[then("the upper edge has the sloping result")]
fn upper_edge_has_sloping_result(world: &mut BddWorld) {
    rotate_state::is_turned(world, 15.0);
}
