// SPDX-License-Identifier: GPL-2.0-only
//! Steps that choose a tolerance in the window and read it with a decimal comma.

use super::{super::ops, window};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

fn symmetric_is_kept(world: &BddWorld) {
    let fields = [
        ("Type", "Symmetric"),
        ("Upper", "1,000 mm"),
        ("Lower", "1,000 mm"),
    ];
    window::reads(world, &fields);
    window::limits_enabled(world, [true, false]);
}

#[given("d50 Dimension Properties initially shows Default tolerance")]
#[given("d50 properties show nominal 12,000 mm and Default tolerance")]
fn starts_with_default(world: &mut BddWorld) {
    window::reads(world, &[("Value", "12,000 mm"), ("Type", "Default")]);
}

#[then("Upper becomes available, Lower remains disabled and Apply is enabled")]
fn only_upper(world: &mut BddWorld) {
    window::limits_enabled(world, [true, false]);
    expect::widget_enabled(world, &["Apply"], true);
}

#[when("the user choose Symmetric without applying it and click Cancel")]
fn drop_symmetric(world: &mut BddWorld) {
    window::kind(world, "Symmetric");
    window::cancel(world);
}

#[when("reopen the same annotation's Dimension Properties")]
fn open_again(world: &mut BddWorld) {
    window::ready(world);
}

#[when("the user close with Cancel and reopen the same dimension properties")]
#[when("the user close with Cancel and reopen the same properties")]
#[when("the user close with Cancel and reopen d50 properties")]
fn cancel_and_open(world: &mut BddWorld) {
    window::cancel(world);
    window::ready(world);
}

#[then("Tolerance Type is Default and Apply is disabled")]
fn default_is_back(world: &mut BddWorld) {
    window::reads(world, &[("Type", "Default")]);
    window::applied(world);
}

#[then("Name d50, Value 12,000 mm and original precision remain visible")]
fn first_values(world: &mut BddWorld) {
    window::reads(world, &[("Name", "d50"), ("Value", "12,000 mm")]);
    window::has_noted_precision(world);
}

#[when("the user click Cancel again")]
#[when("the user close the unchanged dialog with Cancel")]
#[when("the user close with Cancel")]
fn close_window(world: &mut BddWorld) {
    window::cancel(world);
}

#[when("the user select Symmetric and focus Upper")]
fn symmetric_upper(world: &mut BddWorld) {
    window::kind(world, "Symmetric");
    ops::click_ui(world, "Upper");
}

/// The click of the earlier step put the focus in Upper.
#[when("select its full value and enter 1")]
fn enter_1(world: &mut BddWorld) {
    window::put(world, "Upper", "1");
}

#[then("Upper displays 1,000 mm and Apply becomes disabled while the dialog stays open")]
fn upper_is_applied(world: &mut BddWorld) {
    window::applied(world);
    window::reads(world, &[("Upper", "1,000 mm")]);
}

#[then("nominal Value remains 12,000 mm")]
fn nominal_remains(world: &mut BddWorld) {
    window::reads(world, &[("Value", "12,000 mm")]);
}

#[then("Type is Symmetric and Upper and disabled Lower both display 1,000 mm")]
fn symmetric_after_reopen(world: &mut BddWorld) {
    symmetric_is_kept(world);
}

#[then("nominal Value and precision retain their original values")]
fn nominal_and_precision(world: &mut BddWorld) {
    nominal_remains(world);
    window::has_noted_precision(world);
}

#[given("d50 has nominal 12,000 mm and applied Symmetric tolerance 1,000 mm")]
#[given("d50 has nominal 12,000 mm and applied Symmetric 1,000 mm tolerance")]
fn starts_with_symmetric(world: &mut BddWorld) {
    window::work_with(world, "d50");
    window::ready(world);
    nominal_remains(world);
    symmetric_is_kept(world);
}

#[then("Upper and disabled Lower both remain 1,000 mm")]
fn symmetric_remains(world: &mut BddWorld) {
    symmetric_is_kept(world);
}

#[when("the user open Dimension Properties and select Deviation")]
fn choose_deviation(world: &mut BddWorld) {
    window::kind(world, "Deviation");
}

#[then("Upper and Lower are both editable with separate sign controls")]
fn both_with_signs(world: &mut BddWorld) {
    window::limits_enabled(world, [true, true]);
    expect::text_shown(world, &["Upper Sign", "Lower Sign"]);
}

#[when("the user focus Lower, select its full value and enter 2")]
fn enter_lower(world: &mut BddWorld) {
    window::put(world, "Lower", "2");
}

#[then("Upper plus 1,000 mm and Lower minus 2,000 mm are retained")]
#[then("Deviation plus 1,000 mm and minus 2,000 mm are retained")]
#[given("d50 uses Deviation plus 1,000 mm and minus 2,000 mm")]
fn plus_1_minus_2(world: &mut BddWorld) {
    window::reads(world, &[("Type", "Deviation")]);
    window::deviations(world, ["+", "1,000 mm"], ["-", "2,000 mm"]);
}

#[given("d50 has nominal 12 mm and Deviation Upper +1 mm and Lower -2 mm")]
fn starts_with_deviation(world: &mut BddWorld) {
    nominal_remains(world);
    plus_1_minus_2(world);
}

#[then("the dialog remains open with Deviation selected")]
fn deviation_stays(world: &mut BddWorld) {
    window::reads(world, &[("Type", "Deviation")]);
}

#[when("the user click the Upper sign button and Apply")]
fn turn_upper(world: &mut BddWorld) {
    ops::click_ui(world, "Upper Sign +");
    window::apply(world);
}

#[then("Upper is -1 mm and Lower remains -2 mm without a diagnostic")]
fn both_negative(world: &mut BddWorld) {
    window::deviations(world, ["-", "1,000 mm"], ["-", "2,000 mm"]);
    window::no_diagnostic(world);
}

#[when("the user toggle Lower to +2 mm and click Apply")]
fn turn_lower(world: &mut BddWorld) {
    ops::click_ui(world, "Lower Sign -");
    window::apply(world);
}

#[then("the signs are retained and Apply becomes disabled without a diagnostic")]
fn reversed_limits(world: &mut BddWorld) {
    window::applied(world);
    window::deviations(world, ["-", "1,000 mm"], ["+", "2,000 mm"]);
    window::no_diagnostic(world);
}

#[when("the user restore Upper +1 mm, Lower -2 mm and the nominal control")]
fn restore_all(world: &mut BddWorld) {
    ops::click_ui(world, "Upper Sign -");
    ops::click_ui(world, "Lower Sign +");
    window::choose_size(world, "Nominal");
}

#[then("the dialog closes and the annotation displays 12")]
fn closed_with_12(world: &mut BddWorld) {
    window::is_closed(world);
    expect::label_shown(world, "12");
}
