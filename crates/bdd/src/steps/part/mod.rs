// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber step modules covering all 87 `solid-model/*` suites (#4305).

pub(crate) mod helpers;
mod live_extrude;
mod shared;

mod dressup_group;
mod extrusion_group;
mod freeform_mesh_group;
mod patterns_work_group;
mod primitives_group;
mod surfacing_repair_group;
