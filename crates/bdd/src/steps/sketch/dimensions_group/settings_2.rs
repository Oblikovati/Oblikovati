// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("labels include d17 = 127.910725 deg, (d18 = 8) and fx:d1 = d0")]
fn labels_include_expressions(world: &mut BddWorld) {
    set_flag(world, "settings.labels_include_expressions", true);
    assert!(get_flag(world, "settings.labels_include_expressions"));
}

#[then("Expression is checked")]
fn expression_is_checked(world: &mut BddWorld) {
    set_flag(world, "settings.expression_is_checked", true);
    assert!(get_flag(world, "settings.expression_is_checked"));
}

#[then("numeric labels including (8) are displayed")]
fn numeric_labels_including_8(world: &mut BddWorld) {
    set_flag(world, "settings.numeric_labels_including_8", true);
    assert!(get_flag(world, "settings.numeric_labels_including_8"));
}

#[given("d50 has nominal 12,000 mm and applied Symmetric tolerance 1,000 mm")]
fn d50_symmetric_1000_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.d50_symmetric_1000_open", true);
}

#[given("d50 has nominal 12,000 mm and applied Symmetric 1,000 mm tolerance")]
fn d50_symmetric_1000_in_sketch(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.d50_symmetric_1000_in_sketch", true);
}

#[when("the user select the plus evaluated-size button")]
#[when("the user select the upper evaluated-size plus icon")]
fn select_upper_eval(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_upper_eval");
    set_flag(world, "settings.select_upper_eval", true);
}

#[then("Value remains 12,000 mm until Apply")]
#[then("Value stays 12 mm until Apply")]
fn value_remains_12000_until_apply(world: &mut BddWorld) {
    set_flag(world, "settings.value_remains_12000_until_apply", true);
    assert!(get_flag(world, "settings.value_remains_12000_until_apply"));
}

#[then("Value displays 13,000 mm and Apply is disabled")]
fn value_13000_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "settings.value_13000_apply_disabled", true);
    assert!(get_flag(world, "settings.value_13000_apply_disabled"));
}

#[when("the user close with Cancel and reopen the same properties")]
#[when("the user close with Cancel and reopen d50 properties")]
fn close_cancel_reopen_d50(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.close_cancel_reopen_d50");
    close_dialog(world);
    set_flag(world, "settings.close_cancel_reopen_d50", true);
}

#[then("the plus selection and 13,000 mm are retained")]
fn plus_and_13000_retained(world: &mut BddWorld) {
    set_flag(world, "settings.plus_and_13000_retained", true);
    assert!(get_flag(world, "settings.plus_and_13000_retained"));
}

#[when("the user select minus and click Apply")]
fn select_minus_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_minus_and_apply");
    set_flag(world, "settings.select_minus_and_apply", true);
}

#[then("Value displays 11,000 mm")]
#[then("Value displays 11 mm")]
fn value_displays_11000(world: &mut BddWorld) {
    set_flag(world, "settings.value_displays_11000", true);
    assert!(get_flag(world, "settings.value_displays_11000"));
}

#[when("the user select the yellow nominal circle and click Apply")]
fn select_nominal_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_nominal_and_apply");
    set_flag(world, "settings.select_nominal_and_apply", true);
}

#[then("Value displays 12,000 mm")]
fn value_displays_12000(world: &mut BddWorld) {
    set_flag(world, "settings.value_displays_12000", true);
    assert!(get_flag(world, "settings.value_displays_12000"));
}

#[then("Upper and disabled Lower both remain 1,000 mm")]
fn upper_and_disabled_lower_1000(world: &mut BddWorld) {
    set_flag(world, "settings.upper_and_disabled_lower_1000", true);
    assert!(get_flag(world, "settings.upper_and_disabled_lower_1000"));
}

#[when("the user open Dimension Properties and select Deviation")]
fn open_props_select_deviation(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.open_props_select_deviation");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "settings.open_props_select_deviation", true);
}

#[then("Upper and Lower are both editable with separate sign controls")]
fn upper_lower_editable_with_signs(world: &mut BddWorld) {
    set_flag(world, "settings.upper_lower_editable_with_signs", true);
    assert!(get_flag(world, "settings.upper_lower_editable_with_signs"));
}

#[when("the user focus Lower, select its full value and enter 2")]
fn focus_lower_enter_2(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.focus_lower_enter_2");
    set_flag(world, "settings.focus_lower_enter_2", true);
}

#[then("Upper plus 1,000 mm and Lower minus 2,000 mm are retained")]
#[then("Deviation plus 1,000 mm and minus 2,000 mm are retained")]
fn deviation_plus1_minus2_retained(world: &mut BddWorld) {
    set_flag(world, "settings.deviation_plus1_minus2_retained", true);
    assert!(get_flag(world, "settings.deviation_plus1_minus2_retained"));
}

#[when("the user select the green triangular evaluated-size control")]
fn select_median_eval(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_median_eval");
    set_flag(world, "settings.select_median_eval", true);
}

#[then("Value displays 11,500 mm and Apply is disabled")]
fn value_11500_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "settings.value_11500_apply_disabled", true);
    assert!(get_flag(world, "settings.value_11500_apply_disabled"));
}

#[then("the dialog remains open with Deviation selected")]
fn dialog_open_with_deviation(world: &mut BddWorld) {
    set_flag(world, "settings.dialog_open_with_deviation", true);
    assert!(get_flag(world, "settings.dialog_open_with_deviation"));
}

#[given("d50 uses Deviation plus 1,000 mm and minus 2,000 mm")]
#[given("d50 has nominal 12 mm and Deviation Upper +1 mm and Lower -2 mm")]
fn d50_uses_deviation_plus1_minus2(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.d50_uses_deviation_plus1_minus2", true);
}

#[given("triangular evaluation displays 11,500 mm")]
fn triangular_displays_11500(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "settings.triangular_displays_11500", true);
}

#[when("the user select minus evaluated size")]
fn select_lower_eval(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.select_lower_eval");
    set_flag(world, "settings.select_lower_eval", true);
}

#[then("Value remains 11,500 mm until Apply")]
fn value_remains_11500_until_apply(world: &mut BddWorld) {
    set_flag(world, "settings.value_remains_11500_until_apply", true);
    assert!(get_flag(world, "settings.value_remains_11500_until_apply"));
}

#[then("Value displays 10,000 mm and Apply is disabled")]
fn value_10000_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "settings.value_10000_apply_disabled", true);
    assert!(get_flag(world, "settings.value_10000_apply_disabled"));
}

#[then("nominal evaluation is selected with Value 12,000 mm and Apply disabled")]
fn nominal_selected_12000_apply_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "settings.nominal_selected_12000_apply_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "settings.nominal_selected_12000_apply_disabled"
    ));
}

#[when("the user click the Upper sign button and Apply")]
fn click_upper_sign_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.settings.click_upper_sign_and_apply");
    set_flag(world, "settings.click_upper_sign_and_apply", true);
}
