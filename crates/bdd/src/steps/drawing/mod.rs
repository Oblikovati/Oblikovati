// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Drawing Cucumber step modules covering all 20 `features/drawing/*` suites (#4301).

pub(crate) mod canvas_coords;
pub(crate) mod drawn_text;
pub(crate) mod frame_probe;
pub(crate) mod helpers;
pub(crate) mod panel_fields;
pub(crate) mod state_polling;
pub(crate) mod text_ui;
pub(crate) mod view_sketch_ui;
pub(crate) mod view_ui;
pub(crate) mod view_wire;

mod auxiliary_view;
mod base_view;
mod baseline_dimension;
mod baseline_dimension_set;
mod baseline_ui;
mod break_out;
mod break_view;
mod crop_view;
mod detail_view;
mod drawing_view_shared;
mod general_dimension;
mod general_table;
mod leader_text;
mod ordinate_dimension;
mod ordinate_dimension_set;
mod overlay_view;
mod projected_view;
mod section_view;
mod shared_ui;
mod sheets;
mod slice_view;
mod text_note;

#[cfg(test)]
mod drawing_helpers_tests;
