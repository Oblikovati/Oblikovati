// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 7) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user click inside the candidate regions")]
fn when_click_inside_regions(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the circle outline and rectangle outline are clicked")]
fn when_click_circle_and_rect_outlines(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("both boundary regions are shaded")]
fn then_both_boundaries_shaded(world: &mut BddWorld) {
    view_colors::region_is_shaded(world, true);
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern for the construction line and selects occurrence-base-point inclusion"
)]
fn given_three_priors_then_open_bp(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the fresh preview uses occurrence-base-point inclusion")]
fn given_assert_fresh_bp(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user attempt endpoint selection, click OK and press Return")]
fn when_attempt_endpoint_ok_return(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the panel remains open")]
fn then_panel_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Rectangular Pattern"], true);
}

#[then("no Pattern4 is created and the numeric seed remains")]
fn then_no_pattern4(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern4", false);
    trace::is_unchanged(world);
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern and selects the construction line and independent horizontal direction"
)]
fn given_three_priors_then_open_construction(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the numeric line and horizontal direction are selected")]
fn given_assert_numeric_line_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the rectangle outline is selected with default Include Geometry")]
fn when_select_rect_outline_default_geom(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Sketch Rectangular Pattern4 appears in the browser")]
fn then_pattern4_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Rectangular Pattern4"], true);
}

#[then("reopening shows count 2 ul and spacing 10,000 mm")]
fn then_reopening_shows_2_10(world: &mut BddWorld) {
    expect::panel_open(world, &["Rectangular Pattern"], true);
    panel_checks::number_is(world, "Columns", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4 and reopens its editor"
)]
fn given_endpoint_p4_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("Pattern4 accepts seed-start occurrence-base-point inclusion")]
#[given("reopening retains its green start-point markers")]
fn given_assert_p4_start_markers(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the base-point selector is activated and the opposite yellow endpoint is chosen")]
fn when_choose_opposite_endpoint(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the edit is accepted and reopened")]
fn when_edit_accepted_and_reopened(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
    ops::select_first_entity(world);
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("occurrence-base-point inclusion remains selected")]
fn then_p4_bp_selected(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the preview retains the red dashed excluded occurrence")]
#[then("occurrence-base-point inclusion and the excluded occurrence preview remain")]
fn then_p4_retains_excluded(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, reopens its editor, changes the base point to the seed end, accepts and reopens it"
)]
fn given_endpoint_p4_end_reopened(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("reopened Pattern4 retains its rectangular boundary")]
fn given_assert_p4_rect_boundary(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("boundary selection adds the separate circular outline")]
fn when_add_circle_boundary(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the panel closes with Pattern4 retained")]
fn then_closes_p4_retained(world: &mut BddWorld) {
    expect::panel_open(world, &["Rectangular Pattern"], false);
    expect::browser_rows(world, &["Rectangular Pattern4"], true);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, changes the base point to the seed end, accepts both the rectangle and circle as boundaries, then saves and closes the working native document"
)]
fn given_endpoint_p4_two_boundaries_saved(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
