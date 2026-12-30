// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch patterns & viewport (#4306).

use crate::{
    steps::{drawing::frame_probe::red_pixels_of_widget, expect},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

/// The next typed letter shows in this time.
const KEY_TIME: Duration = Duration::from_secs(3);
/// The color of a value follows a change in this time.
const COLOR_TIME: Duration = Duration::from_secs(3);

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;
pub(super) use crate::steps::live_checks::assert_camera_valid;

pub(super) fn scroll_viewport(world: &mut BddWorld, delta_y: i16) {
    world
        .scroll_at(400, 300, delta_y)
        .expect("scroll_at viewport");
}

pub(in crate::steps::sketch) fn set_field(world: &mut BddWorld, label: &str, value: &str) {
    click_ui(world, label);
    press_ctrl(world, 'a');
    world
        .type_text(value)
        .unwrap_or_else(|e| panic!("type {value:?} into {label:?}: {e}"));
    typed_text_arrives(world, label, value);
    expect::field_value(world, label, value);
}

/// The window takes one change of a key in each frame, and a new picture can need more than 0.1 s.
/// A click after the last key thus comes before the value is complete, and OK then refuses it
/// (pattern-circular-09). Wait while the value still changes.
fn typed_text_arrives(world: &BddWorld, label: &str, value: &str) {
    let shown = || world.find_widget(label).map(|field| field.value).ok();
    let mut last = shown();
    while last.as_deref() != Some(value) {
        let next = wait_for(KEY_TIME, || Some(shown()).filter(|next| *next != last));
        let Some(next) = next else { return };
        last = next;
    }
}

/// The value in the field `name` is red or not. The color follows the keys after some frames.
///
/// # Example
/// `ops::value_is_red(world, "Count", true)`
pub(super) fn value_is_red(world: &mut BddWorld, name: &str, red: bool) {
    let settled = wait_for(COLOR_TIME, || {
        ((red_pixels_of_widget(world, name) > 0) == red).then_some(())
    });
    assert!(settled.is_some(), "value in {name:?}: expected red = {red}");
}

/// Click OK in the message about the range. The panel behind it also has an OK button, thus the
/// message must be open before the click.
///
/// # Example
/// `ops::dismiss_range_message(world)`
pub(super) fn dismiss_range_message(world: &mut BddWorld) {
    expect::text_shown(world, &["expected range"]);
    click_ui(world, "OK");
}
