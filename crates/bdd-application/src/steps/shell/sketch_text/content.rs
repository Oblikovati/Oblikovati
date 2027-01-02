// SPDX-License-Identifier: GPL-2.0-only
//! Texts that a scenario needs before its subject: made in the window, as a user makes them (#4429).

use super::{canvas, editor};
use crate::{
    steps::shell::{
        live_controls::{click, eventually},
        shared::tap_live_key,
    },
    world::BddWorld,
};

/// What the color button of the window shows, and the basic color of the scenarios.
pub(super) const COLOR: &str = "Color";
pub(super) const BLUE: &str = "Blue";
/// The button of that basic color in the window for colors.
pub(super) const BLUE_SWATCH: &str = "basic color 6 (0, 128, 255)";
pub(super) const STACK: &str = "Stack";
pub(super) const SYMBOL: &str = "Symbol";
pub(super) const DIAMETER: &str = "Diameter";
pub(super) const MODEL_PARAMETERS: &str = "Parameters - Model";
/// The parameter of the fixtures, as its row tells the value.
pub(super) const D0: &str = "d0 = 10";

/// A live value of a parameter shows this number of digits when its field has no own number.
const MODEL_DIGITS: u8 = 3;

/// Give a style to the selected letters: the name of a button of the window, or [`BLUE`].
pub(super) fn give_style(world: &mut BddWorld, style: &str) {
    if style == BLUE {
        editor::press(world, COLOR);
        choose_blue(world);
    } else {
        editor::press(world, style);
    }
}

/// Take the blue basic color in the window for colors.
pub(super) fn choose_blue(world: &mut BddWorld) {
    click(world, "button", BLUE_SWATCH);
    click(world, "button", "OK");
}

/// Write a text with these styles at the place `nth`, and keep the window open.
pub(super) fn draft(world: &mut BddWorld, nth: usize, content: &str, styles: &[&str]) {
    editor::open_new(world, nth);
    editor::write(world, content);
    editor::select_all(world);
    for style in styles {
        give_style(world, style);
    }
}

/// Accept the text in the window, leave the command, and keep the state of the sketch.
pub(super) fn accept(world: &mut BddWorld) {
    editor::close(world, true);
    editor::leave(world);
    canvas::note(world);
}

/// Place, write, and accept a text.
///
/// # Example
/// `content::create(world, 0, "ab", &["Bold"])`
pub(super) fn create(world: &mut BddWorld, nth: usize, content: &str, styles: &[&str]) {
    draft(world, nth, content, styles);
    accept(world);
}

/// A text that shows the value of the parameter d0.
pub(super) fn create_linked(world: &mut BddWorld, nth: usize) {
    editor::open_new(world, nth);
    editor::insert(world, MODEL_PARAMETERS, D0);
    accept(world);
    expect_linked(world, "10.000");
}

/// A text shows the value of the parameter d0 as `value`. The content of a text has only a mark
/// for a live value, thus the check joins the value of the parameter and the digits of the field.
pub(super) fn expect_linked(world: &BddWorld, value: &str) {
    let digits = value.split('.').nth(1).map_or(0, str::len);
    let wanted = format!("a text with d0 and {digits} digits after the point");
    canvas::expect_texts(world, &wanted, |texts| {
        let mut fields = texts
            .iter()
            .flat_map(|text| text.linked_fields.iter().flatten());
        fields.any(|field| {
            let shown = field.precision.as_deref().copied().unwrap_or(MODEL_DIGITS);
            field.parameter == "d0" && usize::from(shown) == digits
        })
    });
    expect_source(world, value);
}

/// The parameter d0 has this value in millimetres.
pub(super) fn expect_source(world: &BddWorld, value: &str) {
    let wanted: f64 = value.parse().expect("a number in the step");
    eventually("value of d0", || {
        let listed = world.client()?.parameters().list();
        let listed = listed.map_err(|cause| format!("parameters.list: {cause}"))?;
        let mut parameters = listed.parameters.into_iter().flatten();
        let source = parameters.find(|it| it.name == "d0").ok_or("expected d0")?;
        let number = source.value.split_whitespace().next();
        let found: Option<f64> = number.and_then(|number| number.parse().ok());
        let message = || format!("expected {wanted} mm, got {:?}", source.value);
        let same = found.is_some_and(|found| (found - wanted).abs() < 1e-6);
        same.then_some(()).ok_or_else(message)
    });
}

/// Replace the content of the open window with 1 above 2.
pub(super) fn stack_one_half(world: &mut BddWorld) {
    editor::replace(world, "1/2");
    editor::select_all(world);
    editor::press(world, STACK);
}

/// The sketch has this number of texts with 1 above 2.
pub(super) fn expect_fractions(world: &BddWorld, count: usize) {
    canvas::expect_texts(world, &format!("{count} stacked fractions"), |texts| {
        let stacked = texts.iter().filter(|text| {
            let fractions = text.stacked_fractions.as_deref();
            fractions.is_some_and(|it| !it.is_empty())
        });
        stacked.count() == count
    });
}

/// A blue 1/2 in Arial with the height 6.10 mm and the width 50.
pub(super) fn draft_narrow_fraction(world: &mut BddWorld, nth: usize) {
    editor::open_new(world, nth);
    stack_one_half(world);
    give_style(world, BLUE);
    editor::choose(world, "Font", "Arial");
    editor::choose(world, "Size", "6.10 mm");
    editor::type_in(world, "Width", "50");
}

/// Put a diameter symbol after the last letter.
pub(super) fn append_diameter(world: &mut BddWorld) {
    caret_to_end(world);
    editor::choose(world, SYMBOL, DIAMETER);
}

pub(super) fn caret_to_end(world: &mut BddWorld) {
    editor::select_all(world);
    tap_live_key(world, "End");
}

/// AB in blue with a diameter symbol after it.
pub(super) fn create_blue_diameter(world: &mut BddWorld, nth: usize) {
    draft(world, nth, "AB", &[BLUE]);
    append_diameter(world);
    accept(world);
}
