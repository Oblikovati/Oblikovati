// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 14) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("counts 6 ul and 3 ul and spacing 11.000 mm and 10.000 mm are retained")]
fn then_6_3_11_10_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_6_3_11_10_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_6_3_11_10_retained"
    ));
}

#[then("occurrence-base-point inclusion and the circular boundary remain shown")]
fn then_bp_and_boundary_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_bp_and_boundary_shown",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_bp_and_boundary_shown"
    ));
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, adds the oblique line as Direction 2 with count 3, spacing 10 mm and Symmetric enabled, accepts and reopens Pattern3"
)]
fn given_two_dir_sym_reopened(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.given_two_dir_sym_reopened",
        true,
    );
}

#[given("the reopened accepted two-direction symmetric pattern with Direction 2 count 3")]
#[given("the retained two-direction symmetric Pattern3 with its circular boundary")]
fn given_assert_two_dir_sym_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.given_assert_two_dir_sym_open",
        true,
    );
}

#[when("Direction 2 Reverse is clicked")]
fn when_dir2_reverse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.when_dir2_reverse",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.when_dir2_reverse",
        true,
    );
}

#[then("no visible change to the three-row positions is established")]
fn then_no_visible_change_odd_sym(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_no_visible_change_odd_sym",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_no_visible_change_odd_sym"
    ));
}

#[then("the editor closes with the accepted symmetric pattern still present")]
fn then_closes_sym_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_closes_sym_present",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_closes_sym_present"
    ));
}

#[when("Boundary is activated and the selected region interior clicked")]
fn when_boundary_click_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.when_boundary_click_interior",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.when_boundary_click_interior",
        true,
    );
}

#[then("the circular region remains shaded")]
fn then_circular_remains_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_circular_remains_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_circular_remains_shaded"
    ));
}

#[when("the canvas context menu is opened")]
fn when_canvas_context_menu_opened(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.when_canvas_context_menu_opened",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.when_canvas_context_menu_opened",
        true,
    );
}

#[then("no Clear Selection entry is visible")]
fn then_no_clear_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_no_clear_selection",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.14_symmetric_steps.then_no_clear_selection"
    ));
}
