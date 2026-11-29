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
        /// Show or clear an auxiliary drawing preview.
        fn auxiliary_view_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiAuxiliaryViewRequest>,
        ) -> Result<bool, String> {
            Err(format!(
                "auxiliary view preview {request:?}: expected a drawing owner"
            ))
        }
        /// Create an auxiliary drawing view from a parent view and linear edge.
        fn auxiliary_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiAuxiliaryViewRequest,
        ) -> Result<bool, String> {
            Err(format!(
                "auxiliary view {request:?}: expected a drawing owner"
            ))
        }
    };
}
macro_rules! forward_drawing_work {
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
        fn auxiliary_view_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiAuxiliaryViewRequest>,
        ) -> Result<bool, String> {
            self.$owner.auxiliary_view_preview_from_gui(request)
        }
        fn auxiliary_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiAuxiliaryViewRequest,
        ) -> Result<bool, String> {
            self.$owner.auxiliary_view_from_gui(request)
        }
    };
}
macro_rules! impl_owner_drawing_work {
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
        fn auxiliary_view_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiAuxiliaryViewRequest>,
        ) -> Result<bool, String> {
            self.set_drawing_auxiliary_preview(request)
        }
        fn auxiliary_view_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiAuxiliaryViewRequest,
        ) -> Result<bool, String> {
            self.create_drawing_auxiliary_view(request)
        }
    };
}
pub(crate) use {drawing_work_methods, forward_drawing_work, impl_owner_drawing_work};
