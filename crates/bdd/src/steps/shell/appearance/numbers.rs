// SPDX-License-Identifier: GPL-2.0-only
//! A user types numbers, turns the wheel over them, and reads them.

use super::{
    form, lists, pictures,
    windows::EDITOR,
    words::{between, is_value},
};
use crate::{
    steps::shell::live_controls::{center, eventually},
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

/// Wait until the field has the value; "6 inches" is the length and not the text.
pub(super) fn check(world: &BddWorld, label: &str, wanted: &str) {
    eventually("number of an editor", || {
        let shown = form::find(world, label)?.value;
        let message = || format!("{label}: expected {wanted:?}, got {shown:?}");
        is_value(&shown, wanted).then_some(()).ok_or_else(message)
    });
}

fn set(world: &mut BddWorld, label: &str, text: &str) {
    pictures::remember(world);
    form::type_value(world, label, text);
}

/// "Image Fade to 50" as the field and its text.
fn assignment(text: &str) -> (&str, &str) {
    let (label, value) = text.split_once(" to ").expect("\"field to value\"");
    (label.trim_start_matches("the "), value.trim_matches('"'))
}

#[when(r#"I set Glossiness to "0" and press Enter"#)]
#[when("I set Image Fade to 0 and press Enter")]
#[when("I set Image Fade to 50 and press Enter")]
fn type_number(world: &mut BddWorld, step: &Step) {
    let (label, value) = assignment(between(&step.value, "set ", " and press"));
    set(world, label, value);
}

#[when("I set X offset to 2 inches and press Enter")]
#[when("I set X offset to 3 inches and press Enter")]
fn type_offset(world: &mut BddWorld, step: &Step) {
    let (_, value) = assignment(between(&step.value, "set ", " and press"));
    set(world, "X Offset", value.trim_end_matches("ches"));
}

#[when("I set the sample width to 6 inches and press Enter")]
#[when("I enter 20 inches as the sample width and press Enter")]
fn type_width(world: &mut BddWorld, step: &Step) {
    let text = if step.value.contains("20") {
        "20 in"
    } else {
        "6 in"
    };
    set(world, "Sample Width", text);
}

#[when("I set the texture rotation to 45 degrees and press Enter")]
fn type_rotation(world: &mut BddWorld) {
    set(world, "Rotation", "45");
}

#[when("I enter 0.50 for Soften and press Enter")]
fn type_soften(world: &mut BddWorld) {
    set(world, "Soften", "0.50");
}

#[when(expr = "I enter {string} for Image Fade and press Enter")]
fn type_fade(world: &mut BddWorld, text: String) {
    set(world, "Image Fade", "40");
    set(world, "Image Fade", &text);
}

#[when(expr = "I enter {string} for Glossiness and press Enter")]
fn type_glossiness(world: &mut BddWorld, text: String) {
    set(world, "Glossiness", &text);
}

#[then(expr = "Glossiness displays {string}")]
fn glossiness_shows(world: &mut BddWorld, text: String) {
    check(world, "Glossiness", &text);
}

#[then(expr = "Image Fade displays {string}")]
fn fade_shows(world: &mut BddWorld, text: String) {
    check(world, "Image Fade", &text);
}

#[given("the user sets Image Fade to 100")]
#[given("a Generic appearance has a Checker texture and Image Fade 100")]
fn full_fade(world: &mut BddWorld) {
    lists::check(world, "Image", "Checker");
    form::type_value(world, "Image Fade", "100");
    check(world, "Image Fade", "100");
}

#[when("I set Glossiness to 17 and Highlights to Metallic")]
fn gloss_and_metal(world: &mut BddWorld) {
    set(world, "Glossiness", "17");
    lists::choose(world, "Highlights", "Metallic");
}

#[then("Image Fade displays 50 and its slider reflects the value")]
fn fade_and_slider(world: &mut BddWorld) {
    check(world, "Image Fade", "50");
    check(world, "Image Fade Slider", "50");
}

#[when("I increase Number from 3 to 4 with its increment control")]
fn increase_number(world: &mut BddWorld) {
    pictures::remember(world);
    check(world, "Number", "3");
    form::press(world, "Increase Waves Number");
}

#[then("its Image slot is empty and Amount displays 30")]
fn empty_bump(world: &mut BddWorld) {
    form::expand(world, "Bump");
    lists::check(world, "Image", "No image selected");
    check(world, "Amount", "30");
}

#[when("I scroll downward over the numeric Color Temperature field")]
fn wheel_on_number(world: &mut BddWorld) {
    let node = form::show(world, "Color Temperature Value");
    let [x, y] = center(&node);
    world.hover_at([x, y]).expect("point at the number");
    world.scroll_at(x, y, -1).expect("turn the wheel one step");
}

#[then("its value changes to 1849.97 and the preset changes to Custom")]
fn wheel_changes_number(world: &mut BddWorld) {
    check(world, "Color Temperature Value", "1849.97");
    lists::check(world, "Color Temperature", "Custom");
}

#[when("I scroll downward over blank space in the properties form")]
fn wheel_on_form(world: &mut BddWorld) {
    // Beside the title of the section there is no field.
    let title = form::show(world, MOVES);
    let [left, top, _, height] = title.bounds.expect("a title on the screen");
    world.shell.appearance.places = places(world);
    let [x, y] = [left - 12, top + height / 2];
    // The form follows the wheel when the pointer is no longer on the number.
    world.hover_at([x, y]).expect("point at the form");
    std::thread::sleep(form::REST);
    world
        .scroll_at(x, y, -4)
        .expect("turn the wheel on the form");
}

const FIXED: [&str; 3] = [pictures::PREVIEW, "OK", "Apply"];
const MOVES: &str = "Self Illumination";

fn places(world: &BddWorld) -> std::collections::BTreeMap<String, [i16; 4]> {
    let part = form::part_of(&crate::steps::shell::live_controls::nodes(world), EDITOR);
    let is_kept = |name: &str| name == MOVES || FIXED.contains(&name);
    let kept = part.into_iter().filter(|node| is_kept(&node.name));
    kept.filter_map(|node| Some((node.name, node.bounds?)))
        .collect()
}

#[then("the property form scrolls while the preview and footer remain visible")]
fn only_form_moves(world: &mut BddWorld) {
    let before = world.shell.appearance.places.clone();
    eventually("scrolled form", || {
        let now = places(world);
        let is_fixed = FIXED.iter().all(|name| now.get(*name) == before.get(*name));
        let is_moved = now.get(MOVES) != before.get(MOVES);
        let message = || format!("expected only the form to move, got {before:?} then {now:?}");
        (is_fixed && is_moved).then_some(()).ok_or_else(message)
    });
}
