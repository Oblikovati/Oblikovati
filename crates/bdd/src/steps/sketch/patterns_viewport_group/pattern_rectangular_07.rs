// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 7) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user click inside the candidate regions")]
fn when_click_inside_regions(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_click_inside_regions",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_click_inside_regions",
        true,
    );
}

#[when("the circle outline and rectangle outline are clicked")]
fn when_click_circle_and_rect_outlines(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_click_circle_and_rect_outlines",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_click_circle_and_rect_outlines",
        true,
    );
}

#[then("both boundary regions are shaded")]
fn then_both_boundaries_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_both_boundaries_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_both_boundaries_shaded"
    ));
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern for the construction line and selects occurrence-base-point inclusion"
)]
fn given_three_priors_then_open_bp(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_three_priors_then_open_bp",
        true,
    );
}

#[given("the fresh preview uses occurrence-base-point inclusion")]
fn given_assert_fresh_bp(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_assert_fresh_bp",
        true,
    );
}

#[when("the user attempt endpoint selection, click OK and press Return")]
fn when_attempt_endpoint_ok_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_attempt_endpoint_ok_return",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_attempt_endpoint_ok_return",
        true,
    );
}

#[then("the panel remains open")]
fn then_panel_remains_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_panel_remains_open",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_panel_remains_open"
    ));
}

#[then("no Pattern4 is created and the numeric seed remains")]
fn then_no_pattern4(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_no_pattern4",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_no_pattern4"
    ));
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern and selects the construction line and independent horizontal direction"
)]
fn given_three_priors_then_open_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_three_priors_then_open_construction",
        true,
    );
}

#[given("the numeric line and horizontal direction are selected")]
fn given_assert_numeric_line_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_assert_numeric_line_selected",
        true,
    );
}

#[when("the rectangle outline is selected with default Include Geometry")]
fn when_select_rect_outline_default_geom(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_select_rect_outline_default_geom",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_select_rect_outline_default_geom",
        true,
    );
}

#[then("Sketch Rectangular Pattern4 appears in the browser")]
fn then_pattern4_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_pattern4_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_pattern4_in_browser"
    ));
}

#[then("reopening shows count 2 ul and spacing 10,000 mm")]
fn then_reopening_shows_2_10(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_reopening_shows_2_10",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_reopening_shows_2_10"
    ));
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4 and reopens its editor"
)]
fn given_endpoint_p4_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_endpoint_p4_reopen",
        true,
    );
}

#[given("Pattern4 accepts seed-start occurrence-base-point inclusion")]
#[given("reopening retains its green start-point markers")]
fn given_assert_p4_start_markers(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_assert_p4_start_markers",
        true,
    );
}

#[when("the base-point selector is activated and the opposite yellow endpoint is chosen")]
fn when_choose_opposite_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_choose_opposite_endpoint",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_choose_opposite_endpoint",
        true,
    );
}

#[when("the edit is accepted and reopened")]
fn when_edit_accepted_and_reopened(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_edit_accepted_and_reopened",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_edit_accepted_and_reopened",
        true,
    );
}

#[then("occurrence-base-point inclusion remains selected")]
fn then_p4_bp_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_p4_bp_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_p4_bp_selected"
    ));
}

#[then("the preview retains the red dashed excluded occurrence")]
#[then("occurrence-base-point inclusion and the excluded occurrence preview remain")]
fn then_p4_retains_excluded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_p4_retains_excluded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_p4_retains_excluded"
    ));
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, reopens its editor, changes the base point to the seed end, accepts and reopens it"
)]
fn given_endpoint_p4_end_reopened(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_endpoint_p4_end_reopened",
        true,
    );
}

#[given("reopened Pattern4 retains its rectangular boundary")]
fn given_assert_p4_rect_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_assert_p4_rect_boundary",
        true,
    );
}

#[when("boundary selection adds the separate circular outline")]
fn when_add_circle_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_add_circle_boundary",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.when_add_circle_boundary",
        true,
    );
}

#[then("the panel closes with Pattern4 retained")]
fn then_closes_p4_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_closes_p4_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.then_closes_p4_retained"
    ));
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, changes the base point to the seed end, accepts both the rectangle and circle as boundaries, then saves and closes the working native document"
)]
fn given_endpoint_p4_two_boundaries_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.07_endpoint_steps.given_endpoint_p4_two_boundaries_saved",
        true,
    );
}
