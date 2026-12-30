// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 2) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, BASE_POINTS, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool, Axis, Seed},
};
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::annotation,
            panel_checks,
            pick::{self, Target},
            shared_asserts::{active_sketch_entities, distance, entity_points_cm},
            trace,
            transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// A place in the large circle of the fixture, away from its geometry.
const FREE_POINT: [f64; 2] = [-1.0, 1.0];

#[when("Include Geometry is selected and OK is clicked")]
fn when_include_geometry_ok(world: &mut BddWorld) {
    pattern_panel::choose_inclusion(world, "Include Geometry");
    pattern_panel::accept(world);
}

#[then("that circle returns to a continuous outline")]
fn then_circle_returns_continuous(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::Copy);
}

#[then("its dashed outline returns and the pattern browser entry remains")]
fn then_dashed_returns_pattern_remains(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::LeftOut);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Geometry, and reopens the pattern editor"
)]
fn given_accept_geometry_reopen(world: &mut BddWorld) {
    setups::start_in_large_circle(world);
    pattern_panel::accept(world);
    pattern_panel::edit(world, 1);
}

#[given("Edit Pattern shows Include Geometry with counts 4 ul and 2 ul and spacings 10.000 mm")]
fn given_assert_include_geometry_open(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Geometry");
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 10.0]);
}

#[when("OK remains disabled after the point-targeting attempts")]
fn when_point_target_attempts_fail(world: &mut BddWorld) {
    // A place without a point.
    pick::click(world, Target::At(setups::LARGE.inside));
    expect::status(world, &["base point"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("F8 is pressed")]
fn when_f8_pressed(world: &mut BddWorld) {
    ops::tap_key(world, "F8");
}

#[then("the pattern editor closes and constraint glyphs are shown with Ready status")]
fn then_editor_closes_f8(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    expect::constraint_glyphs(world, true);
    expect::status(world, &["Ready"]);
}

#[then("Include Geometry remains selected with the prior counts and spacings")]
fn then_include_geometry_remains(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Geometry");
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 10.0]);
}

#[given(
    "the user creates and accepts an associative non-fitted 4-by-2 pattern of the small circle with both spacings 10 mm, selects the large circle as Boundary with Include Geometry, and closes the editor, creates a sketch point inside that boundary and reopens the pattern editor"
)]
fn given_create_boundary_pattern_and_point_reopen(world: &mut BddWorld) {
    setups::start_in_large_circle(world);
    pattern_panel::accept(world);
    ops::invoke_command(world, "Sketch.Point");
    pick::click(world, Target::At(FREE_POINT));
    ops::tap_key(world, "Escape");
    pattern_panel::edit(world, 1);
}

#[given("Point creation has placed a point inside the circular boundary")]
#[given("Edit Pattern is reopened")]
fn given_assert_point_and_reopen(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    let rows = active_sketch_entities(world);
    let mut points = rows.iter().filter(|row| row.kind == "point");
    let is_there = points.any(|row| distance(entity_points_cm(row)[0], FREE_POINT) < 0.05);
    assert!(
        is_there,
        "sketch: expected a point at {FREE_POINT:?}, got {rows:?}"
    );
}

#[when("occurrence-base-point inclusion is selected and that point target is clicked")]
fn when_base_point_click_unrelated_point(world: &mut BddWorld) {
    pattern_panel::choose_inclusion(world, BASE_POINTS);
    pick::click(world, Target::At(FREE_POINT));
}

#[then("the point selector remains active and OK remains disabled")]
fn then_point_selector_still_active(world: &mut BddWorld) {
    expect::status(world, &["base point"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the uncommitted editor closes")]
fn then_uncommitted_editor_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/sketch-pattern-rectangular/[^`]+)` is open with Sketch1 being edited in (FRONT|RIGHT) view$"
)]
fn given_open_pattern_fixture(world: &mut BddWorld, path: String, view: String) {
    ops::open_fixture_on_sketch(world, &path, "Sketch1");
    ops::set_view_orientation(world, &view);
}

#[given(
    "a sketch with an independent seed circle and two eligible perpendicular straight direction references"
)]
fn given_seed_and_dirs(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    expect::sketch_has(world, "line", 1);
}

#[given("the small independent circle and a separate straight direction reference are available")]
fn given_small_circle_and_dir(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    expect::sketch_has(world, "line", 1);
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2"
)]
fn given_open_select_circle_and_both_dirs(world: &mut BddWorld) {
    tool::open(world);
    tool::pick_seed(world, Seed::Circle(ORIGIN));
    tool::pick_direction(world, 1, Axis::X);
    tool::pick_direction(world, 2, Axis::Y);
}

#[given("the pattern dialog is open with the circle and both direction references selected")]
fn given_dialog_open_both_dirs(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user set Direction 1 count 3 at 10 mm and reverse its direction")]
fn when_dir1_3_10_reverse(world: &mut BddWorld) {
    tool::set_values(world, 1, ["3", "10"]);
    set_option(world, "Direction 1 Reverse", true);
}

#[when("the user set Direction 2 count 2 at 5 mm")]
fn when_dir2_2_5(world: &mut BddWorld) {
    tool::set_values(world, 2, ["2", "5"]);
}

#[when("the user retain Associative checked and Fitted unchecked and accept")]
fn when_accept_assoc_nonfitted(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
    pattern_panel::accept(world);
}

#[then("six visible circles including the seed and annotations 10 and 5 appear")]
fn then_six_circles_and_annotations(world: &mut BddWorld) {
    trace::has_new(world, "circle", 5);
    for step in [
        [-1.0, 0.0],
        [-2.0, 0.0],
        [0.0, 0.5],
        [-1.0, 0.5],
        [-2.0, 0.5],
    ] {
        tool::has_circle(world, step);
    }
    annotation::shown(world, &["10", "5"]);
}

#[then("the browser contains a rectangular pattern entry")]
fn then_browser_has_pattern(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
}
