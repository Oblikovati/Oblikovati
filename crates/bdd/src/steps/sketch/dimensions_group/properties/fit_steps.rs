// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the tolerance types that need no typed size: fits, Basic, MAX, and MIN.

use super::window;
use crate::steps::drawing::{
    frame_probe::assert_label_has_rectangular_frame, panel_fields::choose_option,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

/// The fit of the scenarios, as the view writes it.
const FIT: &str = "30 zc7 +0.239 / +0.218";
const FIT_LIMITS: [(&str, &str); 2] = [("Upper", "0.239 mm"), ("Lower", "0.218 mm")];

fn has_fit(world: &BddWorld) {
    window::shows(world, &[("Hole", "N/A"), ("Shaft", "zc7")]);
    window::shows(world, &FIT_LIMITS);
    expect::text_shown(world, &["Upper Sign +", "Lower Sign +"]);
}

#[when("the user choose Limits/Fits-Show Tolerance")]
fn choose_fit(world: &mut BddWorld) {
    window::kind(world, "Limits/Fits-Show Tolerance");
}

#[then("manual upper and lower fields are disabled and Hole and Shaft selectors are available")]
fn classes_available(world: &mut BddWorld) {
    window::limits_enabled(world, [false, false]);
    expect::field_enabled(world, "Hole", true);
    expect::field_enabled(world, "Shaft", true);
}

#[then(
    regex = r"^(?:the initial H7 Hole with Shaft N/A shows|Hole H7 and Shaft N/A show) upper ([0-9.]+) mm and lower 0.000 mm$"
)]
fn first_fit(world: &mut BddWorld, upper: String) {
    window::shows(world, &[("Hole", "H7"), ("Shaft", "N/A")]);
    window::shows(
        world,
        &[("Upper", &format!("{upper} mm")), ("Lower", "0.000 mm")],
    );
}

#[when("the user change Hole to H8")]
fn choose_hole(world: &mut BddWorld) {
    choose_option(world, "Hole", "H8");
}

#[then("upper changes to 0.018 mm and lower remains 0.000 mm")]
fn wider_hole(world: &mut BddWorld) {
    window::shows(world, &[("Upper", "0.018 mm"), ("Lower", "0.000 mm")]);
}

#[when("the user select shaft zc7 from its visible choices")]
fn choose_shaft(world: &mut BddWorld) {
    choose_option(world, "Shaft", "zc7");
}

#[when("Limits/Fits-Show Tolerance is selected and Shaft zc7 is applied")]
fn apply_fit(world: &mut BddWorld) {
    choose_fit(world);
    choose_shaft(world);
    window::apply(world);
}

#[then(
    "Hole changes to N/A and the displayed magnitudes are upper 0.239 mm and lower 0.218 mm with positive signs"
)]
#[then("the applied shaft choice and calculated tolerance magnitudes remain")]
fn shaft_values(world: &mut BddWorld) {
    has_fit(world);
}

#[then("the selected type, shaft and tolerance numbers persist")]
fn fit_is_kept(world: &mut BddWorld) {
    window::shows(world, &[("Type", "Limits/Fits-Show Tolerance")]);
    has_fit(world);
}

#[when("the user click Apply and then Cancel")]
fn apply_and_cancel(world: &mut BddWorld) {
    window::apply(world);
    window::cancel(world);
}

#[given(
    "the user applies shaft fit zc7 to d63, closes Properties, then reopens and closes Properties without changes"
)]
fn fit_and_look(world: &mut BddWorld) {
    window::open(world, "d63");
    apply_fit(world);
    window::reopen(world);
    window::cancel(world);
}

#[then("the annotation displays 30 zc7 with stacked positive 0.239 and 0.218")]
#[then("the annotation retains 30 zc7 with the two positive tolerance numbers")]
#[then("30 zc7 and positive 0.239 and 0.218 return")]
#[given("the shaft-fit annotation remains")]
fn fit_is_written(world: &mut BddWorld) {
    expect::label_shown(world, FIT);
}

#[then("the annotation displays plain 30")]
fn plain_size(world: &mut BddWorld) {
    expect::label_shown(world, "30");
}

#[given("d63 has nominal 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal 30 mm and shaft zc7 with deviations +0.239 and +0.218 mm")]
fn window_has_fit(world: &mut BddWorld) {
    window::ready(world);
    has_fit(world);
}

#[given("d63 has nominal value 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
fn line_has_fit(world: &mut BddWorld) {
    window::open(world, "d63");
    window::shows(world, &[("Value", "30.000 mm")]);
    has_fit(world);
    window::cancel(world);
}

#[given("d63 uses Nominal evaluated size and shaft zc7 at nominal 30 mm")]
#[given("d63 has nominal 30 mm with Hole N/A and Shaft zc7")]
fn nominal_fit(world: &mut BddWorld) {
    expect::radio_chosen(world, "Nominal Size");
    window::shows(world, &[("Value", "30.000 mm")]);
    has_fit(world);
}

#[when("Limits/Fits-Show Size Limits is selected")]
fn choose_size_limits(world: &mut BddWorld) {
    window::kind(world, "Limits/Fits-Show Size Limits");
}

#[then("the disabled upper and lower fields show 30.239 mm and 30.218 mm")]
fn largest_and_smallest(world: &mut BddWorld) {
    window::shows(world, &[("Upper", "30.239 mm"), ("Lower", "30.218 mm")]);
    window::limits_enabled(world, [false, false]);
}

#[then("the annotation shows 30 zc7 with stacked size limits 30.239 and 30.218")]
fn size_limits_written(world: &mut BddWorld) {
    expect::label_shown(world, "30 zc7 30.239 / 30.218");
}

#[when(regex = r"^(MAX|MIN|Limits/Fits-Stacked|Limits/Fits-Linear) is selected and applied$")]
fn apply_type(world: &mut BddWorld, kind: String) {
    window::apply_kind(world, &kind);
}

#[then("the annotation shows 30 zc7 without the numeric size-limit stack")]
#[then("the annotation again shows 30 zc7")]
fn only_the_class(world: &mut BddWorld) {
    expect::label_shown(world, "30 zc7");
}

#[when("Basic is selected and Apply is clicked")]
fn apply_basic(world: &mut BddWorld) {
    window::apply_kind(world, "Basic");
}

#[then("the annotation shows 30 inside a rectangular box")]
fn basic_frame(world: &mut BddWorld) {
    expect::label_shown(world, "30");
    assert_label_has_rectangular_frame(world, "30");
}

#[then("Upper and Lower numeric fields and fit selectors are disabled")]
fn nothing_to_set(world: &mut BddWorld) {
    window::limits_enabled(world, [false, false]);
    expect::field_enabled(world, "Hole", false);
    expect::field_enabled(world, "Shaft", false);
}

#[then(regex = r"^its annotation shows (30 M(?:AX|IN))$")]
fn largest_or_smallest(world: &mut BddWorld, text: String) {
    expect::label_shown(world, &text);
}
