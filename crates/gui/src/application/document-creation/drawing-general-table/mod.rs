// SPDX-License-Identifier: GPL-2.0-only
//! Drawing General Table tool, creation/source dialogs, Table editor, layout/column/sort/export dialogs, and overlay.
pub(crate) mod column_dialogs;
pub(crate) mod create_dialog;
pub(crate) mod editor_dialog;
pub(crate) mod layout_dialog;
pub(crate) mod overlay;
pub(crate) mod sort_and_export_dialogs;
pub(crate) mod tool;

pub(crate) use overlay::{draw_overlay, handle_sheet_input};
pub(crate) use tool::GeneralTableTool;
