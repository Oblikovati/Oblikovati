// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Drawing Text Note tool, Format Text editor, context menus, and sheet overlay.
pub(crate) mod format_text_dialog;
mod menus;
mod overlay;
mod property_catalog;
pub(crate) mod tool;

pub(crate) use overlay::{draw_overlay, handle_sheet_input};
pub(crate) use tool::TextNoteTool;
