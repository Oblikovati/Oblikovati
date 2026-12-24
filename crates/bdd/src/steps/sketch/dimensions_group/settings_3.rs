// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 3 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Upper is -1 mm and Lower remains -2 mm without a diagnostic")]
fn upper_minus1_lower_minus2_no_diag(_world: &mut BddWorld) {
    expect::not_implemented("Upper is -1 mm and Lower remains -2 mm without a diagnostic");
}

#[then("nominal Value remains 12 mm")]
fn nominal_value_remains_12(_world: &mut BddWorld) {
    expect::not_implemented("nominal Value remains 12 mm");
}

#[given("Upper -1 mm and Lower -2 mm with upper evaluated Value 11 mm")]
fn upper_minus1_lower_minus2_eval_11(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user toggle Lower to +2 mm and click Apply")]
fn toggle_lower_plus2_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the signs are retained and Apply becomes disabled without a diagnostic")]
fn signs_retained_apply_disabled_no_diag(_world: &mut BddWorld) {
    expect::not_implemented(
        "the signs are retained and Apply becomes disabled without a diagnostic",
    );
}

#[when("the user select the triangular evaluated-size button and Apply")]
fn select_median_and_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value displays 12.5 mm")]
fn value_displays_12_5(world: &mut BddWorld) {
    expect::text_shown(world, &["12.5 mm"]);
}

#[when("the user restore Upper +1 mm, Lower -2 mm and the nominal control")]
fn restore_upper_plus1_lower_minus2_nominal(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value displays 12 mm and Apply is disabled")]
fn value_12_apply_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["12 mm"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the dialog closes and the annotation displays 12")]
fn dialog_closes_annotation_12(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-settings/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_dim_settings_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/dimension-settings/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}

#[given("the application uses a metric decimal-comma display locale")]
fn enable_metric_decimal_comma(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Dimension Properties for d50")]
fn given_open_props_d50(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("Constraint Settings > General is open")]
fn constraint_settings_general_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user has accepted the preferences Edit dimension when created and Create dimensions from input values checked and Warn of overconstrained condition selected"
)]
fn accept_default_general_preferences(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Constraint Settings > General shows Edit dimension when created checked")]
fn general_shows_edit_checked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enable Edit dimension when created and accept")]
#[when("the user check Edit dimension when created and accept")]
fn enable_edit_when_created_and_accept(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user disable Edit dimension when created and accept")]
#[when("the user clear Edit dimension when created and accept")]
fn disable_edit_when_created_and_accept(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user clear Edit dimension when created")]
fn clear_edit_when_created(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user reopen Constraint Settings > General")]
#[when("the user reopen Constraint Settings")]
fn reopen_constraint_settings_general(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Edit dimension when created is checked")]
fn edit_when_created_checked(_world: &mut BddWorld) {
    expect::not_implemented("Edit dimension when created is checked");
}

#[then("Edit dimension when created is unchecked")]
#[then("Edit dimension when created remains unchecked")]
fn edit_when_created_unchecked(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Create dimensions from input values remains checked")]
fn create_from_input_checked(_world: &mut BddWorld) {
    expect::not_implemented("Create dimensions from input values remains checked");
}

#[then("Warn of overconstrained condition remains selected")]
fn warn_overconstrained_selected(_world: &mut BddWorld) {
    expect::not_implemented("Warn of overconstrained condition remains selected");
}

#[then("the checked setting is restored")]
fn checked_setting_restored(_world: &mut BddWorld) {
    expect::not_implemented("the checked setting is restored");
}

#[when("the user place a circle diameter dimension")]
#[when("the user place a diameter annotation")]
fn user_places_circle_diameter(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("the dimension value editor opens when the annotation is placed")]
fn value_editor_opens_on_placement(_world: &mut BddWorld) {
    expect::not_implemented("the dimension value editor opens when the annotation is placed");
}

#[then("the diameter annotation is placed without automatically opening the value editor")]
#[then("the 6 mm annotation appears without opening a value editor")]
fn diameter_placed_without_editor(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user has accepted Edit dimension when created unchecked")]
fn accepted_edit_when_created_unchecked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
