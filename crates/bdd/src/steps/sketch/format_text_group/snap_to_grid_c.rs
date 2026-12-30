// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `snap-to-grid` (#4306).

use super::{ops, snap_tool};
use crate::steps::expect;
use crate::steps::sketch::patterns_viewport_group::ops::set_field;
use crate::steps::sketch::{panel_checks, widget_state};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the MCAD Software uses a disposable copy of `fixtures/preferences/snap-to-grid-scenario03` as its application configuration"
)]
fn use_disposable_scenario03_preferences(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Application Options Sketch, enables Grid lines and Minor grid lines, disables Grid lines again, applies the settings and closes the options"
)]
fn setup_minor_grid_in_application_options(world: &mut BddWorld) {
    // The profile of the scenario has Snap to Grid off.
    snap_tool::apply_switches(
        world,
        &[
            ("Snap to Grid", false),
            (snap_tool::GRID, false),
            (snap_tool::MINOR_GRID, true),
        ],
    );
}

#[when("the user opens Tools Application Options Sketch")]
fn open_tools_application_options_sketch(world: &mut BddWorld) {
    snap_tool::open_options(world);
}

#[then("Snap to grid and Grid lines are unchecked")]
fn snap_and_grid_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Snap to Grid", snap_tool::GRID], false);
}

#[then("Minor grid lines and Axes are checked")]
fn minor_grid_and_axes_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &[snap_tool::MINOR_GRID, "Show Axes"], true);
}

#[when("the user closes Application Options and open Document Settings Sketch")]
fn close_options_and_open_document_settings_sketch(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    snap_tool::open_document_page(world);
}

#[then("Snap Spacing X and Y each display 1.000 mm")]
fn snap_spacing_displays_1mm(world: &mut BddWorld) {
    expect::text_shown(world, &["1.000 mm"]);
}

#[then("Grid Display shows 2 snaps per minor and 10 minor lines per major")]
fn grid_display_shows_2_and_10(world: &mut BddWorld) {
    panel_checks::number_is(world, "Snaps per Minor Line", 2.0);
    panel_checks::number_is(world, "Minor Lines per Major Line", 10.0);
}

#[when("the user clicks Cancel without typing into a field")]
fn click_cancel_without_typing(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Document Settings closes")]
fn document_settings_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Document Settings"], false);
}

#[given("the fixture sketch has document X and Y snap spacing 1 mm")]
fn fixture_sketch_spacing_1mm(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("document X and Y snap spacing are each set to 1 mm")]
fn document_spacing_set_to_1mm(world: &mut BddWorld) {
    snap_tool::apply_steps(world, [1.0, 1.0]);
}

#[when("the user opens Document Settings Sketch")]
#[when("Document Settings Sketch is reopened")]
fn when_open_document_settings_sketch(world: &mut BddWorld) {
    snap_tool::open_document_page(world);
}

#[when("X is replaced by 5 and Y by 3 using separate inputs")]
fn replace_x_5_and_y_3(world: &mut BddWorld) {
    snap_tool::type_steps(world, [5.0, 3.0]);
}

#[when("Apply is clicked and Document Settings closed")]
fn apply_and_close_document_settings(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::panel_open(world, &["Document Settings"], false);
}

#[then("X displays 5.000 mm and Y displays 3.000 mm")]
fn x_5mm_y_3mm(world: &mut BddWorld) {
    snap_tool::steps_are(world, [5.0, 3.0]);
}

#[then("grid intervals remain 2 snaps per minor and 10 minor lines per major")]
fn intervals_remain_2_and_10(world: &mut BddWorld) {
    grid_display_shows_2_and_10(world);
}

#[when("Cancel is clicked without changing those fields")]
fn cancel_without_changing(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    expect::panel_open(world, &["Document Settings"], false);
}

#[then("the applied unequal spacing remains available for the placement observation")]
fn unequal_spacing_retained(world: &mut BddWorld) {
    snap_tool::open_document_page(world);
    snap_tool::steps_are(world, [5.0, 3.0]);
}

#[given("the reopened Sketch settings retain X spacing 5 mm and Y spacing 3 mm")]
fn reopened_sketch_settings_5_and_3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("document Sketch settings have been applied with X spacing 5 mm and Y spacing 3 mm")]
fn applied_5mm_3mm_settings(world: &mut BddWorld) {
    snap_tool::apply_steps(world, [5.0, 3.0]);
}

#[given("the Sketch settings are reopened")]
fn sketch_settings_reopened(world: &mut BddWorld) {
    snap_tool::open_document_page(world);
    snap_tool::steps_are(world, [5.0, 3.0]);
}

#[when("selected X spacing is replaced by 0 and Tab pressed")]
fn replace_x_zero_and_tab(world: &mut BddWorld) {
    set_field(world, snap_tool::STEPS[0], "0");
    ops::tap_key(world, "Tab");
}

#[then("a modal says Invalid expression for X snap spacing")]
fn modal_invalid_x_spacing(world: &mut BddWorld) {
    expect::text_shown(world, &["Invalid expression for X snap spacing"]);
}

#[then("X displays 0.000 mm and Y is selected")]
fn x_zero_and_y_selected(world: &mut BddWorld) {
    panel_checks::number_is(world, snap_tool::STEPS[0], 0.0);
    widget_state::has_focus(world, snap_tool::STEPS[1]);
}

#[when("Y is replaced by 1 and X is selected and replaced by 1")]
fn replace_y_1_and_x_1(world: &mut BddWorld) {
    snap_tool::type_steps(world, [1.0, 1.0]);
}

#[then("Apply becomes disabled without another warning")]
fn apply_disabled_without_warning(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::no_dialog_except(world, &["Document Settings"]);
}

#[then("Document Settings closes and snapping remains off")]
fn doc_settings_closes_snapping_off(world: &mut BddWorld) {
    expect::panel_open(world, &["Document Settings"], false);
    expect::widget_checked(world, &["Snap to Grid"], false);
}
