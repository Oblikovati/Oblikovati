// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the evaluated size and of the Value field.

use super::super::expression_tool;
use super::{
    super::{line_tool, ops},
    window,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

fn value_is(world: &BddWorld, value: &str) {
    window::shows(world, &[("Value", &format!("{value} mm"))]);
}

#[when(regex = r"^(Upper|Lower|Median) is selected(?: in Dimension Properties)?$")]
fn choose_size(world: &mut BddWorld, size: String) {
    let name = format!("{size} Size");
    ops::click_ui(world, &name);
    expect::radio_chosen(world, &name);
}

#[when("the yellow circle identified by the Nominal tooltip is selected")]
fn choose_nominal(world: &mut BddWorld) {
    choose_size(world, "Nominal".into());
}

#[then(
    regex = r"^(?:the disabled )?Value(?: field)? (?:still )?(?:remains|shows) ([0-9.]+) mm(?: before Apply| after Apply| after each Apply)?$"
)]
fn value_shown(world: &mut BddWorld, value: String) {
    value_is(world, &value);
    expect::field_enabled(world, "Value", false);
}

#[then(regex = r"^nominal Value remains ([0-9.]+) (mm|deg)$")]
#[then(regex = r"^the nominal value remains ([0-9.]+) (mm)$")]
fn nominal_value(world: &mut BddWorld, value: String, unit: String) {
    window::shows(world, &[("Value", &format!("{value} {unit}"))]);
}

#[then("Upper remains selected and Value shows 30.239 mm")]
fn upper_is_kept(world: &mut BddWorld) {
    expect::radio_chosen(world, "Upper Size");
    value_is(world, "30.239");
}

#[given("Dimension Properties shows the applied Upper value 30.239 mm")]
fn starts_with_upper(world: &mut BddWorld) {
    upper_is_kept(world);
}

#[given("Lower has been applied with Value 30.218 mm")]
fn starts_with_lower(world: &mut BddWorld) {
    expect::radio_chosen(world, "Lower Size");
    value_is(world, "30.218");
}

#[given("Dimension Properties shows Median applied with Value 30.2285 mm")]
fn starts_with_median(world: &mut BddWorld) {
    expect::radio_chosen(world, "Median Size");
    value_is(world, "30.2285");
}

#[then("the annotation retains nominal 30 with the shaft-fit deviations")]
fn text_keeps_nominal(world: &mut BddWorld) {
    expect::label_shown(world, "30 zc7 +0.239 / +0.218");
}

#[given("the line endpoints have nominal component separations 30 mm and 60 mm")]
fn line_of_30_and_60(world: &mut BddWorld) {
    line_tool::spans(world, 0, [30.0, 60.0]);
}

#[given("the user opens Dimension Properties, selects Upper, clicks Apply and closes the dialog")]
fn apply_upper(world: &mut BddWorld) {
    window::open(world, "d63");
    choose_size(world, "Upper".into());
    window::apply(world);
    window::cancel(world);
}

#[when("the two component-controlled line endpoints are measured")]
fn measure_line(world: &mut BddWorld) {
    expression_tool::measure_ends(world);
}

#[then("their distance is 67.082 mm with Delta Y 30 mm and Delta Z 60 mm")]
fn nominal_distance(world: &mut BddWorld) {
    expression_tool::ends_measured(world, ["30.000", "60.000", "67.082"]);
}

#[then("their displayed positions match the nominal fixture measurement")]
fn nominal_places(world: &mut BddWorld) {
    line_tool::spans(world, 0, [30.0, 60.0]);
}
