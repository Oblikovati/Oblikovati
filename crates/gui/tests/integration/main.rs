// SPDX-License-Identifier: GPL-2.0-only
#[allow(dead_code, unsafe_code)]
#[path = "support/drawn_text.rs"]
mod drawn_text;
#[allow(dead_code, unsafe_code)]
#[path = "support/drawn_windows.rs"]
mod drawn_windows;
#[allow(dead_code, unsafe_code)]
#[path = "support/quick_access_icons.rs"]
mod quick_access_icons;
#[allow(dead_code)]
#[path = "support/view_tab.rs"]
mod view_tab;

mod context_lease_guard;
mod context_ownership;
mod dimension_layout_performance;
mod dock_idle;
mod dock_workspace_switch;
mod dockable_window_guard;
mod engine;
mod file_dialog;
mod parameter_shortcuts;
mod ribbon_click;
mod sketch_marks;
mod subdiv_check;
mod theme_editor;
mod theme_selection;
mod window_chrome;
