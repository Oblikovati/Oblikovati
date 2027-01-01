// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber step modules covering all 94 `sketch/*` suites (#4306).

pub(crate) mod assertions;
mod constraint_settings;
mod grid_view;
mod hud_settings;
mod image_view;
mod live_dof;
mod measure_tool;
mod model_checks;
mod options_page;
mod panel_checks;
mod pick;
mod relation_checks;
mod saved_ellipse;
mod shared;
mod shared_asserts;
mod shared_keys;
mod sheet_metal_tool;
mod trace;
mod view_colors;
mod widget_state;

pub(crate) use format_text_group::curve_format;

mod blocks_proj_group;
mod constraints_group;
mod dimensions_group;
mod format_text_group;
mod patterns_viewport_group;
mod primitives_group;
mod slots_modify_group;
mod splines_ellipse_group;
mod transforms_group;
