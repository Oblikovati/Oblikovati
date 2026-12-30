// SPDX-License-Identifier: GPL-2.0-only
//! Mouse and keyboard work on the Document Settings page of the window.

use super::{super::ops, window};
use crate::{
    steps::{
        drawing::panel_fields::{choose_option, enter_text},
        expect,
    },
    world::BddWorld,
};

pub(super) const USE: &str = "Use Standard Tolerancing Values";
pub(super) const EXPORT: &str = "Export Standard Tolerance Values";
pub(super) const DISPLAY: &str = "Modeling Dimension Display";
/// The standard rows of almost all scenarios: the decimals, and the size without its unit.
pub(super) const LINEAR: (&str, &str, &str) = ("Linear", "0.123", "1");
pub(super) const ANGULAR: (&str, &str, &str) = ("Angular", "0.12", "2");

/// Set a check box to `wanted`; a click changes it only when it has the other state.
///
/// # Example
/// `tables::check(world, tables::USE, true)`
pub(super) fn check(world: &mut BddWorld, label: &str, wanted: bool) {
    let nodes = world.query_widgets().expect("query widgets");
    let found = nodes.iter().find(|node| node.name == label);
    let found = found.unwrap_or_else(|| panic!("check box {label:?}: expected on the page"));
    if found.checked != wanted {
        ops::click_ui(world, label);
    }
    expect::widget_checked(world, &[label], wanted);
}

/// The states of Use and Export.
///
/// # Example
/// `tables::options_are(world, [true, false])`
pub(super) fn options_are(world: &BddWorld, [in_use, exported]: [bool; 2]) {
    expect::widget_checked(world, &[USE], in_use);
    expect::widget_checked(world, &[EXPORT], exported);
}

fn cell(table: &str, column: &str) -> String {
    format!("{table} Row 1 {column}")
}

/// Fill the first row of a table; a new row comes from "Click to add".
///
/// # Example
/// `tables::row(world, tables::LINEAR)`
pub(super) fn row(world: &mut BddWorld, (table, decimals, size): (&str, &str, &str)) {
    let nodes = world.query_widgets().expect("query widgets");
    let place = cell(table, "Precision");
    if !nodes.iter().any(|node| node.name == place) {
        ops::click_ui(world, &format!("Click to add {table}"));
    }
    choose_option(world, &place, decimals);
    enter_text(world, &cell(table, "Tolerance"), size);
}

/// The first row of a table has these values, as "1 mm" or "2 deg".
///
/// # Example
/// `tables::row_is(world, tables::ANGULAR)`
pub(super) fn row_is(world: &BddWorld, (table, decimals, size): (&str, &str, &str)) {
    let unit = if table == "Linear" { "mm" } else { "deg" };
    expect::field_value(world, &cell(table, "Precision"), decimals);
    expect::field_value(world, &cell(table, "Tolerance"), &format!("{size} {unit}"));
}

/// Both standard rows are in their tables.
///
/// # Example
/// `tables::both_rows_are(world)`
pub(super) fn both_rows_are(world: &BddWorld) {
    row_is(world, LINEAR);
    row_is(world, ANGULAR);
}

/// The table has no row, and the user can add one.
///
/// # Example
/// `tables::is_empty(world, "Angular")`
pub(super) fn is_empty(world: &BddWorld, table: &str) {
    expect::text_absent(world, &[&cell(table, "Precision")]);
    expect::text_shown(world, &[&format!("Click to add {table}")]);
}

/// Select the header of the first row and press Delete.
///
/// # Example
/// `tables::delete_row(world, "Angular")`
pub(super) fn delete_row(world: &mut BddWorld, table: &str) {
    ops::click_ui(world, &format!("{table} Row 1 Header"));
    ops::tap_key(world, "Delete");
    is_empty(world, table);
}

/// Open the page, set both options and both standard rows, and apply them.
///
/// # Example
/// `tables::prepare(world, [true, false])`
pub(super) fn prepare(world: &mut BddWorld, [in_use, exported]: [bool; 2]) {
    window::document(world);
    row(world, LINEAR);
    row(world, ANGULAR);
    check(world, USE, in_use);
    check(world, EXPORT, exported);
    window::apply(world);
}

/// Choose what the texts of the dimensions show.
///
/// # Example
/// `tables::display(world, "Show Tolerance")`
pub(super) fn display(world: &mut BddWorld, mode: &str) {
    window::document(world);
    choose_option(world, DISPLAY, mode);
}
