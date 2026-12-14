// SPDX-License-Identifier: GPL-2.0-only
//! Owned drawing recipes; geometry projection and referenced-document resolution are injected by the host.
mod annotation;
mod annotation_ext;
pub use annotation_ext::{DrawingMarkupAnnotation, DrawingMarkupKind};
mod arrowhead;
mod border;
mod break_out;
mod break_view;
mod centerlines;
mod crop_view;
pub use border::border_zone_label;
pub use break_out::{
    DEFAULT_BREAK_OUT_DEPTH_MM, DrawingBreakOutDepthMode, DrawingBreakOutEdit, DrawingBreakOutSpec,
    next_break_out_name,
};
pub use break_view::{
    DEFAULT_BREAK_DISPLAY, DEFAULT_BREAK_GAP_MM, DEFAULT_BREAK_SYMBOLS, DrawingBreakEdit,
    DrawingBreakOrientation, DrawingBreakSpec, DrawingBreakStyle, next_break_name,
};
pub use centerlines::{CENTERLINE_OVERSHOOT_MM, DrawingCenterlines, drawing_view_bounds};
pub use crop_view::{
    DEFAULT_CROP_NAME, DrawingCropBoundary, DrawingCropSpec, DrawingViewSketchEntity,
    DrawingViewSketchSpec, next_view_sketch_name,
};
mod datum_feature;
pub use datum_feature::DrawingDatumFeaturePresentation;
mod detail;
pub use detail::{
    DetailCutoutShape, DetailFenceShape, DrawingDetailPropertiesEdit, DrawingDetailSpec,
    next_detail_identifier,
};
mod dimension;
mod dimension_ops;
mod dimension_style;
#[cfg(test)]
mod dimension_tests;
mod dimension_tolerance;
mod general_table;
mod general_table_csv;
mod general_table_layout;
mod general_table_types;
mod leader_text;
mod ordinate_dimension;
mod text_note;
pub use dimension::{
    DrawingArrowheadStyle, DrawingDimensionDefinition, DrawingDimensionKind,
    DrawingInspectionShape, DrawingTextAlignment, DrawingToleranceMethod,
    FormattedDrawingDimension, iso_hole_fit_deviations_mm,
};
pub use dimension_style::{DrawingDimensionStyle, DrawingLinearUnit};
pub use general_table::{
    DrawingGeneralTableDefinition, TableAutoWrapMode, TableColumnDefinition, TableColumnUnitFormat,
    TableDataSource, TableDecimalMarker, TableDirection, TableHeadingPlacement, TableJustification,
    TableLengthUnit, TableNumberFormat, TableRowDefinition, TableSortKey, TableUnitType,
    TableWrapDirection,
};
pub use general_table_csv::parse_csv_rows;
pub use general_table_layout::{GeneralTableLayout, GeneralTableSectionLayout};
pub use leader_text::{DrawingLeaderTextDefinition, DrawingLeaderUnitAttributes};
pub use ordinate_dimension::{
    DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin, DrawingOrdinateSetOptions,
};
pub use text_note::{
    DrawingTextNoteDefinition, DrawingTextStyleRun, apply_style_to_char_range,
    resolve_sheet_tokens, sync_runs_with_text,
};
mod section;
pub use section::{
    DEFAULT_SECTION_DEPTH_MM, DrawingSectionPropertiesEdit, DrawingSectionSpec,
    SectionArrowheadStyle, SectionCutEdges, SectionDepthMode, SectionMethod,
    next_section_identifier, section_frame_from_cutting_line,
};
mod document;
mod document_trait;
mod format;
pub use format::DrawingTitleProperty;
mod error;
mod feature_control_frame;
mod note;
mod overlay_view;
pub use overlay_view::{
    DEFAULT_OVERLAY_DESIGN_VIEW, DEFAULT_OVERLAY_LABEL_FORMAT, DEFAULT_OVERLAY_MODEL_STATE,
    DrawingOverlayEdit, DrawingOverlayLayer, DrawingOverlaySpec, next_overlay_name,
};
mod parts_list;
mod projected_direction;
mod recipe;
mod revision;
mod revision_cloud;
mod sheet;
mod sheet_format;
pub use sheet_format::DrawingSheetFormat;
mod sheet_ops;
pub use sheet_ops::DrawingSheetEdit;
mod sheet_sketch;
pub use sheet_sketch::{DrawingSheetSketch, DrawingSheetSketchEntity};
mod slice_view;
pub use slice_view::{
    DrawingSliceEdit, DrawingSliceSpec, are_related_views, extract_slice_line, next_slice_name,
};
mod spelling;
mod standard;
mod surface_texture;
mod symbols;
mod table;
pub use standard::{DRAWING_STANDARD_PRESETS, DrawingStandardPreset};
#[cfg(test)]
mod annotations_tests;
#[cfg(test)]
mod sheets_views_tests;
#[cfg(test)]
mod tables_tests;
mod validation;
mod view;
mod view_api_ops;
pub use annotation::DrawingAnnotationDefinition;
pub use document::DrawingDocument;
pub use error::DrawingError;
pub use feature_control_frame::parse_geometric_characteristic;
pub use note::DrawingNotePresentation;
pub use parts_list::{DrawingPartsListPresentation, DrawingPartsListRow, DrawingPartsListSource};
pub use recipe::{DrawingRecipe, DrawingSheetRecipe};
pub use revision::{DrawingRevisionRow, DrawingRevisionTagPresentation};
pub use revision_cloud::DrawingRevisionCloudPresentation;
pub use surface_texture::{DrawingSurfaceTexturePresentation, parse_material_removal};
pub use table::{DrawingTableLabel, DrawingTableLine, DrawingTablePresentation};
pub use view::{
    AuxiliaryProjectionFrame, DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingViewLabelEdit,
    ProjectedDirection, auxiliary_frame_from_parent_edge, format_scale, projected_orientation,
};
