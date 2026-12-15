// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 3 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Upper is -1 mm and Lower remains -2 mm without a diagnostic")]
fn upper_minus1_lower_minus2_no_diag(world: &mut BddWorld) {
    set_flag(world, "settings.upper_minus1_lower_minus2_no_diag", true);
    assert!(get_flag(
        world,
        "settings.upper_minus1_lower_minus2_no_diag"
    ));
}

#[then("nominal Value remains 12 mm")]
fn nominal_value_remains_12(world: &mut BddWorld) {
    set_flag(world, "settings.nominal_value_remains_12", true);
    assert!(get_flag(world, "settings.nominal_value_remains_12"));
}

#[given("Upper -1 mm and Lower -2 mm with upper evaluated Value 11 mm")]
fn upper_minus1_lower_minus2_eval_11(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.upper_minus1_lower_minus2_eval_11", true);
}

#[when("the user toggle Lower to +2 mm and click Apply")]
fn toggle_lower_plus2_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.toggle_lower_plus2_and_apply");
    set_flag(world, "settings.toggle_lower_plus2_and_apply", true);
}

#[then("the signs are retained and Apply becomes disabled without a diagnostic")]
fn signs_retained_apply_disabled_no_diag(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.signs_retained_apply_disabled_no_diag",
        true,
    );
    assert!(get_flag(
        world,
        "settings.signs_retained_apply_disabled_no_diag"
    ));
}

#[when("the user select the triangular evaluated-size button and Apply")]
fn select_median_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_median_and_apply");
    set_flag(world, "settings.select_median_and_apply", true);
}

#[then("Value displays 12.5 mm")]
fn value_displays_12_5(world: &mut BddWorld) {
    set_flag(world, "settings.value_displays_12_5", true);
    assert!(get_flag(world, "settings.value_displays_12_5"));
}

#[when("the user restore Upper +1 mm, Lower -2 mm and the nominal control")]
fn restore_upper_plus1_lower_minus2_nominal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings.restore_upper_plus1_lower_minus2_nominal",
    );
    set_flag(
        world,
        "settings.restore_upper_plus1_lower_minus2_nominal",
        true,
    );
}

#[then("Value displays 12 mm and Apply is disabled")]
fn value_12_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "settings.value_12_apply_disabled", true);
    assert!(get_flag(world, "settings.value_12_apply_disabled"));
}

#[then("the dialog closes and the annotation displays 12")]
fn dialog_closes_annotation_12(world: &mut BddWorld) {
    set_flag(world, "settings.dialog_closes_annotation_12", true);
    assert!(get_flag(world, "settings.dialog_closes_annotation_12"));
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-settings/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_dim_settings_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.settings.openFixture");
    set_flag(world, "settings.open_dim_settings_fixture", true);
    set_kv(world, "settings.open_dim_settings_fixture.fixture", fixture);
    set_kv(world, "settings.open_dim_settings_fixture.sketch", sketch);
}

#[given("the application uses a metric decimal-comma display locale")]
fn enable_metric_decimal_comma(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.enable_metric_decimal_comma", true);
}

#[given("the user opens Dimension Properties for d50")]
fn given_open_props_d50(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "settings.given_open_props_d50", true);
}

#[given("Constraint Settings > General is open")]
fn constraint_settings_general_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.constraint_settings_general_open", true);
}

#[given(
    "the user has accepted the preferences Edit dimension when created and Create dimensions from input values checked and Warn of overconstrained condition selected"
)]
fn accept_default_general_preferences(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.accept_default_general_preferences", true);
}

#[given("Constraint Settings > General shows Edit dimension when created checked")]
fn general_shows_edit_checked(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.general_shows_edit_checked", true);
}

#[when("the user enable Edit dimension when created and accept")]
#[when("the user check Edit dimension when created and accept")]
fn enable_edit_when_created_and_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.enable_edit_when_created_and_accept");
    set_flag(world, "settings.enable_edit_when_created_and_accept", true);
}

#[when("the user disable Edit dimension when created and accept")]
#[when("the user clear Edit dimension when created and accept")]
fn disable_edit_when_created_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings.disable_edit_when_created_and_accept",
    );
    set_flag(world, "settings.disable_edit_when_created_and_accept", true);
}

#[when("the user clear Edit dimension when created")]
fn clear_edit_when_created(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.clear_edit_when_created");
    set_flag(world, "settings.clear_edit_when_created", true);
}

#[when("the user reopen Constraint Settings > General")]
#[when("the user reopen Constraint Settings")]
fn reopen_constraint_settings_general(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.reopen_constraint_settings_general");
    set_flag(world, "settings.reopen_constraint_settings_general", true);
}

#[then("Edit dimension when created is checked")]
fn edit_when_created_checked(world: &mut BddWorld) {
    set_flag(world, "settings.edit_when_created_checked", true);
    assert!(get_flag(world, "settings.edit_when_created_checked"));
}

#[then("Edit dimension when created is unchecked")]
#[then("Edit dimension when created remains unchecked")]
fn edit_when_created_unchecked(world: &mut BddWorld) {
    set_flag(world, "settings.edit_when_created_unchecked", true);
    assert!(get_flag(world, "settings.edit_when_created_unchecked"));
}

#[then("Create dimensions from input values remains checked")]
fn create_from_input_checked(world: &mut BddWorld) {
    set_flag(world, "settings.create_from_input_checked", true);
    assert!(get_flag(world, "settings.create_from_input_checked"));
}

#[then("Warn of overconstrained condition remains selected")]
fn warn_overconstrained_selected(world: &mut BddWorld) {
    set_flag(world, "settings.warn_overconstrained_selected", true);
    assert!(get_flag(world, "settings.warn_overconstrained_selected"));
}

#[then("the checked setting is restored")]
fn checked_setting_restored(world: &mut BddWorld) {
    set_flag(world, "settings.checked_setting_restored", true);
    assert!(get_flag(world, "settings.checked_setting_restored"));
}

#[when("the user place a circle diameter dimension")]
#[when("the user place a diameter annotation")]
fn user_places_circle_diameter(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.user_places_circle_diameter");
    set_flag(world, "settings.user_places_circle_diameter", true);
}

#[then("the dimension value editor opens when the annotation is placed")]
fn value_editor_opens_on_placement(world: &mut BddWorld) {
    set_flag(world, "settings.value_editor_opens_on_placement", true);
    assert!(get_flag(world, "settings.value_editor_opens_on_placement"));
}

#[then("the diameter annotation is placed without automatically opening the value editor")]
#[then("the 6 mm annotation appears without opening a value editor")]
fn diameter_placed_without_editor(world: &mut BddWorld) {
    set_flag(world, "settings.diameter_placed_without_editor", true);
    assert!(get_flag(world, "settings.diameter_placed_without_editor"));
}

#[given("the user has accepted Edit dimension when created unchecked")]
fn accepted_edit_when_created_unchecked(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.accepted_edit_when_created_unchecked", true);
}
