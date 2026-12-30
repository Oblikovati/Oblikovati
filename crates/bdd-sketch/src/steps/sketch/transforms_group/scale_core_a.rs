// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part a) (#4306).

use super::{ops, rotate_state, rotate_tool, scale_tool, shift_tool};
use crate::steps::{
    expect,
    sketch::{pick, pick::Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The scenario state has the number of circles after the factor zero under this name.
const ZERO_COUNTS: &str = "scale_zero_counts";

#[given("the user opens Scale and selects the circle and its center")]
fn open_scale_select_circle_and_center(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
    scale_tool::pick_circle(world);
}

#[when("factor 2 is entered")]
fn enter_factor_2(world: &mut BddWorld) {
    scale_tool::enter(world, &["2"]);
}

#[then("a larger circle preview appears at the same visible center")]
fn larger_circle_preview_same_center(world: &mut BddWorld) {
    scale_tool::preview_is_drawn(world, 2.0, true);
}

#[then("the enlarged circle remains and Scale clears its factor field")]
fn enlarged_circle_remains_and_clears(world: &mut BddWorld) {
    scale_tool::is_scaled(world, 2.0);
    scale_tool::is_blank(world);
}

#[then("Scale closes")]
fn scale_closes(world: &mut BddWorld) {
    scale_tool::is_closed(world);
}

#[given(
    "separate writable copies of `fixtures/cad/scale/circle.opd` and `fixtures/cad/scale/ellipse.opd`"
)]
fn separate_circle_and_ellipse_fixtures(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(world, "fixtures/cad/scale/circle.opd", "Sketch1");
}

#[when("the user applies factor zero to the circle about its center")]
fn apply_zero_to_circle(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
    scale_tool::pick_circle(world);
    scale_tool::enter(world, &["0"]);
    rotate_tool::apply(world);
    scale_tool::is_blank(world);
    scale_tool::finish(world);
    let applied = rotate_state::curves(world).len();
    ops::undo(world);
    rotate_state::is_at(world, 0);
    let undone = rotate_state::curves(world).len();
    let counts = format!("{applied} then {undone}");
    world.sketch.kv.insert(ZERO_COUNTS.into(), counts);
}

#[when(
    "in separate ellipse trials applies factor one about its center and attempts negative one about the origin"
)]
fn ellipse_unit_and_negative_trials(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(world, "fixtures/cad/scale/ellipse.opd", "Sketch1");
    rotate_state::note(world);
    scale_tool::open(world, false, true);
    scale_tool::pick_ellipse(world);
    scale_tool::enter(world, &["1"]);
    scale_tool::apply_exact(world, 1.0);
    scale_tool::is_blank(world);
    scale_tool::pick_ellipse_about_origin(world);
    scale_tool::enter(world, &["-", "1"]);
}

#[then("zero is accepted with the circle outline absent and reversible history")]
fn zero_accepted_checked(world: &mut BddWorld) {
    let counts = world.sketch.kv.get(ZERO_COUNTS).map(String::as_str);
    assert_eq!(
        counts,
        Some("0 then 1"),
        "circles after the factor zero, and after Undo"
    );
}

#[then("one is accepted without visible ellipse size or position change")]
fn one_accepted_checked(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    scale_tool::ellipse_has_size(world, 1.0);
}

#[then("negative one appears red with Apply disabled")]
fn negative_one_red_disabled(world: &mut BddWorld) {
    scale_tool::refuses(world, "-1");
}

#[given("Scale is open without selected geometry")]
fn scale_open_without_selection(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
}

#[then("Scale closes without an applied scale")]
fn scale_closes_without_applied_scale(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, scale_tool::SCALE);
}

#[given(
    "the user scales the circle about its center by factor 2 and finishes Scale in the current session"
)]
fn scale_circle_and_finish(world: &mut BddWorld) {
    scale_tool::double_circle(world);
}

#[given("an accepted center-based factor-two circle scale")]
fn accepted_factor_two_circle(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("the smaller circle outline returns at the same visible center")]
fn smaller_circle_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[then("the larger circle outline returns")]
fn larger_circle_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[when("Scale opens in the initial circle fixture")]
fn scale_opens_initial_circle(world: &mut BddWorld) {
    shift_tool::open(world, scale_tool::SCALE);
}

#[then("Precise Input and optimization are unchecked and Apply is disabled")]
fn initial_controls_unchecked_disabled(world: &mut BddWorld) {
    rotate_tool::options_are(world, &[rotate_tool::PRECISE, rotate_tool::OPTIMIZE], false);
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the circle and its center are selected")]
fn select_circle_and_center(world: &mut BddWorld) {
    scale_tool::pick_circle(world);
}

#[then("the factor field shows selected zero and Apply is available")]
fn factor_selected_zero_apply_available(world: &mut BddWorld) {
    scale_tool::is_at_zero(world);
}

#[given("the baseline circle is visible")]
#[given("the original-size circle is visible")]
fn baseline_circle_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    rotate_state::note_first(world);
}

#[when("the user open Scale and turn Precise Input off")]
fn open_scale_precise_off(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
}

#[when("the user select the circle and its center as base point")]
fn user_select_circle_and_center_base(world: &mut BddWorld) {
    scale_tool::pick_circle(world);
}

#[when("the user enter factor 2")]
fn user_enter_factor_2(world: &mut BddWorld) {
    scale_tool::enter(world, &["2"]);
}

#[then("a larger live circle preview is visible")]
fn larger_live_circle_preview_visible(world: &mut BddWorld) {
    scale_tool::preview_is_drawn(world, 2.0, true);
}

#[then("Scale closes and the original-size circle outline returns")]
fn scale_closes_original_circle_returns(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, scale_tool::SCALE);
    scale_tool::preview_is_drawn(world, 1.0, true);
}

#[then("the transient point selector is dismissed separately")]
fn transient_selector_dismissed(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
    expect::text_absent(world, &["Show candidates"]);
    expect::selected(world, 0);
}
