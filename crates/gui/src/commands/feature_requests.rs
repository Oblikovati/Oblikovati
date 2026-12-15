// SPDX-License-Identifier: GPL-2.0-only
/// One pending orthographic or isometric projected view placed alongside a parent view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiProjectedViewRequest {
    pub direction: String,
    pub center: [f64; 2],
}
/// Batch request to preview or create projected views derived from an existing parent view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiProjectedViewsCreateRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub staged: Vec<GuiProjectedViewRequest>,
}
/// Alignment action for a projected drawing view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiDrawingViewAlignmentMode {
    Break,
    Vertical,
    Horizontal,
    InPosition,
}
/// Request to break or restore alignment of an existing projected drawing view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingViewAlignmentRequest {
    pub drawing: u64,
    pub view_name: String,
    pub mode: GuiDrawingViewAlignmentMode,
    pub base_view: Option<String>,
}
/// A drawing view chosen or edited in the desktop Drawing View form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiBaseViewRequest {
    pub drawing: u64,
    pub source: u64,
    pub source_path: Option<String>,
    pub editing_view: Option<String>,
    pub name: String,
    pub orientation: String,
    pub style: String,
    pub scale: f64,
    pub scale_from_base: Option<bool>,
    pub center: [f64; 2],
    pub show_label: bool,
    pub label_text: Option<String>,
    pub projected: Vec<GuiProjectedViewRequest>,
}
/// One auxiliary drawing view derived from a parent view and a linear model edge.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAuxiliaryViewRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub name: String,
    pub edge_start: [f64; 2],
    pub edge_end: [f64; 2],
    pub edge_dir: [f64; 2],
    pub edge_midpoint: [f64; 2],
    pub center: [f64; 2],
    pub scale: f64,
    pub scale_from_base: bool,
    pub style: String,
    pub show_label: bool,
}
/// A detail drawing view derived from a fenced region of a parent view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDetailViewRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub identifier: String,
    pub scale: f64,
    pub style: String,
    pub fence_shape: crate::declarative::view_models::drawing::GuiDetailFenceShape,
    pub cutout_shape: crate::declarative::view_models::drawing::GuiDetailCutoutShape,
    pub fence_center_mm: [f64; 2],
    pub fence_extents_mm: [f64; 2],
    pub center: [f64; 2],
    pub attach_fence: bool,
    pub full_boundary: bool,
    pub connection_line: bool,
    pub scale_from_base: bool,
}
/// Updated fence and cutout properties for an existing drawing detail view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDetailPropertiesEditRequest {
    pub drawing: u64,
    pub view_name: String,
    pub fence_shape: crate::declarative::view_models::drawing::GuiDetailFenceShape,
    pub cutout_shape: crate::declarative::view_models::drawing::GuiDetailCutoutShape,
    pub attach_fence: bool,
    pub full_boundary: bool,
    pub connection_line: bool,
}
/// Transient profile preview request owned by the current document.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiExtrudePreview {
    pub generation: Option<u64>,
    pub document: u64,
    pub sketch: oblikovati_foundation::DocumentSketchId,
    pub profile: i64,
    pub additional_profiles: Vec<i64>,
    pub distance: String,
    pub second_distance: Option<String>,
    pub direction: crate::GuiExtrudeDirection,
    pub operation: Option<crate::declarative::view_models::feature::PrismBoolean>,
    pub target_body: Option<String>,
    pub reference_extent: Option<GuiExtrudeReferenceExtent>,
    pub flip_side_to_cut: bool,
    pub taper: Option<String>,
}
/// A viewport selection scoped to the current sketch and document generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiExtrudeProfilePick {
    pub request: u64,
    pub document: u64,
    pub generation: u64,
    pub sketch: oblikovati_foundation::DocumentSketchId,
}
/// One certified viewport pick result for Extrude profile selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtrudeProfileHit {
    pub pick: GuiExtrudeProfilePick,
    pub regions: Vec<i32>,
    pub toggle: bool,
}
/// Transient hover state while Extrude is accepting profile picks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtrudeProfileHover {
    pub document: u64,
    pub generation: u64,
    pub sketch: oblikovati_foundation::DocumentSketchId,
    pub pixel: [i32; 2],
    pub regions: Vec<i32>,
    pub is_loop: bool,
}
/// Independent per-direction extrusion end condition exposed in the Extrude UI (#4228).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiExtrudeEndCondition {
    Blind {
        distance: String,
    },
    ThroughAll,
    UpToNext,
    UpToSurface {
        target: String,
    },
    OffsetFromSurface {
        target: String,
        offset: String,
        reverse_offset: bool,
    },
    UpToVertex {
        point: String,
    },
    UpToBody {
        target: Option<String>,
    },
}
/// Bound a new extrusion by the target body's thickness, selected faces, or directional bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiExtrudeReferenceExtent {
    ThroughAll,
    DistanceFromPlane {
        from: String,
    },
    ToFace {
        to: String,
    },
    FromTo {
        from: String,
        to: String,
    },
    Directional {
        first: GuiExtrudeEndCondition,
        second: Option<GuiExtrudeEndCondition>,
    },
}
/// Selected opening faces and wall thickness for a Shell draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiShellFeatureRequest {
    pub document: u64,
    pub generation: u64,
    pub faces: Vec<String>,
    pub thickness: String,
}
/// One generation-scoped, exactly identified body and its ordered motion draft.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMoveBodyRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<oblikovati_foundation::DatumFeatureId>,
    pub body_key: Vec<u8>,
    pub active_entry: usize,
    pub entries_meta: Vec<crate::GuiMoveBodyEntryOverlay>,
    pub input: oblikovati_api::wire::featureargs::MoveBody,
}
/// One immutable edge selection and radius for a fillet draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFilletRequest {
    pub document: u64,
    pub generation: u64,
    pub edges: Vec<Vec<u8>>,
    pub radius: String,
}
/// A generation-scoped radius draft for an existing Fillet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFilletEditRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: oblikovati_foundation::DatumFeatureId,
    pub radius: String,
}
/// A document-scoped extrusion distance draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtrudeEditRequest {
    pub generation: Option<u64>,
    pub document: u64,
    pub feature: oblikovati_foundation::DatumFeatureId,
    pub distance: String,
    pub second_distance: Option<String>,
    pub taper: Option<String>,
}

/// Sheet-space alignment guide shown while placing an auxiliary view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiAuxiliaryGuide {
    pub edge_start: [f64; 2],
    pub edge_end: [f64; 2],
    pub anchor: [f64; 2],
    pub preview_center: [f64; 2],
}
/// Generated break boundary geometry for one break on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakBoundary {
    pub view_name: String,
    pub break_name: String,
    pub style: crate::declarative::view_models::drawing::GuiDrawingBreakStyle,
    pub orientation: crate::declarative::view_models::drawing::GuiDrawingBreakOrientation,
    pub polylines: Vec<Vec<[f64; 2]>>,
}
/// Sheet-space closed polyline describing a view's authored Break Out boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakOutBoundary {
    pub view_name: String,
    pub break_out_name: String,
    pub polyline: Vec<[f64; 2]>,
}
/// Sheet-space slice line authored on a related view for a drawing Slice operation.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSliceLine {
    pub view_name: String,
    pub slice_name: String,
    pub source_view: String,
    pub start_mm: [f64; 2],
    pub end_mm: [f64; 2],
}
/// Sheet-space closed polyline describing a view's authored crop boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingCropBoundary {
    pub view_name: String,
    pub crop_name: String,
    pub display_cut_lines: bool,
    pub polyline: Vec<[f64; 2]>,
}
/// One parameter exposed by a model referenced by a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingModelParameter {
    pub name: String,
    /// Kind label (`"Model"`, `"User"`, etc.).
    pub kind: String,
    /// Numeric value already converted into the model's preferred unit, if numeric.
    pub numeric_value: Option<f64>,
    /// Preferred display unit suffix (e.g. `"in"`, `"mm"`, `"deg"`).
    pub unit: String,
    /// Fallback formatted value when non-numeric.
    pub formatted: String,
}
/// One referenced model document available as a Source in drawing Format Text.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingModelSource {
    pub name: String,
    pub length_unit: String,
    pub parameters: Vec<GuiDrawingModelParameter>,
}
/// Sheet-space display geometry and any model-resolution failure.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiDrawingProjection {
    pub lines: Vec<GuiDrawingLine>,
    pub shaded_triangles: Vec<GuiDrawingShadedTriangle>,
    pub view_bounds_mm: std::collections::BTreeMap<String, [[f64; 2]; 2]>,
    pub break_boundaries: Vec<GuiDrawingBreakBoundary>,
    pub break_out_boundaries: Vec<GuiDrawingBreakOutBoundary>,
    pub slice_lines: Vec<GuiDrawingSliceLine>,
    pub crop_boundaries: Vec<GuiDrawingCropBoundary>,
    pub preview_bounds_mm: Option<[[f64; 2]; 2]>,
    pub staged_preview_bounds_mm: Vec<[[f64; 2]; 2]>,
    pub preview_scale: Option<f64>,
    pub auxiliary_guide: Option<GuiAuxiliaryGuide>,
    pub parts_lists: Vec<crate::declarative::view_models::drawing::GuiDrawingPartsListPresentation>,
    pub model_sources: Vec<GuiDrawingModelSource>,
    pub error: Option<String>,
}
/// One sampled edge in sheet millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingLine {
    pub points: Vec<[f64; 2]>,
    pub hidden: bool,
    pub preview: bool,
    pub view_name: Option<String>,
}
/// One projected shaded triangle in sheet millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingShadedTriangle {
    pub points: [[f64; 2]; 3],
    pub shade: f32,
    pub preview: bool,
    pub view_name: Option<String>,
}

/// Owner validation for one extrusion expression and active document.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiExtrudeDistanceValidation {
    pub generation: u64,
    pub document: u64,
    pub distance: String,
    pub second_distance: Option<String>,
    pub engineering: Option<crate::GuiParameterEngineering>,
    pub error: Option<String>,
}

/// A component selection retains the open document ID until its text is changed.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiLayoutComponent {
    Open(u64),
    Named(String),
}

/// Owner actions for choosing and confirming a populated drawing layout.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingLayoutAction {
    CaptureSources,
    Confirm {
        template: Box<crate::GuiProjectTemplate>,
        component: GuiLayoutComponent,
    },
    Acknowledge {
        suppress: bool,
    },
    Cancel,
}
