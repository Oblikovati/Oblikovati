// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Advanced Surfacing Cucumber step modules covering all 18 `advanced_surfacing*` suites (#4304).

mod accept_buttons;
pub(crate) mod assertions;
mod audit;
pub(crate) mod canvas_marks;
mod captured_buttons;
mod captured_number;
mod captured_options;
mod captured_panel;
mod captured_slider;
mod captured_switch;
mod captured_toolbox;
mod domain_checks;
mod drawn_marks;
mod edit_panel;
mod geometry_probe;
mod joints;
mod label_drag;
mod layer_rows;
mod locator_text;
mod section_view;
mod selection_sets;
pub(crate) mod shared;
mod shared_steps;

mod core_surfacing;
mod curves;
mod curves_ext;
mod eval;
mod eval_ext1;
mod eval_ext2;
pub(crate) mod menu_studio1;
mod menu_studio2;
mod menu_ws1;
mod menu_ws2;
mod nav_pick;
mod ops;
mod primary;
mod studio;
mod studio_locators;
mod subd_mesh_ext;
mod surfaces_ext;
mod tool_picks;
mod tool_windows;
mod transform;
mod tree_rows;
mod visible_region;
