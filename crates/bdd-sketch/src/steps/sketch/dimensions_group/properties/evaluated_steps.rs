// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the evaluated size in `sketch/dimension-settings`, with a decimal comma.

use super::window;
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

fn waits_for_apply(world: &BddWorld, value: &str) {
    expect::widget_enabled(world, &["Apply"], true);
    window::reads(world, &[("Value", value)]);
}

fn is_applied(world: &BddWorld, value: &str) {
    window::applied(world);
    window::reads(world, &[("Value", value)]);
}

fn apply_size(world: &mut BddWorld, size: &str) {
    window::choose_size(world, size);
    window::apply(world);
}

#[when("the user select the plus evaluated-size button")]
#[when("the user select the upper evaluated-size plus icon")]
fn choose_upper(world: &mut BddWorld) {
    window::choose_size(world, "Upper");
}

#[when("the user select minus evaluated size")]
fn choose_lower(world: &mut BddWorld) {
    window::choose_size(world, "Lower");
}

#[when("the user select the green triangular evaluated-size control")]
fn choose_median(world: &mut BddWorld) {
    window::choose_size(world, "Median");
}

#[when("the user select minus and click Apply")]
fn apply_lower(world: &mut BddWorld) {
    apply_size(world, "Lower");
}

#[when("the user select the yellow nominal circle and click Apply")]
fn apply_nominal(world: &mut BddWorld) {
    apply_size(world, "Nominal");
}

#[when("the user select the triangular evaluated-size button and Apply")]
fn apply_median(world: &mut BddWorld) {
    apply_size(world, "Median");
}

#[then("Value remains 12,000 mm until Apply")]
#[then("Value stays 12 mm until Apply")]
fn waits_with_12(world: &mut BddWorld) {
    waits_for_apply(world, "12,000 mm");
}

#[then("Value remains 11,500 mm until Apply")]
fn waits_with_11_5(world: &mut BddWorld) {
    waits_for_apply(world, "11,500 mm");
}

#[then(regex = r"^Value displays ([0-9]+,[0-9]{3} mm)(?: and Apply is disabled)?$")]
fn value_applied(world: &mut BddWorld, value: String) {
    is_applied(world, &value);
}

/// The scenarios -14 and -15 write the sizes short, and the application has the decimal comma.
#[then(regex = r"^Value displays (11|12|12\.5) mm(?: and Apply is disabled)?$")]
fn short_value_applied(world: &mut BddWorld, value: String) {
    let millimetres: f64 = value.parse().expect("a size of the step");
    let shown = format!("{millimetres:.3} mm").replace('.', ",");
    is_applied(world, &shown);
}

#[then("the plus selection and 13,000 mm are retained")]
fn upper_is_kept(world: &mut BddWorld) {
    expect::radio_chosen(world, "Upper Size");
    is_applied(world, "13,000 mm");
}

#[given("triangular evaluation displays 11,500 mm")]
fn starts_with_median(world: &mut BddWorld) {
    expect::radio_chosen(world, "Median Size");
    is_applied(world, "11,500 mm");
}

#[then("nominal evaluation is selected with Value 12,000 mm and Apply disabled")]
fn nominal_is_kept(world: &mut BddWorld) {
    expect::radio_chosen(world, "Nominal Size");
    is_applied(world, "12,000 mm");
}

#[given("Upper -1 mm and Lower -2 mm with upper evaluated Value 11 mm")]
fn starts_with_negative_upper(world: &mut BddWorld) {
    window::deviations(world, ["-", "1,000 mm"], ["-", "2,000 mm"]);
    expect::radio_chosen(world, "Upper Size");
    is_applied(world, "11,000 mm");
}
