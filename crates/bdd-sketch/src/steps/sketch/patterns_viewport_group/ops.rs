// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch patterns & viewport (#4306).

use crate::world::BddWorld;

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
}
