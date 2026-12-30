// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the typed sizes: Symmetric, Deviation, and the limits.

use super::{super::ops, window};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

fn limits_are(world: &BddWorld, upper: &str, lower: &str) {
    let [upper, lower] = [upper, lower].map(|size| format!("{size} mm"));
    window::shows(world, &[("Upper", &upper), ("Lower", &lower)]);
}

fn both_signs(world: &BddWorld, upper: &str, lower: &str) {
    let signs = [format!("Upper Sign {upper}"), format!("Lower Sign {lower}")];
    expect::text_shown(world, &signs.each_ref().map(String::as_str));
}

#[when("the user select Deviation in Dimension Properties")]
#[when("Deviation is selected")]
fn choose_deviation(world: &mut BddWorld) {
    window::kind(world, "Deviation");
}

#[then("both upper and lower tolerance inputs become available")]
#[then("the Upper and Lower numeric fields are enabled")]
fn both_available(world: &mut BddWorld) {
    window::limits_enabled(world, [true, true]);
}

#[then("Type is Default and the tolerance fields are disabled and zero")]
#[then("Type is Default and the disabled tolerance fields show zero")]
fn no_tolerance(world: &mut BddWorld) {
    window::shows(world, &[("Type", "Default")]);
    window::fixed_limits(world, "0.000 mm");
}

#[when("the user select Symmetric tolerance and enter 0.1 in the upper field")]
fn symmetric_size(world: &mut BddWorld) {
    window::kind(world, "Symmetric");
    window::put(world, "Upper", "0.1");
}

#[then("Symmetric tolerance and 0.100 mm magnitudes are retained")]
fn symmetric_is_kept(world: &mut BddWorld) {
    window::shows(world, &[("Type", "Symmetric")]);
    limits_are(world, "0.100", "0.100");
}

#[given("the user applies symmetric 0.1 mm tolerance to d28 in this session")]
fn apply_symmetric(world: &mut BddWorld) {
    window::open(world, "d28");
    symmetric_size(world);
    window::apply(world);
    window::cancel(world);
}

#[when("Upper is replaced with 0.2 and Lower with 0.1")]
fn two_sizes(world: &mut BddWorld) {
    window::put(world, "Upper", "0.2");
    window::put(world, "Lower", "0.1");
}

#[when("the Lower sign is toggled from plus to minus")]
fn turn_lower_sign(world: &mut BddWorld) {
    ops::click_ui(world, "Lower Sign +");
    expect::text_shown(world, &["Lower Sign -"]);
}

#[then("the annotation shows nominal 30 with +0.2 above -0.1")]
fn deviations_written(world: &mut BddWorld) {
    expect::label_shown(world, "30 +0.2 / -0.1");
}

#[then("the dialog shows Upper plus 0.200 mm and Lower minus 0.100 mm")]
fn deviations_in_window(world: &mut BddWorld) {
    limits_are(world, "0.200", "0.100");
    both_signs(world, "+", "-");
}

#[given("Dimension Properties is open for d63 with applied deviations +0.200 and -0.100 mm")]
fn window_with_deviations(world: &mut BddWorld) {
    window::open(world, "d63");
    window::shows(world, &[("Type", "Deviation")]);
    deviations_in_window(world);
}

#[when("Limits-Stacked is selected")]
fn choose_stacked(world: &mut BddWorld) {
    window::kind(world, "Limits-Stacked");
}

#[when("Limits-Linear is selected and applied")]
fn apply_linear(world: &mut BddWorld) {
    window::apply_kind(world, "Limits-Linear");
}

#[given("the user opens d63 Dimension Properties, selects Limits-Linear and applies it")]
fn open_and_apply_linear(world: &mut BddWorld) {
    window::open(world, "d63");
    apply_linear(world);
}

#[then("Upper displays 30.200 mm and Lower displays 29.900 mm")]
#[given("Upper is 30.200 mm and Lower is 29.900 mm")]
fn limits_from_deviations(world: &mut BddWorld) {
    limits_are(world, "30.200", "29.900");
}

#[then("the annotation shows 30.2 above 29.9")]
fn stacked_written(world: &mut BddWorld) {
    expect::label_shown(world, "30.2 / 29.9");
}

#[then(regex = r"^the annotation (?:shows|returns to) ([0-9.]+ - [0-9.]+)(?: on one line)?$")]
fn linear_written(world: &mut BddWorld, text: String) {
    expect::label_shown(world, &text);
}

#[then(regex = r"^(Upper|Lower) shows ([0-9.]+ mm) and the annotation shows ([0-9.]+ - [0-9.]+)$")]
fn limit_and_text(world: &mut BddWorld, field: String, size: String, text: String) {
    window::shows(world, &[(&field, &size)]);
    expect::label_shown(world, &text);
}

#[given(
    "the user opens d63 Dimension Properties, applies Limits-Linear and changes Upper to 31 mm"
)]
fn upper_of_31(world: &mut BddWorld) {
    open_and_apply_linear(world);
    replace(world, "Upper".into(), "31".into());
}

#[given(regex = r"^Limits-Linear (?:shows|retains) Upper ([0-9.]+) mm and Lower ([0-9.]+) mm$")]
#[then(regex = r"^Limits-Linear (?:shows|retains) Upper ([0-9.]+) mm and Lower ([0-9.]+) mm$")]
fn linear_limits(world: &mut BddWorld, upper: String, lower: String) {
    window::shows(world, &[("Type", "Limits-Linear")]);
    limits_are(world, &upper, &lower);
}

#[when(
    regex = r"^(?:the complete )?(Upper|Lower)(?: text)? is replaced with ([0-9]+) and Apply is clicked$"
)]
fn replace(world: &mut BddWorld, field: String, size: String) {
    window::put(world, &field, &size);
    window::apply(world);
}

#[then("the dialog shows Upper 28.000 mm and Lower 29.900 mm without a warning")]
fn inverted_is_accepted(world: &mut BddWorld) {
    limits_are(world, "28.000", "29.900");
    // The status line has the same words as the warning, thus only a dialog counts.
    expect::no_dialog_except(world, &["Dimension Properties"]);
}

#[given(
    "the user opens d63 Dimension Properties and applies Limits-Linear with Upper 31 mm and Lower 29.9 mm"
)]
fn limits_31_and_29(world: &mut BddWorld) {
    window::open(world, "d63");
    window::apply_limits(world, "31", "29.9");
}

#[given("the user changes Upper to 28 mm and applies it in this session")]
fn change_to_28(world: &mut BddWorld) {
    replace(world, "Upper".into(), "28".into());
}

#[when("Cancel closes the dialog and Undo is invoked")]
fn cancel_and_undo(world: &mut BddWorld) {
    window::cancel(world);
    ops::undo(world);
}

#[when("Redo is invoked")]
#[when("Control+Y is pressed")]
fn redo(world: &mut BddWorld) {
    ops::redo(world);
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear, applies Upper 28 mm and Lower 29.9 mm, and reopens Properties"
)]
fn limits_28_and_29(world: &mut BddWorld) {
    window::open(world, "d63");
    window::apply_limits(world, "28", "29.9");
    window::reopen(world);
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear and applies Upper 28 mm and Lower 27 mm"
)]
fn limits_28_and_27(world: &mut BddWorld) {
    window::open(world, "d63");
    window::apply_limits(world, "28", "27");
}

#[given("the user sets d63 to Limits-Linear with Upper 28 mm and Lower 27 mm")]
fn set_limits(world: &mut BddWorld) {
    limits_28_and_27(world);
    window::cancel(world);
}

#[when("the Lower text is replaced with a lone slash")]
fn type_slash(world: &mut BddWorld) {
    window::put(world, "Lower", "/");
}

#[then("the slash is red")]
fn slash_is_red(world: &mut BddWorld) {
    expect::red_text(world, "Lower");
}

#[then("the dialog retains the slash and the annotation remains 27 - 28")]
fn slash_changes_nothing(world: &mut BddWorld) {
    window::shows(world, &[("Lower", "/")]);
    expect::label_shown(world, "27 - 28");
}

#[then("Lower is 27.000 mm and Upper is 28.000 mm")]
fn limits_are_back(world: &mut BddWorld) {
    limits_are(world, "28.000", "27.000");
}

#[then("the malformed replacement has not been retained")]
fn slash_is_gone(world: &mut BddWorld) {
    expect::normal_text(world, "Lower");
    expect::label_shown(world, "27 - 28");
}

#[then("the explicit 27 - 28 annotation remains")]
fn explicit_limits_remain(world: &mut BddWorld) {
    expect::label_shown(world, "27 - 28");
}
