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
        /// Show or clear staged projected drawing view previews.
        fn projected_views_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiProjectedViewsCreateRequest>,
        ) -> Result<bool, String> {
            Err(format!(
                "projected view preview {request:?}: expected a drawing owner"
            ))
        }
        /// Create one or more staged projected drawing views from a parent view.
        fn projected_views_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiProjectedViewsCreateRequest,
        ) -> Result<bool, String> {
            Err(format!(
                "projected views {request:?}: expected a drawing owner"
            ))
        }
        /// Break or restore alignment for a projected drawing view.
        fn drawing_view_alignment_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDrawingViewAlignmentRequest,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing view alignment {request:?}: expected a drawing owner"
            ))
        }
        /// Create, preview, or edit a drawing section view.
        fn drawing_section_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSectionAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing section {action:?}: expected a drawing owner"
            ))
        }
        /// Create, edit, or delete a drawing view break.
        fn drawing_break_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingBreakAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing break {action:?}: expected a drawing owner"
            ))
        }
        /// Create, edit, or delete a drawing view Break Out.
        fn drawing_break_out_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingBreakOutAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing break out {action:?}: expected a drawing owner"
            ))
        }
        /// Create, edit, or delete a drawing view Slice.
        fn drawing_slice_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSliceAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing slice {action:?}: expected a drawing owner"
            ))
        }
        /// Create, edit, or delete a drawing Overlay view.
        fn drawing_overlay_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingOverlayAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing overlay {action:?}: expected a drawing owner"
            ))
        }
        /// Create, toggle cut lines, delete a drawing view crop, or save a view-owned sketch.
        fn drawing_crop_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingCropAction,
        ) -> Result<bool, String> {
            Err(format!("drawing crop {action:?}: expected a drawing owner"))
        }
        /// Create, edit, delete, or style drawing general dimensions.
        fn drawing_dimension_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingDimensionAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing dimension {action:?}: expected a drawing owner"
            ))
        }
        /// Create, edit, activate, navigate, copy, delete, or format drawing sheets.
        fn drawing_sheet_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSheetAction,
        ) -> Result<bool, String> {
            Err(format!(
                "drawing sheet {action:?}: expected a drawing owner"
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
        fn projected_views_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiProjectedViewsCreateRequest>,
        ) -> Result<bool, String> {
            self.$owner.projected_views_preview_from_gui(request)
        }
        fn projected_views_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiProjectedViewsCreateRequest,
        ) -> Result<bool, String> {
            self.$owner.projected_views_from_gui(request)
        }
        fn drawing_view_alignment_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDrawingViewAlignmentRequest,
        ) -> Result<bool, String> {
            self.$owner.drawing_view_alignment_from_gui(request)
        }
        fn drawing_section_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSectionAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_section_from_gui(action)
        }
        fn drawing_break_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingBreakAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_break_from_gui(action)
        }
        fn drawing_break_out_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingBreakOutAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_break_out_from_gui(action)
        }
        fn drawing_slice_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSliceAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_slice_from_gui(action)
        }
        fn drawing_overlay_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingOverlayAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_overlay_from_gui(action)
        }
        fn drawing_crop_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingCropAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_crop_from_gui(action)
        }
        fn drawing_dimension_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingDimensionAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_dimension_from_gui(action)
        }
        fn drawing_sheet_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSheetAction,
        ) -> Result<bool, String> {
            self.$owner.drawing_sheet_from_gui(action)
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
        fn projected_views_preview_from_gui(
            &mut self,
            request: Option<&oblikovati_gui::GuiProjectedViewsCreateRequest>,
        ) -> Result<bool, String> {
            self.set_drawing_projected_preview(request)
        }
        fn projected_views_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiProjectedViewsCreateRequest,
        ) -> Result<bool, String> {
            self.create_drawing_projected_views(request)
        }
        fn drawing_view_alignment_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDrawingViewAlignmentRequest,
        ) -> Result<bool, String> {
            self.set_drawing_view_alignment(request)
        }
        fn drawing_section_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSectionAction,
        ) -> Result<bool, String> {
            self.drawing_section_action(action)
        }
        fn drawing_break_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingBreakAction,
        ) -> Result<bool, String> {
            self.drawing_break_action(action)
        }
        fn drawing_break_out_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingBreakOutAction,
        ) -> Result<bool, String> {
            self.drawing_break_out_action(action)
        }
        fn drawing_slice_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSliceAction,
        ) -> Result<bool, String> {
            self.drawing_slice_action(action)
        }
        fn drawing_overlay_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingOverlayAction,
        ) -> Result<bool, String> {
            self.drawing_overlay_action(action)
        }
        fn drawing_crop_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingCropAction,
        ) -> Result<bool, String> {
            self.drawing_crop_action(action)
        }
        fn drawing_dimension_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingDimensionAction,
        ) -> Result<bool, String> {
            self.drawing_dimension_action(action)
        }
        fn drawing_sheet_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDrawingSheetAction,
        ) -> Result<bool, String> {
            self.drawing_sheet_action(action)
        }
    };
}
pub(crate) use {drawing_work_methods, forward_drawing_work, impl_owner_drawing_work};
