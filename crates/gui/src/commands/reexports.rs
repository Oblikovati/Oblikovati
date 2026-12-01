// SPDX-License-Identifier: GPL-2.0-only
//! Public command request and state types re-exported from `crate::commands`.
pub use super::asset_kind::GuiPartAssetKind;
pub use super::browser_choice::GuiBrowserChoice;
#[path = "drawing_break.rs"]
pub mod drawing_break;
pub use self::drawing_break::GuiDrawingBreakAction;
#[path = "drawing_break_out.rs"]
pub mod drawing_break_out;
pub use self::drawing_break_out::GuiDrawingBreakOutAction;
#[path = "drawing_slice.rs"]
pub mod drawing_slice;
pub use self::drawing_slice::GuiDrawingSliceAction;
#[path = "drawing_overlay.rs"]
pub mod drawing_overlay;
pub use self::drawing_overlay::GuiDrawingOverlayAction;
#[path = "drawing_crop.rs"]
pub mod drawing_crop;
pub use self::drawing_crop::GuiDrawingCropAction;
#[path = "drawing_dimension.rs"]
pub mod drawing_dimension;
pub use self::drawing_dimension::GuiDrawingDimensionAction;
#[path = "drawing_sheets.rs"]
pub mod drawing_sheets;
pub use self::drawing_sheets::{GuiDrawingSheetAction, GuiDrawingSheetEditRequest};
#[cfg(test)]
use super::GuiShellAction;
pub use super::drawing_section::{
    GuiDrawingSectionAction, GuiDrawingSectionPropertiesEditRequest, GuiDrawingSectionViewRequest,
};
pub use super::feature_requests::{
    GuiAuxiliaryGuide, GuiAuxiliaryViewRequest, GuiBaseViewRequest, GuiDetailPropertiesEditRequest,
    GuiDetailViewRequest, GuiDrawingBreakBoundary, GuiDrawingBreakOutBoundary,
    GuiDrawingCropBoundary, GuiDrawingLayoutAction, GuiDrawingLine, GuiDrawingModelParameter,
    GuiDrawingModelSource, GuiDrawingProjection, GuiDrawingShadedTriangle, GuiDrawingSliceLine,
    GuiDrawingViewAlignmentMode, GuiDrawingViewAlignmentRequest, GuiExtrudeDistanceValidation,
    GuiExtrudeEditRequest, GuiExtrudeEndCondition, GuiExtrudePreview, GuiExtrudeProfileHit,
    GuiExtrudeProfileHover, GuiExtrudeProfilePick, GuiExtrudeReferenceExtent, GuiFilletEditRequest,
    GuiFilletRequest, GuiLayoutComponent, GuiMoveBodyRequest, GuiProjectedViewRequest,
    GuiProjectedViewsCreateRequest, GuiShellFeatureRequest,
};
pub use super::line_style::{
    GuiSketchEntityFormatPatch, GuiSketchEntityFormatState, GuiSketchLineStyle,
};
pub use super::misc::{GuiOffsetPlaneBase, GuiOffsetPlaneValidation, GuiSelectionMode};
pub use super::parameter_mutation::GuiParameterMutation;
pub use super::presentation::{
    GuiDocumentStorage, GuiPreviewImage, GuiProject, GuiProjectAction, GuiProjectGroup,
    GuiProjectSettings,
};
pub use super::state::{GuiAuthoringContext, GuiCommandState, GuiWindowChrome};
#[cfg(test)]
#[path = "../../tests/commands/unit.rs"]
mod tests;
