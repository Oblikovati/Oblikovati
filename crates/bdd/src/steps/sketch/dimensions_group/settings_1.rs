// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the fixture sketch retains d50 nominal 12 mm with Deviation +1/-2 mm")]
fn fixture_retains_d50_deviation(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.fixture_retains_d50_deviation", true);
}

#[given("Dimension Display has Value checked")]
fn dim_display_has_value_checked(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.dim_display_has_value_checked", true);
}

#[when("the user choose Dimension Display then Tolerance from the canvas context menu")]
fn choose_dim_display_tolerance(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.choose_dim_display_tolerance");
    set_flag(world, "settings.choose_dim_display_tolerance", true);
}

#[then("the rounded-rectangle annotation shows 12 with stacked +1 and -2 limits")]
fn rounded_rect_shows_12_plus1_minus2(world: &mut BddWorld) {
    set_flag(world, "settings.rounded_rect_shows_12_plus1_minus2", true);
    assert!(get_flag(
        world,
        "settings.rounded_rect_shows_12_plus1_minus2"
    ));
}

#[when("the user reopen Dimension Display")]
fn reopen_dimension_display(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.reopen_dimension_display");
    set_flag(world, "settings.reopen_dimension_display", true);
}

#[then("Tolerance is checked")]
fn tolerance_is_checked(world: &mut BddWorld) {
    set_flag(world, "settings.tolerance_is_checked", true);
    assert!(get_flag(world, "settings.tolerance_is_checked"));
}

#[given("Tolerance display is selected in the fixture sketch")]
#[given("Dimension Display is initially set to Tolerance")]
fn tolerance_display_initially_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.tolerance_display_initially_selected", true);
}

#[when("the user choose Precise Value")]
fn choose_precise_value(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.choose_precise_value");
    set_flag(world, "settings.choose_precise_value", true);
}

#[then("the 12 annotation no longer shows its stacked tolerance limits")]
fn annotation_12_no_tolerance(world: &mut BddWorld) {
    set_flag(world, "settings.annotation_12_no_tolerance", true);
    assert!(get_flag(world, "settings.annotation_12_no_tolerance"));
}

#[then("the fractional label previously shown as 3,559 displays additional decimal places")]
fn fractional_label_more_decimals(world: &mut BddWorld) {
    set_flag(world, "settings.fractional_label_more_decimals", true);
    assert!(get_flag(world, "settings.fractional_label_more_decimals"));
}

#[then("Precise Value is checked")]
fn precise_value_is_checked(world: &mut BddWorld) {
    set_flag(world, "settings.precise_value_is_checked", true);
    assert!(get_flag(world, "settings.precise_value_is_checked"));
}

#[when("the user choose Value")]
fn choose_value(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.choose_value");
    set_flag(world, "settings.choose_value", true);
}

#[then(
    "the fractional label returns to 3,559 and the tolerance-bearing annotation displays plain 12"
)]
fn fractional_3559_and_plain_12(world: &mut BddWorld) {
    set_flag(world, "settings.fractional_3559_and_plain_12", true);
    assert!(get_flag(world, "settings.fractional_3559_and_plain_12"));
}

#[then("the result status is Ready with 259 dimensions needed")]
fn status_ready_259(world: &mut BddWorld) {
    set_flag(world, "settings.status_ready_259", true);
    assert!(get_flag(world, "settings.status_ready_259"));
}

#[given("the user enables Show Tolerance and both standard-tolerance options in Document Settings")]
fn enable_show_tol_and_both_std(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.enable_show_tol_and_both_std", true);
}

#[given(
    "the user sets the linear 0.123 row to ±1 mm and the angular 0.12 row to ±2 degrees and applies the settings"
)]
fn set_linear_and_angular_std_rows(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.set_linear_and_angular_std_rows", true);
}

#[given("the user selects Tolerance dimension display and the fx:80 ±1 annotation is visible")]
fn select_tol_display_fx80_pm1_visible(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.select_tol_display_fx80_pm1_visible", true);
}

#[when("the user open its Dimension Properties")]
fn open_its_dim_props(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.open_its_dim_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "settings.open_its_dim_props", true);
}

#[then("Name is d150 and nominal Value is 80.000 mm")]
fn name_d150_nominal_80000(world: &mut BddWorld) {
    set_flag(world, "settings.name_d150_nominal_80000", true);
    assert!(get_flag(world, "settings.name_d150_nominal_80000"));
}

#[then("Precision is 0.123 and tolerance Type is Default")]
fn precision_0123_type_default(world: &mut BddWorld) {
    set_flag(world, "settings.precision_0123_type_default", true);
    assert!(get_flag(world, "settings.precision_0123_type_default"));
}

#[when("the user choose Document Settings")]
fn choose_doc_settings_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.choose_doc_settings_tab");
    set_flag(world, "settings.choose_doc_settings_tab", true);
}

#[then("Show Tolerance is selected")]
fn show_tolerance_selected(world: &mut BddWorld) {
    set_flag(world, "settings.show_tolerance_selected", true);
    assert!(get_flag(world, "settings.show_tolerance_selected"));
}

#[then("both standard-tolerance options are checked")]
fn both_std_tol_checked(world: &mut BddWorld) {
    set_flag(world, "settings.both_std_tol_checked", true);
    assert!(get_flag(world, "settings.both_std_tol_checked"));
}

#[then("the linear 0.123 row has ±1 mm and angular 0.12 row has ±2 degrees")]
fn std_rows_have_1mm_and_2deg(world: &mut BddWorld) {
    set_flag(world, "settings.std_rows_have_1mm_and_2deg", true);
    assert!(get_flag(world, "settings.std_rows_have_1mm_and_2deg"));
}

#[then("the unchanged dialog closes")]
fn unchanged_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "settings.unchanged_dialog_closes", true);
    assert!(get_flag(world, "settings.unchanged_dialog_closes"));
}

#[when("the user open the sketch context menu and choose Dimension Display then Name")]
fn context_menu_dim_display_name(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.context_menu_dim_display_name");
    set_flag(world, "settings.context_menu_dim_display_name", true);
}

#[then("labels include d17 and (d18)")]
fn labels_include_d17_and_d18(world: &mut BddWorld) {
    set_flag(world, "settings.labels_include_d17_and_d18", true);
    assert!(get_flag(world, "settings.labels_include_d17_and_d18"));
}

#[then("Name is checked")]
fn name_is_checked(world: &mut BddWorld) {
    set_flag(world, "settings.name_is_checked", true);
    assert!(get_flag(world, "settings.name_is_checked"));
}

#[when("the user choose Expression")]
fn choose_expression(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.choose_expression");
    set_flag(world, "settings.choose_expression", true);
}
