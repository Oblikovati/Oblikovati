// SPDX-License-Identifier: GPL-2.0-only
//! The color of a field, with the color dialog.

use super::{form, lists, pictures};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{await_absent, click_node, eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const DIALOG: &str = "Color";

pub(super) fn choose(world: &mut BddWorld, label: &str, color: [u8; 3]) {
    pictures::remember(world);
    form::press(world, label);
    pick_swatch(world, color);
    confirm(world);
}

/// The name of a swatch has its place in the grid and the numbers of its color.
fn pick_swatch(world: &mut BddWorld, [r, g, b]: [u8; 3]) {
    let color = format!("({r}, {g}, {b})");
    let is_it =
        |node: &A11yNode| node.name.starts_with("basic color") && node.name.ends_with(&color);
    let node = eventually("color swatch", || {
        let found = nodes(world).into_iter().find(is_it);
        found.ok_or_else(|| format!("expected a swatch {color}"))
    });
    click_node(world, &node);
}

#[when("I open its Color control")]
fn open_color(world: &mut BddWorld) {
    pictures::remember(world);
    form::press(world, "Color");
}

#[then("a color dialog shows basic colors and custom color slots")]
fn dialog_is_open(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Basic colors", "Custom colors"]);
}

#[then("the dialog offers Define Custom Colors, OK and Cancel")]
fn dialog_has_answers(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Define Custom Colors", "OK", "Cancel"], true);
}

#[when("I select the blue swatch with RGB values 0, 128 and 192")]
fn pick_blue(world: &mut BddWorld) {
    pick_swatch(world, [0, 128, 192]);
}

#[when("I confirm the color dialog")]
fn confirm(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "OK");
    await_absent(world, "dialog", DIALOG);
}

#[then("the Color control shows RGB values 0, 128 and 192")]
#[given("its color is RGB 0, 128, 192")]
fn color_is_blue(world: &mut BddWorld) {
    lists::check(world, "Color", "RGB 0 128 192");
}

#[then("its captured initial color is RGB 255, 255, 255")]
fn stain_is_white(world: &mut BddWorld) {
    lists::check(world, "Stain Color", "RGB 255 255 255");
}
