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

macro_rules! impl_table_subdialog {
    ($ty:ty, $window:expr) => {
        impl $ty {
            pub(crate) fn register_dockable(
                &self,
                registry: &mut crate::dockable_lifecycle::DockRegistry,
            ) -> Result<(), String> {
                registry.register::<Self>($window, &self.dock_state)
            }
            pub(crate) fn is_open(&self) -> bool {
                self.open
            }
            pub(crate) fn close(&mut self) {
                self.open = false;
            }
            pub(crate) fn sync_before_docking(&mut self) {
                self.dock_state.set_open(self.open);
            }
        }
    };
}
pub(super) use impl_table_subdialog;
