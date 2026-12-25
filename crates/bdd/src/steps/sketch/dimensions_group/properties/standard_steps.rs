// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the standard tolerances in the texts of the dimensions.

use super::{super::line_tool, tables, window};
use crate::{
    steps::{expect, sketch::pick},
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The angle of the scenarios with its standard tolerance, as the view writes it.
pub(super) const ANGLE: &str = "149.35 \u{B1} 2.00";
const LENGTH: &str = "60 \u{B1} 1";
const DEGREES: f64 = 149.349_828;

#[then("the visible default linear annotations gain plus-or-minus 1")]
#[given("the visible default linear annotations display plus-or-minus 1")]
fn length_with_standard(world: &mut BddWorld) {
    expect::label_shown(world, LENGTH);
}

#[then("the visible default linear annotations lose plus-or-minus 1")]
fn length_without_standard(world: &mut BddWorld) {
    expect::label_shown(world, "60");
}

#[given(
    "the user enables Show Tolerance and applies standard Linear 0.123 tolerance 1 mm and Angular 0.12 tolerance 2 degrees"
)]
fn standards_in_view(world: &mut BddWorld) {
    tables::display(world, "Show Tolerance");
    tables::prepare(world, [true, false]);
}

#[given("Use Standard Tolerancing Values is checked with Linear 0.123 and tolerance 1 mm")]
fn standard_in_use(world: &mut BddWorld) {
    expect::widget_checked(world, &[tables::USE], true);
    tables::row_is(world, tables::LINEAR);
}

fn stop_use(world: &mut BddWorld) {
    window::document(world);
    tables::check(world, tables::USE, false);
    window::apply(world);
}

#[when("Use Standard Tolerancing Values is unchecked and Apply is clicked")]
#[when("Use Standard Tolerancing Values is cleared and Apply is clicked")]
fn use_is_cleared(world: &mut BddWorld) {
    stop_use(world);
}

#[given(
    "Document Settings is open with Show Tolerance selected and Use Standard Tolerancing Values checked"
)]
fn page_with_standard(world: &mut BddWorld) {
    window::document(world);
    window::shows(world, &[(tables::DISPLAY, "Show Tolerance")]);
    expect::widget_checked(world, &[tables::USE], true);
}

#[when("an Angular row with precision 0.12 and tolerance 2 deg is confirmed with OK")]
fn accept_angular(world: &mut BddWorld) {
    tables::row(world, tables::ANGULAR);
    window::accept(world);
}

#[when("two oblique curves are selected in a cleared General Dimension command")]
fn select_lines(world: &mut BddWorld) {
    // Line 0 has the dimensions of 30 mm and 60 mm; the other two have the angle.
    let lines = [2, 1].map(|number| line_tool::curve(world, number));
    line_tool::select(world, &lines);
}

#[when("the angular d79 annotation is placed and its initial value is accepted with Return")]
fn place_angle(world: &mut BddWorld) {
    pick::click(world, pick::Target::Sector(DEGREES));
    expect::text_shown(world, &["Edit Dimension : d79"]);
    line_tool::accept(world);
}

#[given(
    "the user enables Show Tolerance, Use and Export and applies an Angular 0.12 row with tolerance 2 degrees"
)]
#[given("the user applies an Angular 0.12 standard tolerance row with magnitude 2 degrees")]
fn angular_standard(world: &mut BddWorld) {
    tables::display(world, "Show Tolerance");
    tables::check(world, tables::USE, true);
    tables::check(world, tables::EXPORT, true);
    tables::row(world, tables::ANGULAR);
    window::apply(world);
    window::cancel(world);
}

#[given("d79 displays 149.35 plus/minus 2.00")]
#[then("the annotation displays 149.35 plus/minus 2.00")]
#[then("the annotation again displays 149.35 plus/minus 2.00")]
fn angle_with_standard(world: &mut BddWorld) {
    expect::label_shown(world, ANGLE);
}

#[then("the annotation displays 149.35 without the tolerance suffix")]
fn angle_without_standard(world: &mut BddWorld) {
    expect::label_shown(world, "149.35");
}

#[then("Export remains checked and the Angular table row remains present")]
fn export_and_row(world: &mut BddWorld) {
    expect::widget_checked(world, &[tables::EXPORT], true);
    tables::row_is(world, tables::ANGULAR);
}

#[when("Use is checked again and OK is clicked")]
fn use_and_accept(world: &mut BddWorld) {
    tables::check(world, tables::USE, true);
    window::accept(world);
}

#[then("the dialog closes and the annotation again displays 149.35 plus/minus 2.00")]
fn closed_with_standard(world: &mut BddWorld) {
    expect::text_absent(world, &[window::FIELDS]);
    angle_with_standard(world);
}

#[when("d79 Dimension Properties is opened")]
fn open_angle(world: &mut BddWorld) {
    window::open(world, "d79");
}

#[then("precision is 0.12 and Tolerance Type is Default")]
fn default_angle(world: &mut BddWorld) {
    window::shows(world, &[("Precision", "0.12"), ("Type", "Default")]);
}

#[then("the disabled Upper and Lower magnitude fields display 2.00 deg")]
#[then("the immediate disabled tolerance fields still display 2.00 deg")]
fn angle_limits(world: &mut BddWorld) {
    window::fixed_limits(world, "2.00 deg");
}

#[then("Document Settings retains Angular precision 0.12 and tolerance 2 deg")]
fn angular_kept(world: &mut BddWorld) {
    window::document(world);
    tables::row_is(world, tables::ANGULAR);
}

#[given(
    "Dimension Properties is open for d79 at precision 0.12, displaying 149.35 plus/minus 2.00"
)]
fn angle_window(world: &mut BddWorld) {
    window::open(world, "d79");
    window::shows(world, &[("Precision", "0.12")]);
    angle_with_standard(world);
}

fn precision(world: &mut BddWorld, decimals: &str) {
    crate::steps::drawing::panel_fields::choose_option(world, "Precision", decimals);
}

#[when("per-dimension precision 0.123 is selected and Apply is clicked")]
fn finer_angle(world: &mut BddWorld) {
    precision(world, "0.123");
    window::apply(world);
}

#[then("the annotation displays 149.350 without a tolerance suffix")]
fn finer_text(world: &mut BddWorld) {
    expect::label_shown(world, "149.350");
}

#[then("precision remains 0.123 and Default Upper and Lower display 0.00 deg")]
fn no_standard_for_precision(world: &mut BddWorld) {
    window::shows(world, &[("Precision", "0.123"), ("Type", "Default")]);
    window::fixed_limits(world, "0.00 deg");
}

#[when("precision 0.12 is selected and OK is clicked")]
fn first_precision(world: &mut BddWorld) {
    precision(world, "0.12");
    window::accept(world);
}

#[given("Show Tolerance, Use and Export are checked")]
fn all_options(world: &mut BddWorld) {
    tables::display(world, "Show Tolerance");
    tables::check(world, tables::USE, true);
    tables::check(world, tables::EXPORT, true);
    window::apply(world);
}

#[when("Export is cleared and Apply clicked")]
fn clear_export(world: &mut BddWorld) {
    window::document(world);
    tables::check(world, tables::EXPORT, false);
    window::apply(world);
}

#[then("Use remains checked and the rows remain present")]
fn use_and_rows(world: &mut BddWorld) {
    tables::options_are(world, [true, false]);
    tables::both_rows_are(world);
}

#[then("the visible angular and linear tolerance annotations remain")]
fn both_texts(world: &mut BddWorld) {
    expect::label_shown(world, ANGLE);
    expect::text_shown(world, &["10 \u{B1} 1"]);
}

#[when("Cancel closes the applied dialog and d96 Properties is reopened")]
fn open_diameter(world: &mut BddWorld) {
    window::cancel(world);
    window::open(world, "d96");
}

#[then("d96 remains Default with disabled Upper and Lower magnitudes 1.000 mm")]
fn diameter_limits(world: &mut BddWorld) {
    window::shows(world, &[("Type", "Default")]);
    window::fixed_limits(world, "1.000 mm");
}

#[then("Use is checked and Export is unchecked")]
fn only_use(world: &mut BddWorld) {
    tables::options_are(world, [true, false]);
}

#[then("the dialog closes with the initial checkbox combination restored")]
fn options_restored(world: &mut BddWorld) {
    expect::text_absent(world, &[window::FIELDS]);
    window::document(world);
    tables::options_are(world, [true, true]);
}
