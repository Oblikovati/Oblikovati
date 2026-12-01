// SPDX-License-Identifier: GPL-2.0-only
//! Desktop geometry-format actions for an active 2D sketch.
macro_rules! sketch_geometry_format_work_methods {
    () => {
        /// Apply a sketch Geometry Format action from the ribbon or dialogs.
        /// Example: `work.apply_sketch_geometry_format_from_gui(&action)?`.
        fn apply_sketch_geometry_format_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchGeometryFormatAction,
        ) -> Result<bool, String> {
            Err(format!(
                "sketch geometry format {action:?}: expected an active sketch owner"
            ))
        }
    };
}
macro_rules! sketch_geometry_format_owner_methods {
    () => {
        fn apply_sketch_geometry_format_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchGeometryFormatAction,
        ) -> Result<bool, String> {
            self.apply_gui_sketch_geometry_format(action)
        }
    };
}
pub(crate) use sketch_geometry_format_owner_methods;
pub(crate) use sketch_geometry_format_work_methods;
