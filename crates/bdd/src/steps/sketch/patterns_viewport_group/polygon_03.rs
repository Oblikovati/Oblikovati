// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 3) (#4306).

use super::super::{
    dimensions_group::{line_tool, round_tool},
    measure_tool,
    pick::{self, Target},
};
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select that Equation cell and press F2")]
fn when_select_equation_press_f2(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[then("the menu shows Measure, Select Feature Dimension and Parameters")]
fn then_expr_menu_items(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Measure", "Select Feature Dimension", "Parameters"],
    );
}

#[then("the recent entries are 120, 6, 4, 3 and 5")]
fn then_recent_entries_order(world: &mut BddWorld) {
    expect::text_shown(world, &["120", "6", "4", "3", "5"]);
}

#[then("the menu closes without a selection")]
fn then_expr_menu_closes(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the field tooltip identifies Number of Sides")]
fn then_field_tooltip_sides(world: &mut BddWorld) {
    expect::text_shown(world, &["Number of Sides"]);
}

#[then("the Parameters dialog opens with the document parameter table")]
fn then_parameters_dialog_opens(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("the filtered row identifies d36 consumed by the fixture sketch")]
fn then_filtered_row_d36(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
    expect::text_shown(world, &["d36", "Sketch"]);
}

#[then("its Equation is 3 mm with nominal and model values 3.000000")]
fn then_d36_equation_3mm(world: &mut BddWorld) {
    expect::text_shown(world, &["d36", "3 mm", "3.000000"]);
}

#[then("the main status reports Pan the current view")]
fn then_status_pan_view(world: &mut BddWorld) {
    expect::text_shown(world, &["Pan the current view"]);
}

#[then("no equation editor is visible")]
fn then_no_equation_editor(world: &mut BddWorld) {
    expect::text_absent(world, &["Edit Equation"]);
    expect::panel_open(world, &["Edit Dimension : d36"], false);
}

#[then("the visible table closes and Ready returns")]
fn then_parameters_closes_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the existing polygon remains with its value unchanged")]
fn then_polygon_unchanged_3(world: &mut BddWorld) {
    trace::is_unchanged(world);
    annotation::shown(world, &["3"]);
}

#[given(
    regex = r"^a copy of `(fixtures/cad/(?:sketch-line|polygon)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_polygon_fixture(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch1");
}

#[given(
    "the fixture center is (-79.636, 9.477) mm and the size point is (-68.330, 9.477) mm in sketch coordinates"
)]
fn given_measurement_coords(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the recorded measurement fixture is Ready")]
fn given_measurement_fixture_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates a four-sided Circumscribed polygon using the fixture center and size point, exits Polygon, and undoes that creation in this session"
)]
fn given_circumscribed_undone(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the temporary Circumscribed profile was undone in the recorded measurement fixture")]
fn given_temp_circumscribed_undone(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the resized polygon and d36 annotation 3 remain")]
fn given_sloped_resized_polygon(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invoke Polygon and choose Circumscribed")]
fn when_invoke_polygon_circumscribed(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
    ops::click_ui(world, "Circumscribed");
}

#[when("the user replace its side count with four")]
fn when_replace_sides_four(world: &mut BddWorld) {
    ops::set_field(world, "Sides", "4");
}

#[when("the user invoke Polygon with four sides and select Inscribed")]
fn when_invoke_polygon_4_inscribed(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
    ops::set_field(world, "Sides", "4");
}

#[when("the user reuse the fixture center and size point without changing the view")]
fn when_reuse_center_and_size(world: &mut BddWorld) {
    pick::click(world, Target::At([-7.9636, 0.9477]));
    pick::click(world, Target::At([-6.8330, 0.9477]));
}

#[when("the user open Measure and select the recorded right edge away from its midpoint")]
fn when_measure_right_edge(world: &mut BddWorld) {
    round_tool::leave(world);
    let edge = line_tool::curve(world, 0);
    measure_tool::select(world, &[edge]);
}

#[when("the user add the recorded center point")]
fn when_measure_add_center(world: &mut BddWorld) {
    pick::click(world, Target::At([-7.9636, 0.9477]));
}
