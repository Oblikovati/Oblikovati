// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Document Settings page: the display, the options, and the tables.

use super::{super::ops, tables, window};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

#[then(
    "Modeling Dimension Display is Show Value with linear precision 0.123 and angular precision 0.12"
)]
fn first_settings(world: &mut BddWorld) {
    let fields = [
        (tables::DISPLAY, "Show Value"),
        ("Linear Precision", "0.123"),
        ("Angular Precision", "0.12"),
    ];
    window::shows(world, &fields);
}

#[then("Use Standard Tolerancing Values and Export Standard Tolerance Values are unchecked")]
fn options_off(world: &mut BddWorld) {
    tables::options_are(world, [false, false]);
}

#[then("the Linear and Angular tables are empty")]
fn no_rows(world: &mut BddWorld) {
    tables::is_empty(world, "Linear");
    tables::is_empty(world, "Angular");
}

#[then("the Angular table remains empty")]
#[then("Angular remains empty")]
#[given("the Angular table is empty")]
fn no_angular_row(world: &mut BddWorld) {
    tables::is_empty(world, "Angular");
}

#[given("the user enables Show Tolerance in Document Settings and confirms it in this session")]
#[when("the user choose Document Settings > Show Tolerance and click OK")]
fn show_tolerance(world: &mut BddWorld) {
    tables::display(world, "Show Tolerance");
    window::accept(world);
}

#[given("the document uses Show Value display")]
fn shows_values(world: &mut BddWorld) {
    window::document(world);
    window::shows(world, &[(tables::DISPLAY, "Show Value")]);
    window::cancel(world);
}

#[then("the annotation returns to plain 6")]
fn plain_circle(world: &mut BddWorld) {
    expect::label_shown(world, "6");
}

#[then("the annotation again displays 6 plus-or-minus 0.1")]
#[then("d28 displays 6 plus-or-minus 0.1 using the document locale")]
fn circle_with_tolerance(world: &mut BddWorld) {
    expect::label_shown(world, "6 \u{B1} 0.1");
}

#[when("the user undo and redo the display transaction")]
fn undo_and_redo(world: &mut BddWorld) {
    ops::undo(world);
    plain_circle(world);
    ops::redo(world);
}

#[then("the plain value and tolerance annotations alternate respectively")]
fn tolerance_is_back(world: &mut BddWorld) {
    circle_with_tolerance(world);
}

#[when("the user undo the display transaction and the earlier Apply transaction")]
fn undo_both(world: &mut BddWorld) {
    ops::undo(world);
    plain_circle(world);
    ops::undo(world);
}

#[given(
    "the user enables Show Tolerance and clears both standard tolerance tables in Document Settings"
)]
fn empty_tables(world: &mut BddWorld) {
    tables::display(world, "Show Tolerance");
    window::apply(world);
    no_rows(world);
}

#[given("Export Standard Tolerance Values is unchecked")]
#[then("Export Standard Tolerance Values remains unchecked")]
fn export_is_off(world: &mut BddWorld) {
    expect::widget_checked(world, &[tables::EXPORT], false);
}

#[when("Use Standard Tolerancing Values is checked")]
#[when("Use is checked")]
fn check_use(world: &mut BddWorld) {
    tables::check(world, tables::USE, true);
}

#[then("Use Standard Tolerancing Values remains checked")]
fn use_is_on(world: &mut BddWorld) {
    expect::widget_checked(world, &[tables::USE], true);
}

#[when("a Linear row is added with precision 0.123 and tolerance 1")]
fn add_linear(world: &mut BddWorld) {
    tables::row(world, tables::LINEAR);
}

#[when("an Angular row is added")]
fn add_angular(world: &mut BddWorld) {
    ops::click_ui(world, "Click to add Angular");
}

#[when("precision 0.12 is selected and magnitude 2 is entered")]
fn fill_angular(world: &mut BddWorld) {
    tables::row(world, tables::ANGULAR);
}

#[then("the dialog retains the Angular row 0.12 with magnitude 2")]
#[then("the Angular row is restored with precision 0.12 and tolerance 2 deg")]
#[then("the Angular row is present again with precision 0.12 and tolerance 2 deg")]
#[then("Angular precision 0.12 with tolerance 2 deg remains")]
fn angular_row(world: &mut BddWorld) {
    tables::row_is(world, tables::ANGULAR);
}

#[then("the Linear row retains precision 0.123 and tolerance 1 mm")]
#[then("Linear precision 0.123 with tolerance 1 mm remains")]
#[then("Linear precision 0.123 and tolerance 1 mm remains")]
fn linear_row(world: &mut BddWorld) {
    tables::row_is(world, tables::LINEAR);
}

#[then("the Linear and Angular row contents remain in the dialog")]
#[then("Linear 0.123 with 1 mm and Angular 0.12 with 2 deg remain")]
fn both_rows(world: &mut BddWorld) {
    tables::both_rows_are(world);
}

#[when("Cancel closes the dialog and Document Settings is reopened")]
fn cancel_and_look(world: &mut BddWorld) {
    window::cancel(world);
    window::document(world);
}

#[when("OK closes the dialog and Document Settings is reopened")]
fn accept_and_look(world: &mut BddWorld) {
    window::accept(world);
    window::document(world);
}

#[given(
    "the user opens Document Settings, enables Use Standard Tolerancing Values and applies a Linear row with precision 0.123 and tolerance 1 mm"
)]
fn use_with_linear(world: &mut BddWorld) {
    window::document(world);
    check_use(world);
    add_linear(world);
    window::apply(world);
}

#[given(
    "the user enables standard tolerances and applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
fn use_with_both(world: &mut BddWorld) {
    tables::prepare(world, [true, false]);
}

#[given(
    regex = r"^the user applies Linear 0\.123 with tolerance 1 mm and Angular 0\.12 with tolerance 2 degrees(?: in Document Settings)?$"
)]
fn both_rows_only(world: &mut BddWorld) {
    tables::prepare(world, [false, false]);
}

/// The options that the scenario needs before its first action.
fn set_options(world: &mut BddWorld, wanted: [bool; 2]) {
    window::document(world);
    tables::check(world, tables::USE, wanted[0]);
    tables::check(world, tables::EXPORT, wanted[1]);
    if world.find_widget("Apply").is_ok_and(|apply| apply.enabled) {
        window::apply(world);
    }
}

#[given("Use Standard Tolerancing Values is off")]
fn use_off(world: &mut BddWorld) {
    set_options(world, [false, false]);
}

#[given("Export is on and Use is off")]
fn only_export(world: &mut BddWorld) {
    set_options(world, [false, true]);
}

#[given("Use is on and Export is off")]
#[given("Use is checked and Export is clear")]
fn only_use(world: &mut BddWorld) {
    set_options(world, [true, false]);
}

#[given("Use and Export standard tolerances are checked")]
fn use_and_export(world: &mut BddWorld) {
    set_options(world, [true, true]);
}

#[when("its row header is selected and Delete is pressed")]
#[when("the Angular row header is selected and Delete is pressed")]
fn delete_angular(world: &mut BddWorld) {
    tables::delete_row(world, "Angular");
}

#[then("the Angular row disappears and the add prompt remains")]
fn angular_is_gone(world: &mut BddWorld) {
    tables::is_empty(world, "Angular");
}

#[then("the row disappears from the current table and Apply remains disabled")]
fn deletion_waits(world: &mut BddWorld) {
    tables::is_empty(world, "Angular");
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("Export Standard Tolerance Values is checked and Apply is clicked")]
fn apply_export(world: &mut BddWorld) {
    tables::check(world, tables::EXPORT, true);
    window::apply(world);
}

#[then("Export Standard Tolerance Values remains checked and Use remains unchecked")]
fn export_without_use(world: &mut BddWorld) {
    tables::options_are(world, [false, true]);
}

#[then("Angular is empty and Use and Export are checked")]
fn combined_change(world: &mut BddWorld) {
    window::applied(world);
    tables::is_empty(world, "Angular");
    tables::options_are(world, [true, true]);
}

#[then("Use and Export remain checked")]
fn both_options(world: &mut BddWorld) {
    tables::options_are(world, [true, true]);
}
