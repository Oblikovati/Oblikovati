// SPDX-License-Identifier: GPL-2.0-only
//! The parts of these steps that other areas also use.

pub use crate::steps::shell::live_shell::{
    active_document_type, capture_and_verify_vulkan_frame, open_document_wire,
    open_pinned_in_live_window, write_scenario_final_capture,
};
pub use crate::steps::shell::ribbon_panels::drive::click_free_space;

pub mod appearance;
pub mod browser_tree;
pub mod live_controls;
pub mod live_shell;
pub mod preset_list;
pub mod ribbon_panels;
pub mod shared;
pub mod verify;
pub mod workspace_viewport_group;
