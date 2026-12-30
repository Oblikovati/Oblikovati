// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 14) (#4306).

use super::{
    ops,
    pattern_panel::{self, BASE_POINTS, RECTANGULAR},
    rectangular_setups::{self as setups},
    rectangular_tool::{self as tool, Axis},
};
use crate::{
    steps::{
        expect,
        sketch::{
            curve_format, panel_checks,
            pick::{self, Target},
            transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("counts 6 ul and 3 ul and spacing 11.000 mm and 10.000 mm are retained")]
fn then_6_3_11_10_retained(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    tool::shows(world, 2, [3.0, 10.0]);
}

#[then("occurrence-base-point inclusion and the circular boundary remain shown")]
fn then_bp_and_boundary_shown(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
    tool::is_shaded(world, setups::WIDE);
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, adds the oblique line as Direction 2 with count 3, spacing 10 mm and Symmetric enabled, accepts and reopens Pattern3"
)]
fn given_two_dir_sym_reopened(world: &mut BddWorld) {
    setups::edit_symmetric_six(world);
    tool::pick_direction(world, 2, Axis::Oblique);
    tool::set_values(world, 2, ["3", "10"]);
    set_option(world, "Direction 2 Symmetric", true);
    pattern_panel::accept(world);
    pattern_panel::edit(world, 3);
}

#[given("the reopened accepted two-direction symmetric pattern with Direction 2 count 3")]
#[given("the retained two-direction symmetric Pattern3 with its circular boundary")]
fn given_assert_two_dir_sym_open(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    tool::shows(world, 2, [3.0, 10.0]);
    setups::three_rows_are_shown(world);
}

#[when("Direction 2 Reverse is clicked")]
fn when_dir2_reverse(world: &mut BddWorld) {
    let clicked = world.click_widget_with_role("Direction 2 Reverse", "check box");
    clicked.expect("click Reverse of Direction 2");
}

#[then("no visible change to the three-row positions is established")]
fn then_no_visible_change_odd_sym(world: &mut BddWorld) {
    panel_checks::number_is(world, "Rows", 3.0);
    setups::three_rows_are_shown(world);
}

#[then("the editor closes with the accepted symmetric pattern still present")]
fn then_closes_sym_present(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    expect::browser_rows(world, &["Rectangular Pattern3"], true);
    setups::three_rows_are_shown(world);
}

#[when("Boundary is activated and the selected region interior clicked")]
fn when_boundary_click_interior(world: &mut BddWorld) {
    ops::click_ui(world, "Boundary");
    pick::look_at_sketch(world);
    pick::click(world, Target::At(setups::WIDE.inside));
}

#[then("the circular region remains shaded")]
fn then_circular_remains_shaded(world: &mut BddWorld) {
    tool::is_shaded(world, setups::WIDE);
}

#[when("the canvas context menu is opened")]
fn when_canvas_context_menu_opened(world: &mut BddWorld) {
    pick::right_click(world, Target::At(setups::WIDE.beside));
}

#[then("no Clear Selection entry is visible")]
fn then_no_clear_selection(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_absent(world, "Clear Selection");
}
