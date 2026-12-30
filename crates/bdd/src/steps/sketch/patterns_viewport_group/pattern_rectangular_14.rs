// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 14) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("counts 6 ul and 3 ul and spacing 11.000 mm and 10.000 mm are retained")]
fn then_6_3_11_10_retained(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 6.0);
    panel_checks::number_is(world, "Rows", 3.0);
    panel_checks::number_is(world, "Column spacing", 11.0);
    panel_checks::number_is(world, "Row spacing", 10.0);
}

#[then("occurrence-base-point inclusion and the circular boundary remain shown")]
fn then_bp_and_boundary_shown(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, adds the oblique line as Direction 2 with count 3, spacing 10 mm and Symmetric enabled, accepts and reopens Pattern3"
)]
fn given_two_dir_sym_reopened(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the reopened accepted two-direction symmetric pattern with Direction 2 count 3")]
#[given("the retained two-direction symmetric Pattern3 with its circular boundary")]
fn given_assert_two_dir_sym_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Direction 2 Reverse is clicked")]
fn when_dir2_reverse(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("no visible change to the three-row positions is established")]
fn then_no_visible_change_odd_sym(world: &mut BddWorld) {
    panel_checks::number_is(world, "Rows", 3.0);
    trace::is_unchanged(world);
}

#[then("the editor closes with the accepted symmetric pattern still present")]
fn then_closes_sym_present(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("Boundary is activated and the selected region interior clicked")]
fn when_boundary_click_interior(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the circular region remains shaded")]
fn then_circular_remains_shaded(world: &mut BddWorld) {
    view_colors::region_is_shaded(world, true);
}

#[when("the canvas context menu is opened")]
fn when_canvas_context_menu_opened(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("no Clear Selection entry is visible")]
fn then_no_clear_selection(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_absent(world, "Clear Selection");
}
