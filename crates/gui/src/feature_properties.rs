// SPDX-License-Identifier: GPL-2.0-only
//! Minimal dockable-registration macro retained for utility panels.
pub(crate) mod part_dialog_macros {
    macro_rules! impl_part_dockable {
        (@reg $ty:ty, $title:expr, $field:ident) => {
            impl $ty {
                pub(crate) fn register_dockable(
                    &self,
                    registry: &mut crate::dockable_lifecycle::DockRegistry,
                ) -> Result<(), String> {
                    registry.register::<Self>($title, &self.$field)
                }
            }
        };
        ($ty:ty, $title:expr) => {
            crate::feature_properties::part_dialog_macros::impl_part_dockable!(@reg $ty, $title, dock);
        };
        ($ty:ty, $title:expr, open_field: $field:ident) => {
            crate::feature_properties::part_dialog_macros::impl_part_dockable!(@reg $ty, $title, $field);
            impl $ty {
                pub(crate) fn set_open(&mut self, open: bool) {
                    self.$field.set_open(open);
                }
                pub(crate) fn is_open(&self) -> bool {
                    self.$field.is_open()
                }
                pub(crate) fn open(&mut self) {
                    self.$field.set_open(true);
                }
            }
        };
    }
    pub(crate) use impl_part_dockable;
}
