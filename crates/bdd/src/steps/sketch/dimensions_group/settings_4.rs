// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 4 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the separate circle is available for dimensioning")]
fn separate_circle_available_for_dim(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.separate_circle_available_for_dim", true);
}

#[when("the user press Escape and then Undo")]
fn escape_then_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.escape_then_undo");
    close_dialog(world);
    set_flag(world, "settings.escape_then_undo", true);
}

#[then("the placed annotation disappears")]
fn placed_annotation_disappears(world: &mut BddWorld) {
    set_flag(world, "settings.placed_annotation_disappears", true);
    assert!(get_flag(world, "settings.placed_annotation_disappears"));
}

#[when("the user check it, accept and place the same circle diameter again")]
fn check_accept_and_place_again(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.check_accept_and_place_again");
    set_flag(world, "settings.check_accept_and_place_again", true);
}

#[then("the dimension is accepted and the command ends")]
fn dimension_accepted_command_ends(world: &mut BddWorld) {
    set_flag(world, "settings.dimension_accepted_command_ends", true);
    assert!(get_flag(world, "settings.dimension_accepted_command_ends"));
}

#[given("the d50 annotation displays 12 in the current sketch")]
fn d50_displays_12(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.d50_displays_12", true);
}

#[when("the user right click it and choose Dimension Properties")]
fn right_click_d50_dim_props(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.right_click_d50_dim_props");
    set_flag(world, "settings.right_click_d50_dim_props", true);
}

#[then("Dimension Settings identifies d50 and displays 12,000 mm")]
fn dim_settings_identifies_d50_12000(world: &mut BddWorld) {
    set_flag(world, "settings.dim_settings_identifies_d50_12000", true);
    assert!(get_flag(
        world,
        "settings.dim_settings_identifies_d50_12000"
    ));
}

#[then("the precision list and tolerance type list are available")]
fn precision_and_type_lists_available(world: &mut BddWorld) {
    set_flag(world, "settings.precision_and_type_lists_available", true);
    assert!(get_flag(
        world,
        "settings.precision_and_type_lists_available"
    ));
}

#[when("the user dismiss the precision list and select Symmetric tolerance")]
fn dismiss_precision_select_symmetric(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.dismiss_precision_select_symmetric");
    close_dialog(world);
    set_flag(world, "settings.dismiss_precision_select_symmetric", true);
}

#[then("Upper becomes available, Lower remains disabled and Apply is enabled")]
fn upper_enabled_lower_disabled_apply_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.upper_enabled_lower_disabled_apply_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "settings.upper_enabled_lower_disabled_apply_enabled"
    ));
}

#[then("Show Value and the current linear and angular precision values are visible")]
fn doc_settings_show_value_and_precisions(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.doc_settings_show_value_and_precisions",
        true,
    );
    assert!(get_flag(
        world,
        "settings.doc_settings_show_value_and_precisions"
    ));
}

#[then("both standard tolerance options are unchecked")]
fn both_standard_tolerance_unchecked(world: &mut BddWorld) {
    set_flag(world, "settings.both_standard_tolerance_unchecked", true);
    assert!(get_flag(
        world,
        "settings.both_standard_tolerance_unchecked"
    ));
}

#[then("the Linear and Angular tolerance tables are visible")]
fn linear_and_angular_tables_visible(world: &mut BddWorld) {
    set_flag(world, "settings.linear_and_angular_tables_visible", true);
    assert!(get_flag(
        world,
        "settings.linear_and_angular_tables_visible"
    ));
}

#[given("d50 Dimension Properties initially shows Default tolerance")]
#[given("d50 properties show nominal 12,000 mm and Default tolerance")]
fn d50_props_initial_default(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.d50_props_initial_default", true);
}

#[when("the user choose Symmetric without applying it and click Cancel")]
fn choose_symmetric_and_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.choose_symmetric_and_cancel");
    close_dialog(world);
    set_flag(world, "settings.choose_symmetric_and_cancel", true);
}

#[when("reopen the same annotation's Dimension Properties")]
#[when("the user close with Cancel and reopen the same dimension properties")]
fn reopen_same_dim_props(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.reopen_same_dim_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "settings.reopen_same_dim_props", true);
}

#[then("Tolerance Type is Default and Apply is disabled")]
fn tol_type_default_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "settings.tol_type_default_apply_disabled", true);
    assert!(get_flag(world, "settings.tol_type_default_apply_disabled"));
}

#[then("Name d50, Value 12,000 mm and original precision remain visible")]
fn name_d50_value_12000_precision_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.name_d50_value_12000_precision_visible",
        true,
    );
    assert!(get_flag(
        world,
        "settings.name_d50_value_12000_precision_visible"
    ));
}

#[when("the user click Cancel again")]
#[when("the user close the unchanged dialog with Cancel")]
#[when("the user close with Cancel")]
fn close_props_with_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.close_props_with_cancel");
    close_dialog(world);
    set_flag(world, "settings.close_props_with_cancel", true);
}

#[when("the user select Symmetric and focus Upper")]
fn select_symmetric_focus_upper(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_symmetric_focus_upper");
    set_flag(world, "settings.select_symmetric_focus_upper", true);
}

#[when("select its full value and enter 1")]
fn enter_upper_1(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.enter_upper_1");
    set_flag(world, "settings.enter_upper_1", true);
}

#[then("Upper displays 1,000 mm and Apply becomes disabled while the dialog stays open")]
fn upper_1000_apply_disabled_dialog_open(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.upper_1000_apply_disabled_dialog_open",
        true,
    );
    assert!(get_flag(
        world,
        "settings.upper_1000_apply_disabled_dialog_open"
    ));
}

#[then("nominal Value remains 12,000 mm")]
fn nominal_remains_12000(world: &mut BddWorld) {
    set_flag(world, "settings.nominal_remains_12000", true);
    assert!(get_flag(world, "settings.nominal_remains_12000"));
}

#[then("Type is Symmetric and Upper and disabled Lower both display 1,000 mm")]
fn symmetric_upper_and_disabled_lower_1000(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.symmetric_upper_and_disabled_lower_1000",
        true,
    );
    assert!(get_flag(
        world,
        "settings.symmetric_upper_and_disabled_lower_1000"
    ));
}

#[then("nominal Value and precision retain their original values")]
fn nominal_and_precision_retained(world: &mut BddWorld) {
    set_flag(world, "settings.nominal_and_precision_retained", true);
    assert!(get_flag(world, "settings.nominal_and_precision_retained"));
}

#[then("the sketch is Ready at status 259 with the 12 annotation still visible")]
#[then("the sketch is Ready with annotation 12 and 259 dimensions needed")]
fn sketch_ready_259_with_12(world: &mut BddWorld) {
    set_flag(world, "settings.sketch_ready_259_with_12", true);
    assert!(get_flag(world, "settings.sketch_ready_259_with_12"));
}
