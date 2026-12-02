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
        /// Apply a 2D sketch Points Import action from the ribbon or Open dialog.
        fn sketch_points_import_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchPointsImportAction,
        ) -> Result<bool, String> {
            Err(format!(
                "sketch points import {action:?}: expected an active sketch owner"
            ))
        }
        /// Apply a sketch block placement or definition edit action from the GUI.
        fn sketch_block_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchBlockAction,
        ) -> Result<bool, String> {
            Err(format!(
                "sketch block {action:?}: expected an active sketch owner"
            ))
        }
        /// Apply a 2D Sketch Image action from the ribbon, chooser, properties, or browser.
        fn sketch_image_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchImageAction,
        ) -> Result<bool, String> {
            Err(format!(
                "sketch image {action:?}: expected an active sketch owner"
            ))
        }
        fn sketch_acad_import_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchAcadImportAction,
        ) -> Result<bool, String> {
            Err(format!(
                "sketch acad import {action:?}: expected an active sketch owner"
            ))
        }
    };
}
macro_rules! sketch_geometry_format_owner_methods {
    () => {
        fn toggle_sketch_format_from_gui(
            &mut self,
            format: oblikovati_model::sketch::SketchCurveFormat,
        ) -> Result<bool, String> {
            self.toggle_gui_sketch_format(format)
        }
        fn apply_sketch_geometry_format_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchGeometryFormatAction,
        ) -> Result<bool, String> {
            self.apply_gui_sketch_geometry_format(action)
        }
        fn sketch_points_import_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchPointsImportAction,
        ) -> Result<bool, String> {
            self.apply_gui_sketch_points_import(action)
        }
        fn sketch_block_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchBlockAction,
        ) -> Result<bool, String> {
            self.sketch_block_command(action)
        }
        fn sketch_image_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchImageAction,
        ) -> Result<bool, String> {
            self.sketch_image_command(action)
        }
        fn sketch_acad_import_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchAcadImportAction,
        ) -> Result<bool, String> {
            DesktopOwner::sketch_acad_import_from_gui(self, action)
        }
    };
}
pub(crate) use sketch_geometry_format_owner_methods;
pub(crate) use sketch_geometry_format_work_methods;
