// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber step modules covering all 87 `solid-model/*` suites (#4305).

mod drawn_part;
mod live_extrude;
mod panel;
pub(crate) fn click_apply_in_part(world: &mut crate::world::BddWorld) {
    panel::press(world, "Apply", "button");
}
mod panel_scroll;
mod part_viewport;
pub(crate) use part_viewport::part_viewport_center;
mod preset_ops;
mod preview_view;
mod shared;
pub(crate) use shared::replace_part_field_text;
mod shared_fixtures;
mod solid_pick;
mod widget_wait;

mod dressup_group;
mod extrusion_group;
mod freeform_mesh_group;
mod patterns_work_group;
mod primitives_group;
mod surfacing_repair_group;
