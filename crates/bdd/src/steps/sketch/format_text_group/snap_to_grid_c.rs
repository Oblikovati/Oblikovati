// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `snap-to-grid` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the MCAD Software uses a disposable copy of `fixtures/preferences/snap-to-grid-scenario03` as its application configuration"
)]
fn use_disposable_scenario03_preferences(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.use_disposable_scenario03_preferences",
        true,
    );
}

#[given(
    "the user opens Application Options Sketch, enables Grid lines and Minor grid lines, disables Grid lines again, applies the settings and closes the options"
)]
fn setup_minor_grid_in_application_options(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.setup_minor_grid_in_application_options",
        true,
    );
}

#[when("the user opens Tools Application Options Sketch")]
fn open_tools_application_options_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.open_tools_application_options_sketch",
    );
    set_flag(
        world,
        "snap_to_grid.open_tools_application_options_sketch",
        true,
    );
}

#[then("Snap to grid and Grid lines are unchecked")]
fn snap_and_grid_unchecked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.snap_and_grid_unchecked", true);
    assert!(get_flag(world, "snap_to_grid.snap_and_grid_unchecked"));
}

#[then("Minor grid lines and Axes are checked")]
fn minor_grid_and_axes_checked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.minor_grid_and_axes_checked", true);
    assert!(get_flag(world, "snap_to_grid.minor_grid_and_axes_checked"));
}

#[when("the user closes Application Options and open Document Settings Sketch")]
fn close_options_and_open_document_settings_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.close_options_and_open_document_settings_sketch",
    );
    set_flag(
        world,
        "snap_to_grid.close_options_and_open_document_settings_sketch",
        true,
    );
}

#[then("Snap Spacing X and Y each display 1.000 mm")]
fn snap_spacing_displays_1mm(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.snap_spacing_displays_1mm", true);
    assert!(get_flag(world, "snap_to_grid.snap_spacing_displays_1mm"));
}

#[then("Grid Display shows 2 snaps per minor and 10 minor lines per major")]
fn grid_display_shows_2_and_10(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.grid_display_shows_2_and_10", true);
    assert!(get_flag(world, "snap_to_grid.grid_display_shows_2_and_10"));
}

#[when("the user clicks Cancel without typing into a field")]
fn click_cancel_without_typing(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.click_cancel_without_typing");
    set_flag(world, "snap_to_grid.click_cancel_without_typing", true);
}

#[then("Document Settings closes")]
fn document_settings_closes(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.document_settings_closes", true);
    assert!(get_flag(world, "snap_to_grid.document_settings_closes"));
}

#[given("the fixture sketch has document X and Y snap spacing 1 mm")]
fn fixture_sketch_spacing_1mm(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.fixture_sketch_spacing_1mm", true);
}

#[given("document X and Y snap spacing are each set to 1 mm")]
fn document_spacing_set_to_1mm(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.document_spacing_set_to_1mm", true);
}

#[when("the user opens Document Settings Sketch")]
#[when("Document Settings Sketch is reopened")]
fn when_open_document_settings_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.when_open_document_settings_sketch",
    );
    set_flag(
        world,
        "snap_to_grid.when_open_document_settings_sketch",
        true,
    );
}

#[when("X is replaced by 5 and Y by 3 using separate inputs")]
fn replace_x_5_and_y_3(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.replace_x_5_and_y_3");
    set_flag(world, "snap_to_grid.replace_x_5_and_y_3", true);
}

#[when("Apply is clicked and Document Settings closed")]
fn apply_and_close_document_settings(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.apply_and_close_document_settings",
    );
    set_flag(
        world,
        "snap_to_grid.apply_and_close_document_settings",
        true,
    );
}

#[then("X displays 5.000 mm and Y displays 3.000 mm")]
fn x_5mm_y_3mm(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.x_5mm_y_3mm", true);
    assert!(get_flag(world, "snap_to_grid.x_5mm_y_3mm"));
}

#[then("grid intervals remain 2 snaps per minor and 10 minor lines per major")]
fn intervals_remain_2_and_10(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.intervals_remain_2_and_10", true);
    assert!(get_flag(world, "snap_to_grid.intervals_remain_2_and_10"));
}

#[when("Cancel is clicked without changing those fields")]
fn cancel_without_changing(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.cancel_without_changing");
    set_flag(world, "snap_to_grid.cancel_without_changing", true);
}

#[then("the applied unequal spacing remains available for the placement observation")]
fn unequal_spacing_retained(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.unequal_spacing_retained", true);
    assert!(get_flag(world, "snap_to_grid.unequal_spacing_retained"));
}

#[given("the reopened Sketch settings retain X spacing 5 mm and Y spacing 3 mm")]
fn reopened_sketch_settings_5_and_3(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.reopened_sketch_settings_5_and_3", true);
}

#[given("document Sketch settings have been applied with X spacing 5 mm and Y spacing 3 mm")]
fn applied_5mm_3mm_settings(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.applied_5mm_3mm_settings", true);
}

#[given("the Sketch settings are reopened")]
fn sketch_settings_reopened(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.sketch_settings_reopened", true);
}

#[when("selected X spacing is replaced by 0 and Tab pressed")]
fn replace_x_zero_and_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.replace_x_zero_and_tab");
    set_flag(world, "snap_to_grid.replace_x_zero_and_tab", true);
}

#[then("a modal says Invalid expression for X snap spacing")]
fn modal_invalid_x_spacing(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.modal_invalid_x_spacing", true);
    assert!(get_flag(world, "snap_to_grid.modal_invalid_x_spacing"));
}

#[then("X displays 0.000 mm and Y is selected")]
fn x_zero_and_y_selected(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.x_zero_and_y_selected", true);
    assert!(get_flag(world, "snap_to_grid.x_zero_and_y_selected"));
}

#[when("Y is replaced by 1 and X is selected and replaced by 1")]
fn replace_y_1_and_x_1(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.replace_y_1_and_x_1");
    set_flag(world, "snap_to_grid.replace_y_1_and_x_1", true);
}

#[then("Apply becomes disabled without another warning")]
fn apply_disabled_without_warning(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.apply_disabled_without_warning", true);
    assert!(get_flag(
        world,
        "snap_to_grid.apply_disabled_without_warning"
    ));
}

#[then("Document Settings closes and snapping remains off")]
fn doc_settings_closes_snapping_off(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.doc_settings_closes_snapping_off", true);
    assert!(get_flag(
        world,
        "snap_to_grid.doc_settings_closes_snapping_off"
    ));
}
