// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the menu Dimension Display and of a dimension with a formula: `sketch/dimension-settings`.

use super::{
    super::{annotation, ops},
    tables, window,
};
use crate::{
    steps::{expect, sketch::pick},
    world::BddWorld,
};
use cucumber::{given, then, when};

const MENU: &str = "Dimension Display";
const FORMULA: &str = "fx:80 \u{B1} 1";

fn open_displays(world: &mut BddWorld) {
    pick::right_click(world, pick::Target::Empty);
    expect::text_shown(world, &[MENU]);
    ops::click_ui(world, MENU);
    expect::text_shown(world, &["Precise Value"]);
}

/// The first Escape closes the list, and the second one closes the menu.
fn close_menu(world: &mut BddWorld) {
    annotation::escape(world, 2);
    expect::text_absent(world, &[MENU]);
}

fn is_checked(world: &BddWorld, display: &str) {
    expect::widget_checked(world, &[display], true);
}

#[given("Tolerance display is selected in the fixture sketch")]
#[given("Dimension Display is initially set to Tolerance")]
fn starts_with_tolerance(world: &mut BddWorld) {
    open_displays(world);
    is_checked(world, "Tolerance");
    close_menu(world);
}

#[given("Dimension Display has Value checked")]
fn starts_with_value(world: &mut BddWorld) {
    open_displays(world);
    is_checked(world, "Value");
    close_menu(world);
}

#[when("the user open the sketch context menu and choose Dimension Display then Name")]
fn choose_name(world: &mut BddWorld) {
    open_displays(world);
    annotation::choose_row(world, "Name");
}

#[when("the user choose Dimension Display then Tolerance from the canvas context menu")]
fn choose_tolerance(world: &mut BddWorld) {
    open_displays(world);
    annotation::choose_row(world, "Tolerance");
}

#[when("the user reopen Dimension Display")]
fn reopen_displays(world: &mut BddWorld) {
    open_displays(world);
}

#[when(regex = r"^the user choose (Value|Expression|Precise Value)$")]
fn choose_display(world: &mut BddWorld, display: String) {
    let nodes = world.query_widgets().expect("query widgets");
    if !nodes.iter().any(|node| node.name == MENU) {
        open_displays(world);
    }
    annotation::choose_row(world, &display);
}

#[then(regex = r"^(Tolerance|Name|Expression|Precise Value) is checked$")]
fn display_is_checked(world: &mut BddWorld, display: String) {
    is_checked(world, &display);
}

#[then("labels include d17 and (d18)")]
fn names_shown(world: &mut BddWorld) {
    expect::label_shown(world, "d17");
    expect::label_shown(world, "(d18)");
}

#[then("labels include d17 = 127.910725 deg, (d18 = 8) and fx:d1 = d0")]
fn formulas_shown(world: &mut BddWorld) {
    for label in ["d17 = 127.910725 deg", "(d18 = 8)", "fx:d1 = d0"] {
        expect::label_shown(world, label);
    }
}

#[then("numeric labels including (8) are displayed")]
fn numbers_shown(world: &mut BddWorld) {
    expect::label_shown(world, "(8)");
    expect::label_shown(world, "127.91");
}

#[given("the user enables Show Tolerance and both standard-tolerance options in Document Settings")]
fn enable_standards(world: &mut BddWorld) {
    window::work_with(world, "d150");
    tables::display(world, "Show Tolerance");
    tables::check(world, tables::USE, true);
    tables::check(world, tables::EXPORT, true);
}

#[given(
    "the user sets the linear 0.123 row to ±1 mm and the angular 0.12 row to ±2 degrees and applies the settings"
)]
fn apply_standards(world: &mut BddWorld) {
    tables::prepare(world, [true, true]);
    window::cancel(world);
}

#[given("the user selects Tolerance dimension display and the fx:80 ±1 annotation is visible")]
fn formula_with_standard(world: &mut BddWorld) {
    starts_with_tolerance(world);
    expect::label_shown(world, FORMULA);
}

#[when("the user open its Dimension Properties")]
fn open_formula(world: &mut BddWorld) {
    window::open(world, "d150");
}

#[then("Name is d150 and nominal Value is 80.000 mm")]
fn formula_values(world: &mut BddWorld) {
    window::shows(world, &[("Name", "d150"), ("Value", "80.000 mm")]);
}

#[then("Precision is 0.123 and tolerance Type is Default")]
fn formula_format(world: &mut BddWorld) {
    window::shows(world, &[("Precision", "0.123"), ("Type", "Default")]);
}

#[when("the user choose Document Settings")]
fn open_page(world: &mut BddWorld) {
    window::document(world);
}

#[then("Show Tolerance is selected")]
fn tolerance_chosen(world: &mut BddWorld) {
    window::shows(world, &[(tables::DISPLAY, "Show Tolerance")]);
}

#[then("both standard-tolerance options are checked")]
fn standards_on(world: &mut BddWorld) {
    tables::options_are(world, [true, true]);
}

#[then("the linear 0.123 row has ±1 mm and angular 0.12 row has ±2 degrees")]
fn standard_rows(world: &mut BddWorld) {
    tables::both_rows_are(world);
}

#[then("the unchanged dialog closes")]
fn window_closes(world: &mut BddWorld) {
    window::is_closed(world);
    expect::label_shown(world, FORMULA);
}
