// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber step modules covering all 87 `solid-model/*` suites (#4305).

mod live_extrude;
mod part_viewport;
pub(crate) use part_viewport::click_part_viewport_center;
mod shared;
mod shared_fixtures;
mod widget_wait;

mod dressup_group;
mod extrusion_group;
mod freeform_mesh_group;
mod patterns_work_group;
mod primitives_group;
mod surfacing_repair_group;
