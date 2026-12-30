// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 7) (#4306).

use super::{
    ops,
    pattern_panel::{self, BASE_POINTS},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool, Axis, Seed},
};
use crate::{
    steps::{
        expect,
        sketch::{
            panel_checks,
            pick::{self, Target},
            trace, view_colors,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user click inside the candidate regions")]
fn when_click_inside_regions(world: &mut BddWorld) {
    ops::click_ui(world, "Boundary");
    for area in [setups::RECTANGLE, setups::CROSSING] {
        pick::click(world, Target::At(area.inside));
    }
}

#[when("the circle outline and rectangle outline are clicked")]
fn when_click_circle_and_rect_outlines(world: &mut BddWorld) {
    for area in [setups::CROSSING, setups::RECTANGLE] {
        tool::add_boundary(world, area);
    }
}

#[then("both boundary regions are shaded")]
fn then_both_boundaries_shaded(world: &mut BddWorld) {
    tool::is_shaded(world, setups::RECTANGLE);
    // The circle is at the origin in one fixture, and across a side in the other one.
    let (center, _) = tool::circle_near(world, ORIGIN);
    let circle = [setups::CROSSING, setups::ROUND][usize::from(center == ORIGIN)];
    tool::is_shaded(world, circle);
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern for the construction line and selects occurrence-base-point inclusion"
)]
fn given_three_priors_then_open_bp(world: &mut BddWorld) {
    setups::create_crossing_priors(world);
    trace::note_start(world);
    tool::open(world);
    tool::pick_seed(world, Seed::Construction);
    tool::add_boundary(world, setups::RECTANGLE);
    pattern_panel::choose_inclusion(world, BASE_POINTS);
}

#[given("the fresh preview uses occurrence-base-point inclusion")]
fn given_assert_fresh_bp(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
    expect::browser_rows(world, &["Rectangular Pattern3"], true);
}

#[when("the user attempt endpoint selection, click OK and press Return")]
fn when_attempt_endpoint_ok_return(world: &mut BddWorld) {
    // The left end of the construction line.
    pick::click(world, Target::At([-3.0, 2.0]));
    ops::click_ui(world, "OK");
    ops::tap_key(world, "Return");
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
    setups::create_crossing_priors(world);
    tool::open(world);
    tool::pick_seed(world, Seed::Construction);
    tool::pick_direction(world, 1, Axis::X);
}

#[given("the numeric line and horizontal direction are selected")]
fn given_assert_numeric_line_selected(world: &mut BddWorld) {
    tool::shows(world, 1, [2.0, 10.0]);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the rectangle outline is selected with default Include Geometry")]
fn when_select_rect_outline_default_geom(world: &mut BddWorld) {
    tool::add_boundary(world, setups::RECTANGLE);
    expect::radio_chosen(world, "Include Geometry");
}

#[then("Sketch Rectangular Pattern4 appears in the browser")]
fn then_pattern4_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Rectangular Pattern4"], true);
}

#[then("reopening shows count 2 ul and spacing 10,000 mm")]
fn then_reopening_shows_2_10(world: &mut BddWorld) {
    pattern_panel::edit(world, 4);
    tool::shows(world, 1, [2.0, 10.0]);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4 and reopens its editor"
)]
fn given_endpoint_p4_reopen(world: &mut BddWorld) {
    setups::edit_line_pattern(world);
}

#[given("Pattern4 accepts seed-start occurrence-base-point inclusion")]
#[given("reopening retains its green start-point markers")]
fn given_assert_p4_start_markers(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
    tool::has_markers(world, setups::LINE_ENDS[0], &[ORIGIN, [1.0, 0.0]]);
}

#[when("the base-point selector is activated and the opposite yellow endpoint is chosen")]
fn when_choose_opposite_endpoint(world: &mut BddWorld) {
    setups::change_to_last_end(world);
}

#[when("the edit is accepted and reopened")]
fn when_edit_accepted_and_reopened(world: &mut BddWorld) {
    pattern_panel::accept(world);
    pattern_panel::edit(world, 4);
}

#[then("occurrence-base-point inclusion remains selected")]
fn then_p4_bp_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
}

#[then("the preview retains the red dashed excluded occurrence")]
#[then("occurrence-base-point inclusion and the excluded occurrence preview remain")]
fn then_p4_retains_excluded(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
    // The left out copy of the line goes from the second end to the right.
    pick::look_at_area(world, [2.0, 0.9], 2.5);
    view_colors::shows(world, view_colors::RED, true);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, reopens its editor, changes the base point to the seed end, accepts and reopens it"
)]
fn given_endpoint_p4_end_reopened(world: &mut BddWorld) {
    setups::edit_line_pattern(world);
    setups::change_to_last_end(world);
    pattern_panel::accept(world);
    pattern_panel::edit(world, 4);
}

#[given("reopened Pattern4 retains its rectangular boundary")]
fn given_assert_p4_rect_boundary(world: &mut BddWorld) {
    tool::is_shaded(world, setups::RECTANGLE);
}

#[when("boundary selection adds the separate circular outline")]
fn when_add_circle_boundary(world: &mut BddWorld) {
    tool::add_boundary(world, setups::ROUND);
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
    setups::edit_line_pattern(world);
    setups::change_to_last_end(world);
    tool::add_boundary(world, setups::ROUND);
    pattern_panel::accept(world);
}
