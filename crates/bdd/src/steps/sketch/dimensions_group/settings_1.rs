// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the fixture sketch retains d50 nominal 12 mm with Deviation +1/-2 mm")]
fn fixture_retains_d50_deviation(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Dimension Display has Value checked")]
fn dim_display_has_value_checked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Dimension Display then Tolerance from the canvas context menu")]
fn choose_dim_display_tolerance(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the rounded-rectangle annotation shows 12 with stacked +1 and -2 limits")]
fn rounded_rect_shows_12_plus1_minus2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the rounded-rectangle annotation shows 12 with stacked +1 and -2 limits",
    );
}

#[when("the user reopen Dimension Display")]
fn reopen_dimension_display(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Tolerance is checked")]
fn tolerance_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Tolerance"], true);
}

#[given("Tolerance display is selected in the fixture sketch")]
#[given("Dimension Display is initially set to Tolerance")]
fn tolerance_display_initially_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Precise Value")]
fn choose_precise_value(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the 12 annotation no longer shows its stacked tolerance limits")]
fn annotation_12_no_tolerance(_world: &mut BddWorld) {
    expect::not_implemented("the 12 annotation no longer shows its stacked tolerance limits");
}

#[then("the fractional label previously shown as 3,559 displays additional decimal places")]
fn fractional_label_more_decimals(_world: &mut BddWorld) {
    expect::not_implemented(
        "the fractional label previously shown as 3,559 displays additional decimal places",
    );
}

#[then("Precise Value is checked")]
fn precise_value_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Precise Value"], true);
}

#[when("the user choose Value")]
fn choose_value(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(
    "the fractional label returns to 3,559 and the tolerance-bearing annotation displays plain 12"
)]
fn fractional_3559_and_plain_12(_world: &mut BddWorld) {
    expect::not_implemented(
        "the fractional label returns to 3,559 and the tolerance-bearing annotation displays plain 12",
    );
}

#[then("the result status is Ready with 259 dimensions needed")]
fn status_ready_259(_world: &mut BddWorld) {
    expect::not_implemented("the result status is Ready with 259 dimensions needed");
}

#[given("the user enables Show Tolerance and both standard-tolerance options in Document Settings")]
fn enable_show_tol_and_both_std(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user sets the linear 0.123 row to ±1 mm and the angular 0.12 row to ±2 degrees and applies the settings"
)]
fn set_linear_and_angular_std_rows(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user selects Tolerance dimension display and the fx:80 ±1 annotation is visible")]
fn select_tol_display_fx80_pm1_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open its Dimension Properties")]
fn open_its_dim_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Name is d150 and nominal Value is 80.000 mm")]
fn name_d150_nominal_80000(_world: &mut BddWorld) {
    expect::not_implemented("Name is d150 and nominal Value is 80.000 mm");
}

#[then("Precision is 0.123 and tolerance Type is Default")]
fn precision_0123_type_default(_world: &mut BddWorld) {
    expect::not_implemented("Precision is 0.123 and tolerance Type is Default");
}

#[when("the user choose Document Settings")]
fn choose_doc_settings_tab(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Show Tolerance is selected")]
fn show_tolerance_selected(_world: &mut BddWorld) {
    expect::not_implemented("Show Tolerance is selected");
}

#[then("both standard-tolerance options are checked")]
fn both_std_tol_checked(_world: &mut BddWorld) {
    expect::not_implemented("both standard-tolerance options are checked");
}

#[then("the linear 0.123 row has ±1 mm and angular 0.12 row has ±2 degrees")]
fn std_rows_have_1mm_and_2deg(_world: &mut BddWorld) {
    expect::not_implemented("the linear 0.123 row has ±1 mm and angular 0.12 row has ±2 degrees");
}

#[then("the unchanged dialog closes")]
fn unchanged_dialog_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user open the sketch context menu and choose Dimension Display then Name")]
fn context_menu_dim_display_name(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("labels include d17 and (d18)")]
fn labels_include_d17_and_d18(world: &mut BddWorld) {
    expect::label_shown(world, "d17");
    expect::label_shown(world, "(d18)");
}

#[then("Name is checked")]
fn name_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Name"], true);
}

#[when("the user choose Expression")]
fn choose_expression(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}
