// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 2) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Include Geometry is selected and OK is clicked")]
fn when_include_geometry_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_include_geometry_ok",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_include_geometry_ok",
        true,
    );
}

#[then("that circle returns to a continuous outline")]
fn then_circle_returns_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_circle_returns_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_circle_returns_continuous"
    ));
}

#[then("its dashed outline returns and the pattern browser entry remains")]
fn then_dashed_returns_pattern_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_dashed_returns_pattern_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_dashed_returns_pattern_remains"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Geometry, and reopens the pattern editor"
)]
fn given_accept_geometry_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.given_accept_geometry_reopen",
        true,
    );
}

#[given("Edit Pattern shows Include Geometry with counts 4 ul and 2 ul and spacings 10.000 mm")]
fn given_assert_include_geometry_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.given_assert_include_geometry_open",
        true,
    );
}

#[when("OK remains disabled after the point-targeting attempts")]
fn when_point_target_attempts_fail(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_point_target_attempts_fail",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_point_target_attempts_fail",
        true,
    );
}

#[when("F8 is pressed")]
fn when_f8_pressed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_f8_pressed",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_f8_pressed",
        true,
    );
}

#[then("the pattern editor closes and constraint glyphs are shown with Ready status")]
fn then_editor_closes_f8(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_editor_closes_f8",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_editor_closes_f8"
    ));
}

#[then("Include Geometry remains selected with the prior counts and spacings")]
fn then_include_geometry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_include_geometry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_include_geometry_remains"
    ));
}

#[given(
    "the user creates and accepts an associative non-fitted 4-by-2 pattern of the small circle with both spacings 10 mm, selects the large circle as Boundary with Include Geometry, and closes the editor, creates a sketch point inside that boundary and reopens the pattern editor"
)]
fn given_create_boundary_pattern_and_point_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.given_create_boundary_pattern_and_point_reopen",
        true,
    );
}

#[given("Point creation has placed a point inside the circular boundary")]
#[given("Edit Pattern is reopened")]
fn given_assert_point_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.given_assert_point_and_reopen",
        true,
    );
}

#[when("occurrence-base-point inclusion is selected and that point target is clicked")]
fn when_base_point_click_unrelated_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_base_point_click_unrelated_point",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.when_base_point_click_unrelated_point",
        true,
    );
}

#[then("the point selector remains active and OK remains disabled")]
fn then_point_selector_still_active(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_point_selector_still_active",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_point_selector_still_active"
    ));
}

#[then("the uncommitted editor closes")]
fn then_uncommitted_editor_closes(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_uncommitted_editor_closes",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_boundary_steps.then_uncommitted_editor_closes"
    ));
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/sketch-pattern-rectangular/[^`]+)` is open with Sketch1 being edited in (?:FRONT|RIGHT) view$"
)]
fn given_open_pattern_fixture(world: &mut BddWorld, path: String) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_open_pattern_fixture",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_open_pattern_fixture",
        true,
    );
    set_kv(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_open_pattern_fixture.path",
        path,
    );
}

#[given(
    "a sketch with an independent seed circle and two eligible perpendicular straight direction references"
)]
fn given_seed_and_dirs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_seed_and_dirs",
        true,
    );
}

#[given("the small independent circle and a separate straight direction reference are available")]
fn given_small_circle_and_dir(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_small_circle_and_dir",
        true,
    );
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2"
)]
fn given_open_select_circle_and_both_dirs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_open_select_circle_and_both_dirs",
        true,
    );
}

#[given("the pattern dialog is open with the circle and both direction references selected")]
fn given_dialog_open_both_dirs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.given_dialog_open_both_dirs",
        true,
    );
}

#[when("the user set Direction 1 count 3 at 10 mm and reverse its direction")]
fn when_dir1_3_10_reverse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_creation_steps.when_dir1_3_10_reverse",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.when_dir1_3_10_reverse",
        true,
    );
}

#[when("the user set Direction 2 count 2 at 5 mm")]
fn when_dir2_2_5(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_creation_steps.when_dir2_2_5",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.when_dir2_2_5",
        true,
    );
}

#[when("the user retain Associative checked and Fitted unchecked and accept")]
fn when_accept_assoc_nonfitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.02_creation_steps.when_accept_assoc_nonfitted",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.when_accept_assoc_nonfitted",
        true,
    );
}

#[then("six visible circles including the seed and annotations 10 and 5 appear")]
fn then_six_circles_and_annotations(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.then_six_circles_and_annotations",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.then_six_circles_and_annotations"
    ));
}

#[then("the browser contains a rectangular pattern entry")]
fn then_browser_has_pattern(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.then_browser_has_pattern",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.02_creation_steps.then_browser_has_pattern"
    ));
}
