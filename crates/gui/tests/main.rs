// SPDX-License-Identifier: GPL-2.0-only
#[allow(dead_code, unsafe_code)]
#[path = "../../../test-utilities/rust/drawn_text.rs"]
mod drawn_text;
#[allow(dead_code)]
#[path = "support/view_tab.rs"]
mod view_tab;

mod constraint_hover;
mod context_lease_guard;
mod context_ownership;
mod dimension_layout_performance;
mod dock_idle;
mod dock_workspace_switch;
mod dockable_window_guard;
mod engine;
mod file_dialog;
mod ribbon_click;
mod sketch_context_dismiss;
mod theme_editor;
mod theme_selection;
mod window_chrome;
