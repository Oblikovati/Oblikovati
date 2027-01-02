// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber step modules covering all `application/*` suites (#4307).

mod gestures;
pub(crate) mod live_controls;
pub(crate) mod live_shell;
pub(crate) mod live_window;
pub(super) mod shared;
pub(super) mod verify;
pub(super) mod view_pictures;

pub use live_shell::{
    active_document_type, capture_and_verify_vulkan_frame, open_document_wire,
    open_pinned_in_live_window,
};
pub(crate) use ribbon_panels::click_free_space;

pub(crate) mod appearance;
pub(super) mod browser_tree;
mod documents_file_group;
mod model_browser_group;
mod parameters_window;
mod ribbon_assets_props_group;
mod ribbon_custom_group;
mod ribbon_layout_section_group;
mod ribbon_panels;
mod sketch_text;
mod tabs_docking_frame_group;
mod window_frame;
pub(crate) mod workspace_viewport_group;
