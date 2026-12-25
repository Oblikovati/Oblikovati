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
pub use break_out::{DrawingBreakOutDepthMode, DrawingBreakOutSpec, next_break_out_name};
pub use break_view::{
    DEFAULT_BREAK_DISPLAY, DEFAULT_BREAK_GAP_MM, DEFAULT_BREAK_SYMBOLS, DrawingBreakOrientation,
    DrawingBreakSpec, DrawingBreakStyle, next_break_name,
};
pub use centerlines::{DrawingCenterlines, drawing_view_bounds};
pub use crop_view::{
    DEFAULT_CROP_NAME, DrawingCropBoundary, DrawingCropSpec, DrawingViewSketchEntity,
    DrawingViewSketchSpec,
};
mod datum_feature;
mod detail;
mod view_items;
pub use detail::{
    DetailCutoutShape, DetailFenceShape, DrawingDetailPropertiesEdit, DrawingDetailSpec,
    next_detail_identifier,
};
pub(crate) use view_items::items_of;
mod dimension;
mod dimension_anchor;
mod dimension_display;
mod dimension_leader;
mod dimension_ops;
mod dimension_style;
#[cfg(test)]
mod dimension_tests;
mod dimension_tolerance;
mod general_table;
mod general_table_csv;
mod general_table_types;
mod iso_fits;
#[cfg(test)]
mod iso_fits_tests;
mod leader_text;
mod ordinate_dimension;
mod text_note;
mod unit_attributes;
pub(crate) use dimension::FormattedDrawingDimension;
pub use dimension::{
    DrawingArrowheadStyle, DrawingDimensionDefinition, DrawingDimensionKind,
    DrawingInspectionShape, DrawingTextAlignment, DrawingToleranceMethod,
};
pub use dimension_anchor::{DrawingEdgeAnchor, DrawingEdgeSpot};
pub use dimension_style::{DrawingDimensionStyle, DrawingLinearUnit};
#[cfg(test)]
mod dimension_unit_tests;
pub use general_table::{
    DrawingGeneralTableDefinition, TableAutoWrapMode, TableColumnDefinition, TableDirection,
    TableHeadingPlacement, TableJustification, TableRowDefinition, TableWrapDirection,
};
pub(crate) use general_table_csv::TableFirstRow;
#[cfg(test)]
pub(crate) use general_table_types::TableNumberFormat;
pub(crate) use general_table_types::{
    TableColumnUnitFormat, TableDecimalMarker, TableLengthUnit, TableUnitType,
};
pub use leader_text::DrawingLeaderTextDefinition;
pub use ordinate_dimension::{
    DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin, DrawingOrdinateSetOptions,
};
pub(crate) use text_note::sync_runs_with_text;
pub use text_note::{DrawingTextNoteDefinition, DrawingTextStyleRun};
pub use unit_attributes::DrawingLeaderUnitAttributes;
pub(crate) use unit_attributes::{COMMA, DISPLAY_STYLES};
mod cutting_line;
mod detail_fence;
mod section;
mod section_legs;
#[cfg(test)]
mod section_legs_tests;
pub(crate) use cutting_line::ARROW_MM;
pub use section::{
    DEFAULT_SECTION_DEPTH_MM, DrawingSectionPropertiesEdit, DrawingSectionSpec,
    SectionArrowheadStyle, SectionCutEdges, SectionDepthMode, SectionMethod,
    next_section_identifier,
};
pub(crate) use section_legs::{HALF_SECTION, SectionLeg, stepped_line};
mod document;
mod document_trait;
mod format;
pub use format::DrawingTitleProperty;
mod error;
mod feature_control_frame;
mod note;
mod overlay_view;
pub(crate) use iso_fits::{HOLE_FITS, SHAFT_FITS, hole_deviations_mm};
pub use overlay_view::{DEFAULT_OVERLAY_LABEL_FORMAT, DrawingOverlayLayer, DrawingOverlaySpec};
mod parts_list;
pub use parts_list::DrawingPartsListRow;
mod projected_direction;
mod recipe;
mod revision;
mod revision_cloud;
mod sheet;
mod sheet_format;
pub use sheet_format::DrawingSheetFormat;
mod sheet_ops;
pub(crate) use sheet_ops::DrawingSheetEdit;
mod sheet_sketch;
pub use sheet_sketch::{DrawingSheetSketch, DrawingSheetSketchEntity};
mod slice_view;
pub use slice_view::{DrawingSliceSpec, are_related_views, next_slice_name};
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
mod view_label;
mod view_links;
mod view_placement;
pub use annotation::DrawingAnnotationDefinition;
pub use document::DrawingDocument;
pub use error::DrawingError;
pub use feature_control_frame::parse_geometric_characteristic;
pub use recipe::{DrawingRecipe, DrawingSheetRecipe};
pub use revision::DrawingRevisionRow;
pub use surface_texture::parse_material_removal;
pub use table::{DrawingTableLine, DrawingTablePresentation};
pub(crate) use view::auxiliary_frame_from_parent_edge;
pub use view::{
    AuxiliaryProjectionFrame, DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingViewLabelEdit,
    ProjectedDirection, format_scale, projected_orientation,
};
pub(crate) use view_links::BaseLinks;
pub(crate) use view_placement::side_of_viewer;
