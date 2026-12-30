// SPDX-License-Identifier: GPL-2.0-only
//! The size, the place and the turn of a texture sample.

use super::{form, lists, numbers, pictures, textures};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

const LINK_SIZE: &str = "Link Sample Size";
const LINK_PLACE: &str = "Link Position";

fn link(world: &mut BddWorld, label: &str, on: bool) {
    pictures::remember(world);
    form::set_switch(world, label, on);
    world.shell.appearance.section = None;
}

fn is_linked(world: &BddWorld, label: &str) -> bool {
    form::switch(world, label)
        .expect("a link check box")
        .checked
}

fn set(world: &mut BddWorld, label: &str, text: &str, wanted: &str) {
    form::type_value(world, label, text);
    numbers::check(world, label, wanted);
}

#[given("the user opens the Checker texture editor and sets linked width and height to 12 inches")]
fn linked_size(world: &mut BddWorld) {
    link(world, LINK_SIZE, true);
    set(world, "Sample Width", "12 in", "12 inches");
    numbers::check(world, "Sample Height", "12 inches");
}

#[given(
    "a Checker texture is open in the Texture Editor with sample width and height of 12 inches"
)]
fn checker_of_a_foot(world: &mut BddWorld) {
    numbers::check(world, "Sample Width", "12 inches");
    numbers::check(world, "Sample Height", "12 inches");
}

#[given(
    "the user opens the Checker texture editor, unlinks width and height, sets width to 6 inches, height to 12 inches and rotation to 45 degrees"
)]
fn narrow_and_turned(world: &mut BddWorld) {
    link(world, LINK_SIZE, false);
    set(world, "Sample Width", "6 in", "6 inches");
    set(world, "Sample Height", "12 in", "12 inches");
    set(world, "Rotation", "45", "45 degrees");
}

#[given(
    "the user opens the Checker texture editor, unlinks position offsets and sets X and Y to 0 inches"
)]
fn no_offset(world: &mut BddWorld) {
    link(world, LINK_PLACE, false);
    set(world, "X Offset", "0 in", "0 inches");
    set(world, "Y Offset", "0 in", "0 inches");
}

#[given("its unlinked X and Y offsets both display 0 inches")]
fn offsets_are_zero(world: &mut BddWorld) {
    assert!(!is_linked(world, LINK_PLACE), "offsets: expected no link");
    offsets(world, "0 inches", "0 inches");
}

#[given("the user opens the Checker texture editor and sets Soften to 0")]
fn sharp(world: &mut BddWorld) {
    set(world, "Soften", "0", "0");
}

#[given("a Checker texture with Soften 0 is open in the Texture Editor")]
fn is_sharp(world: &mut BddWorld) {
    checker_is_open(world);
    numbers::check(world, "Soften", "0");
}

#[given("a Checker texture is open in the Texture Editor")]
#[given("a Gradient texture is open in the Texture Editor")]
fn checker_is_open(world: &mut BddWorld) {
    textures::slot_shows_texture(world, "Image");
    let name = world.shell.appearance.texture.clone().unwrap_or_default();
    let title = format!("{}: {name}", super::windows::TEXTURE);
    super::windows::await_window(world, &title);
}

#[given(
    "the user opens the Wood Image texture editor and sets linked sample width and height to 39 inches"
)]
fn large_oak(world: &mut BddWorld) {
    lists::check(world, "Image", "Oak.png");
    form::press(world, "Image");
    super::windows::await_window(world, super::windows::TEXTURE);
    link(world, LINK_SIZE, true);
    set(world, "Sample Width", "39 in", "39 inches");
    super::windows::close(world, super::windows::TEXTURE);
}

/// The next step of the scenario opens the editor with the thumbnail.
#[given("an image texture has linked sample width and height of 39 inches")]
fn oak_is_large(world: &mut BddWorld) {
    form::press(world, "Image");
    super::windows::await_window(world, super::windows::TEXTURE);
    assert!(is_linked(world, LINK_SIZE), "sample size: expected a link");
    numbers::check(world, "Sample Width", "39 inches");
    numbers::check(world, "Sample Height", "39 inches");
}

#[when("I unlink the sample width and height")]
fn unlink_size(world: &mut BddWorld) {
    link(world, LINK_SIZE, false);
}

#[when("I link the position offsets")]
fn link_place(world: &mut BddWorld) {
    link(world, LINK_PLACE, true);
}

fn offsets(world: &BddWorld, x: &str, y: &str) {
    numbers::check(world, "X Offset", x);
    numbers::check(world, "Y Offset", y);
}

#[then("X and Y both display 2 inches")]
#[then("X and Y both display 3 inches")]
#[then("X displays 2 inches and Y remains 0 inches")]
fn offsets_show(world: &mut BddWorld, step: &Step) {
    match step.value.as_str() {
        "X and Y both display 2 inches" => offsets(world, "2 inches", "2 inches"),
        "X and Y both display 3 inches" => offsets(world, "3 inches", "3 inches"),
        _ => offsets(world, "2 inches", "0 inches"),
    }
}

#[then("the sample dimensions remain 6 by 12 inches")]
#[then("the sample width displays 6 inches and the sample height remains 12 inches")]
fn six_by_twelve(world: &mut BddWorld) {
    numbers::check(world, "Sample Width", "6 inches");
    numbers::check(world, "Sample Height", "12 inches");
}

#[then("the sample width and height each show 20 inches")]
fn twenty(world: &mut BddWorld) {
    numbers::check(world, "Sample Width", "20 inches");
    numbers::check(world, "Sample Height", "20 inches");
}

#[then("the texture preview dimension annotations show 20 inches")]
fn annotations(world: &mut BddWorld) {
    let node = super::windows::control(world, super::windows::TEXTURE, "label", pictures::SAMPLE);
    assert_eq!(node.value, "508.00 mm x 508.00 mm", "20 inches are 508 mm");
}
