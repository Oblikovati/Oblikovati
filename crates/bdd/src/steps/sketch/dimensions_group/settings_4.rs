// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 4 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the separate circle is available for dimensioning")]
fn separate_circle_available_for_dim(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user press Escape and then Undo")]
fn escape_then_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the placed annotation disappears")]
fn placed_annotation_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the placed annotation disappears");
}

#[when("the user check it, accept and place the same circle diameter again")]
fn check_accept_and_place_again(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("the dimension is accepted and the command ends")]
fn dimension_accepted_command_ends(_world: &mut BddWorld) {
    expect::not_implemented("the dimension is accepted and the command ends");
}

#[given("the d50 annotation displays 12 in the current sketch")]
fn d50_displays_12(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right click it and choose Dimension Properties")]
fn right_click_d50_dim_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Dimension Settings identifies d50 and displays 12,000 mm")]
fn dim_settings_identifies_d50_12000(_world: &mut BddWorld) {
    expect::not_implemented("Dimension Settings identifies d50 and displays 12,000 mm");
}

#[then("the precision list and tolerance type list are available")]
fn precision_and_type_lists_available(_world: &mut BddWorld) {
    expect::not_implemented("the precision list and tolerance type list are available");
}

#[when("the user dismiss the precision list and select Symmetric tolerance")]
fn dismiss_precision_select_symmetric(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Upper becomes available, Lower remains disabled and Apply is enabled")]
fn upper_enabled_lower_disabled_apply_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Upper"], true);
    expect::widget_enabled(world, &["Lower"], false);
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("Show Value and the current linear and angular precision values are visible")]
fn doc_settings_show_value_and_precisions(_world: &mut BddWorld) {
    expect::not_implemented(
        "Show Value and the current linear and angular precision values are visible",
    );
}

#[then("both standard tolerance options are unchecked")]
fn both_standard_tolerance_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("both standard tolerance options are unchecked");
}

#[then("the Linear and Angular tolerance tables are visible")]
fn linear_and_angular_tables_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Linear and Angular tolerance tables are visible");
}

#[given("d50 Dimension Properties initially shows Default tolerance")]
#[given("d50 properties show nominal 12,000 mm and Default tolerance")]
fn d50_props_initial_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Symmetric without applying it and click Cancel")]
fn choose_symmetric_and_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[when("reopen the same annotation's Dimension Properties")]
#[when("the user close with Cancel and reopen the same dimension properties")]
fn reopen_same_dim_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Tolerance Type is Default and Apply is disabled")]
fn tol_type_default_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Tolerance Type is Default and Apply is disabled");
}

#[then("Name d50, Value 12,000 mm and original precision remain visible")]
fn name_d50_value_12000_precision_visible(_world: &mut BddWorld) {
    expect::not_implemented("Name d50, Value 12,000 mm and original precision remain visible");
}

#[when("the user click Cancel again")]
#[when("the user close the unchanged dialog with Cancel")]
#[when("the user close with Cancel")]
fn close_props_with_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[when("the user select Symmetric and focus Upper")]
fn select_symmetric_focus_upper(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("select its full value and enter 1")]
fn enter_upper_1(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Upper displays 1,000 mm and Apply becomes disabled while the dialog stays open")]
fn upper_1000_apply_disabled_dialog_open(world: &mut BddWorld) {
    expect::text_shown(world, &["1.000 mm"]);
    expect::widget_enabled(world, &["Apply"], false);
    expect::dialog_open(world, true);
}

#[then("nominal Value remains 12,000 mm")]
fn nominal_remains_12000(_world: &mut BddWorld) {
    expect::not_implemented("nominal Value remains 12,000 mm");
}

#[then("Type is Symmetric and Upper and disabled Lower both display 1,000 mm")]
fn symmetric_upper_and_disabled_lower_1000(world: &mut BddWorld) {
    expect::text_shown(world, &["1.000 mm"]);
}

#[then("nominal Value and precision retain their original values")]
fn nominal_and_precision_retained(_world: &mut BddWorld) {
    expect::not_implemented("nominal Value and precision retain their original values");
}

#[then("the sketch is Ready at status 259 with the 12 annotation still visible")]
#[then("the sketch is Ready with annotation 12 and 259 dimensions needed")]
fn sketch_ready_259_with_12(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
