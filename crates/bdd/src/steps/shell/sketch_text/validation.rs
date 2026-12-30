// SPDX-License-Identifier: GPL-2.0-only
//! Steps for stacked fractions, and for sizes that the Format Text window refuses.

use super::{
    canvas,
    content::{self, STACK},
    editor,
};
use crate::{
    steps::{
        drawing::text_ui::FORMAT_TEXT,
        expect,
        shell::{live_controls::eventually, shared::tap_live_key, shared::type_live_text},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates blue uppercase AB Text with a diameter symbol and accepts it")]
#[given("the user creates and accepts blue uppercase AB Text with a diameter symbol")]
fn blue_diameter(world: &mut BddWorld) {
    content::create_blue_diameter(world, 0);
}

#[when("the user replaces its content with the characters 1, slash, and 2")]
fn replace_with_fraction(world: &mut BddWorld) {
    editor::replace(world, "1/2");
}

#[when("the user selects the fraction and click the enabled stack control")]
fn stack(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::select_all(world);
    expect::widget_enabled(world, &[STACK], true);
    editor::press(world, STACK);
}

#[then("the preview displays 1 above 2")]
fn stack_is_drawn(world: &mut BddWorld) {
    expect::widget_checked(world, &[STACK], true);
    canvas::expect_picture_change(world, true);
}

#[then("the stacked fraction remains and the status shows 35 dimensions needed")]
#[then("the stacked fraction returns with 35 dimensions needed")]
fn fraction_at_35(world: &mut BddWorld) {
    content::expect_fractions(world, 1);
    expect::dimensions_needed(world, 35);
}

#[given(
    "the user reopens that Text, replaces its content with 1/2, stacks the selected fraction and accepts it in this session"
)]
fn accept_fraction(world: &mut BddWorld) {
    editor::reopen(world);
    content::stack_one_half(world);
    // The state before the edit stays the noted one, because the next step undoes the edit.
    editor::close(world, true);
    content::expect_fractions(world, 1);
}

#[then("the previous AB diameter content returns")]
fn diameter_returns(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
}

#[given("the user created a stacked fraction, reopened Format Text and set its width to 50")]
fn narrow_fraction(world: &mut BddWorld) {
    editor::open_new(world, 0);
    content::stack_one_half(world);
    content::accept(world);
    editor::reopen(world);
    editor::type_in(world, "Width", "50");
    expect::field_value(world, "Width", "50");
}

#[when("the user focuses width, select its value, enter 0, and press Tab")]
fn type_zero_width(world: &mut BddWorld) {
    editor::type_in(world, "Width", "0");
}

/// A message window is open in front of Format Text, and its text has these words.
fn expect_message(world: &BddWorld, words: &str) {
    expect::panel_open(world, &["Text Value"], true);
    expect::text_shown(world, &[words]);
}

#[then("a separate out-of-expected-range warning appears")]
fn width_is_refused(world: &mut BddWorld) {
    expect_message(world, "expected range");
}

/// Keys go to the field without a click, and they replace the selected zero.
#[then("zero is selected for correction")]
fn zero_is_selected(world: &mut BddWorld) {
    expect::field_value(world, "Width", "0");
    eventually("keyboard of the width field", || {
        let nodes = world.query_widgets()?;
        let mut fields = nodes
            .iter()
            .filter(|it| it.role == "text" && it.name == "Width");
        let focused = fields.any(|field| field.focused);
        focused
            .then_some(())
            .ok_or_else(|| "expected the focus in Width".into())
    });
}

#[when("the user enters 5 then 0 and press Tab")]
fn type_50_without_click(world: &mut BddWorld) {
    type_live_text(world, "5");
    type_live_text(world, "0");
    tap_live_key(world, "Tab");
}

#[then("width 50 is displayed without another warning")]
fn width_is_accepted(world: &mut BddWorld) {
    expect::field_value(world, "Width", "50");
    expect::text_absent(world, &["expected range"]);
    editor::expect_open(world, true);
}

#[given("the user opens the blue stacked fraction in Format Text")]
fn open_saved_fraction(world: &mut BddWorld) {
    let at = canvas::pixel_of_text(world, "with a blue fraction", |text| {
        let mut runs = text.formatting_runs.iter().flatten();
        text.stacked_fractions.is_some() && runs.any(canvas::is_blue)
    });
    editor::open_at(world, at);
}

#[given("the fraction editor shows height 6.10 mm")]
fn height_is_610(world: &mut BddWorld) {
    expect::field_value(world, "Size", "6.10 mm");
}

#[when("the user selects height, enter 0, and press Tab")]
fn type_zero_height(world: &mut BddWorld) {
    editor::type_in(world, "Size", "0");
}

#[then("the application requests a size greater than .01 mm")]
fn height_is_refused(world: &mut BddWorld) {
    expect_message(world, ".01 mm");
}

#[then("the fraction remains and Ready shows 47 dimensions needed")]
fn fraction_at_47(world: &mut BddWorld) {
    expect::dialog_absent(world, FORMAT_TEXT);
    canvas::expect_as_noted(world);
    expect::dimensions_needed(world, 47);
}
