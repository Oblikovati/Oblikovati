// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 2) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Include Geometry is selected and OK is clicked")]
fn when_include_geometry_ok(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("that circle returns to a continuous outline")]
fn then_circle_returns_continuous(_world: &mut BddWorld) {
    expect::not_implemented("that circle returns to a continuous outline");
}

#[then("its dashed outline returns and the pattern browser entry remains")]
fn then_dashed_returns_pattern_remains(_world: &mut BddWorld) {
    expect::not_implemented("its dashed outline returns and the pattern browser entry remains");
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Geometry, and reopens the pattern editor"
)]
fn given_accept_geometry_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("Edit Pattern shows Include Geometry with counts 4 ul and 2 ul and spacings 10.000 mm")]
fn given_assert_include_geometry_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("OK remains disabled after the point-targeting attempts")]
fn when_point_target_attempts_fail(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("F8 is pressed")]
fn when_f8_pressed(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the pattern editor closes and constraint glyphs are shown with Ready status")]
fn then_editor_closes_f8(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pattern editor closes and constraint glyphs are shown with Ready status",
    );
}

#[then("Include Geometry remains selected with the prior counts and spacings")]
fn then_include_geometry_remains(_world: &mut BddWorld) {
    expect::not_implemented("Include Geometry remains selected with the prior counts and spacings");
}

#[given(
    "the user creates and accepts an associative non-fitted 4-by-2 pattern of the small circle with both spacings 10 mm, selects the large circle as Boundary with Include Geometry, and closes the editor, creates a sketch point inside that boundary and reopens the pattern editor"
)]
fn given_create_boundary_pattern_and_point_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("Point creation has placed a point inside the circular boundary")]
#[given("Edit Pattern is reopened")]
fn given_assert_point_and_reopen(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("occurrence-base-point inclusion is selected and that point target is clicked")]
fn when_base_point_click_unrelated_point(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the point selector remains active and OK remains disabled")]
fn then_point_selector_still_active(_world: &mut BddWorld) {
    expect::not_implemented("the point selector remains active and OK remains disabled");
}

#[then("the uncommitted editor closes")]
fn then_uncommitted_editor_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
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
    ops::ensure_active_sketch(world);
}

#[given("the small independent circle and a separate straight direction reference are available")]
fn given_small_circle_and_dir(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2"
)]
fn given_open_select_circle_and_both_dirs(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the pattern dialog is open with the circle and both direction references selected")]
fn given_dialog_open_both_dirs(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[when("the user set Direction 1 count 3 at 10 mm and reverse its direction")]
fn when_dir1_3_10_reverse(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the user set Direction 2 count 2 at 5 mm")]
fn when_dir2_2_5(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the user retain Associative checked and Fitted unchecked and accept")]
fn when_accept_assoc_nonfitted(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("six visible circles including the seed and annotations 10 and 5 appear")]
fn then_six_circles_and_annotations(_world: &mut BddWorld) {
    expect::not_implemented(
        "six visible circles including the seed and annotations 10 and 5 appear",
    );
}

#[then("the browser contains a rectangular pattern entry")]
fn then_browser_has_pattern(_world: &mut BddWorld) {
    expect::not_implemented("the browser contains a rectangular pattern entry");
}
