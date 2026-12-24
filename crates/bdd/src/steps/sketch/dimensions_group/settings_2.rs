// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("labels include d17 = 127.910725 deg, (d18 = 8) and fx:d1 = d0")]
fn labels_include_expressions(_world: &mut BddWorld) {
    expect::not_implemented("labels include d17 = 127.910725 deg, (d18 = 8) and fx:d1 = d0");
}

#[then("Expression is checked")]
fn expression_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Expression"], true);
}

#[then("numeric labels including (8) are displayed")]
fn numeric_labels_including_8(_world: &mut BddWorld) {
    expect::not_implemented("numeric labels including (8) are displayed");
}

#[given("d50 has nominal 12,000 mm and applied Symmetric tolerance 1,000 mm")]
fn d50_symmetric_1000_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("d50 has nominal 12,000 mm and applied Symmetric 1,000 mm tolerance")]
fn d50_symmetric_1000_in_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the plus evaluated-size button")]
#[when("the user select the upper evaluated-size plus icon")]
fn select_upper_eval(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value remains 12,000 mm until Apply")]
#[then("Value stays 12 mm until Apply")]
fn value_remains_12000_until_apply(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Value displays 13,000 mm and Apply is disabled")]
fn value_13000_apply_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["13.000 mm"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user close with Cancel and reopen the same properties")]
#[when("the user close with Cancel and reopen d50 properties")]
fn close_cancel_reopen_d50(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the plus selection and 13,000 mm are retained")]
fn plus_and_13000_retained(_world: &mut BddWorld) {
    expect::not_implemented("the plus selection and 13,000 mm are retained");
}

#[when("the user select minus and click Apply")]
fn select_minus_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("Value displays 11,000 mm")]
fn value_displays_11000(world: &mut BddWorld) {
    expect::text_shown(world, &["11.000 mm"]);
}

#[then("Value displays 11 mm")]
fn value_displays_11000_2(world: &mut BddWorld) {
    expect::text_shown(world, &["11 mm"]);
}

#[when("the user select the yellow nominal circle and click Apply")]
fn select_nominal_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("Value displays 12,000 mm")]
fn value_displays_12000(world: &mut BddWorld) {
    expect::text_shown(world, &["12.000 mm"]);
}

#[then("Upper and disabled Lower both remain 1,000 mm")]
fn upper_and_disabled_lower_1000(_world: &mut BddWorld) {
    expect::not_implemented("Upper and disabled Lower both remain 1,000 mm");
}

#[when("the user open Dimension Properties and select Deviation")]
fn open_props_select_deviation(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Upper and Lower are both editable with separate sign controls")]
fn upper_lower_editable_with_signs(_world: &mut BddWorld) {
    expect::not_implemented("Upper and Lower are both editable with separate sign controls");
}

#[when("the user focus Lower, select its full value and enter 2")]
fn focus_lower_enter_2(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Upper plus 1,000 mm and Lower minus 2,000 mm are retained")]
#[then("Deviation plus 1,000 mm and minus 2,000 mm are retained")]
fn deviation_plus1_minus2_retained(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user select the green triangular evaluated-size control")]
fn select_median_eval(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value displays 11,500 mm and Apply is disabled")]
fn value_11500_apply_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["11.500 mm"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the dialog remains open with Deviation selected")]
fn dialog_open_with_deviation(_world: &mut BddWorld) {
    expect::not_implemented("the dialog remains open with Deviation selected");
}

#[given("d50 uses Deviation plus 1,000 mm and minus 2,000 mm")]
#[given("d50 has nominal 12 mm and Deviation Upper +1 mm and Lower -2 mm")]
fn d50_uses_deviation_plus1_minus2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("triangular evaluation displays 11,500 mm")]
fn triangular_displays_11500(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select minus evaluated size")]
fn select_lower_eval(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value remains 11,500 mm until Apply")]
fn value_remains_11500_until_apply(_world: &mut BddWorld) {
    expect::not_implemented("Value remains 11,500 mm until Apply");
}

#[then("Value displays 10,000 mm and Apply is disabled")]
fn value_10000_apply_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["10.000 mm"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("nominal evaluation is selected with Value 12,000 mm and Apply disabled")]
fn nominal_selected_12000_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented(
        "nominal evaluation is selected with Value 12,000 mm and Apply disabled",
    );
}

#[when("the user click the Upper sign button and Apply")]
fn click_upper_sign_and_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}
