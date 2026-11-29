// SPDX-License-Identifier: GPL-2.0-only
macro_rules! drawing_work_methods {
    () => {
        /// Drive a populated drawing request; example: `work.drawing_layout_from_gui(&request)?`.
        fn drawing_layout_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDrawingLayoutAction,
        ) -> Result<bool, String> {
            Err(format!(
                "Drawing layout {request:?}: expected a desktop document owner"
            ))
        }
        /// Show or clear a drawing preview; example: `work.base_view_preview_from_gui(None)?`.
        fn base_view_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiBaseViewRequest>,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing view preview {request:?}: expected a drawing owner"
            ))
        }
        /// Create a drawing view through the public drawing commands; example: `work.base_view_from_gui(&request)?`.
        fn base_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiBaseViewRequest,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing view {request:?}: expected a drawing owner"
            ))
        }
        /// Create a drawing detail view; example: `work.detail_view_from_gui(&request)?`.
        fn detail_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDetailViewRequest,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing detail view {request:?}: expected a drawing owner"
            ))
        }
        /// Edit fence/cutout properties of an existing drawing detail view.
        fn edit_detail_properties_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDetailPropertiesEditRequest,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing detail properties {request:?}: expected a drawing owner"
            ))
        }
    };
}
macro_rules! owner_drawing_work_methods {
    () => {
        fn base_view_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiBaseViewRequest>,
        ) -> Result<bool, String> {
            self.set_drawing_view_preview(request)
        }
        fn base_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiBaseViewRequest,
        ) -> Result<bool, String> {
            self.create_drawing_base_view(request)
        }
        fn detail_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDetailViewRequest,
        ) -> Result<bool, String> {
            self.create_drawing_detail_view(request)
        }
        fn edit_detail_properties_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDetailPropertiesEditRequest,
        ) -> Result<bool, String> {
            self.edit_drawing_detail_properties(request)
        }
    };
}
macro_rules! forward_drawing_work_methods {
    ($owner:ident) => {
        fn base_view_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiBaseViewRequest>,
        ) -> Result<bool, String> {
            self.$owner.base_view_preview_from_gui(request)
        }
        fn base_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiBaseViewRequest,
        ) -> Result<bool, String> {
            self.$owner.base_view_from_gui(request)
        }
        fn detail_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDetailViewRequest,
        ) -> Result<bool, String> {
            self.$owner.detail_view_from_gui(request)
        }
        fn edit_detail_properties_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDetailPropertiesEditRequest,
        ) -> Result<bool, String> {
            self.$owner.edit_detail_properties_from_gui(request)
        }
    };
}
pub(crate) use {drawing_work_methods, forward_drawing_work_methods, owner_drawing_work_methods};
