// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber step modules covering all 87 `solid-model/*` suites (#4305).

pub use crate::steps::part::part_viewport::part_viewport_center;
pub use crate::steps::part::shared::replace_part_field_text;

pub mod panel;
pub mod panel_scroll;
pub mod part_viewport;
pub mod shared;
pub mod shared_fixtures;

pub fn click_apply_in_part(world: &mut crate::world::BddWorld) {
    panel::press(world, "Apply", "button");
}
