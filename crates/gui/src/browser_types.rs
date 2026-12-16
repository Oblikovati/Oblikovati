// SPDX-License-Identifier: GPL-2.0-only
//! Browser snapshots and their identity validation.
use oblikovati_foundation::{DatumFeatureId as FeatureId, DocumentSketchId};

#[path = "browser_types_validate.rs"]
mod validate;

/// The browser tree a document kind shows; each kind names its own branches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiBrowserKind {
    #[default]
    Part,
    SheetMetal,
    Assembly,
    Drawing,
    Presentation,
}
/// Immutable document structure; only the desktop owner can activate an edit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiModelBrowser {
    pub name: String,
    pub kind: GuiBrowserKind,
    /// Persistent document identity used to emit document-qualified datum references (#3983).
    pub document_guid: Option<oblikovati_foundation::DocumentGuid>,
    pub has_origin: bool,
    /// Part members owned by the document, including its active member.
    pub model_states: Option<crate::declarative::view_models::part_views::GuiModelStateMembers>,
    /// Persisted part views, including the active row and stored display settings.
    pub part_design_views: Option<crate::declarative::view_models::part_views::GuiPartDesignViews>,
    pub sketches: Vec<GuiBrowserSketch>,
    /// Definitions and their placed instances, in authored order.
    pub block_definitions: Vec<String>,
    /// Effective Geometry Properties style for each block definition by name.
    pub block_definition_styles: std::collections::BTreeMap<String, crate::GuiSketchLineStyle>,
    pub block_instances: Vec<GuiBrowserBlockInstance>,
    /// Rectangular patterns owned by each sketch.
    pub rectangular_patterns: Vec<GuiBrowserRectangularPattern>,
    /// Circular patterns owned by each sketch.
    pub circular_patterns: Vec<GuiBrowserCircularPattern>,
    /// Curves on face owned by each 3D sketch.
    pub curves_on_face: Vec<GuiBrowserCurveOnFace>,
    /// Projected curves owned by each 3D sketch.
    pub projected_curves: Vec<GuiBrowserProjectedCurve>,
    /// Associative 2D-to-3D projection children owned by each 3D sketch.
    pub projected_2d_sketches: Vec<GuiBrowserProjected2dSketch>,
    /// Silhouette curves owned by each 3D sketch.
    pub silhouette_curves: Vec<GuiBrowserSilhouetteCurve>,
    /// 2D equation curves owned by each planar sketch.
    pub equation_curves: Vec<GuiBrowserEquationCurve>,
    pub features: Vec<GuiBrowserFeature>,
    /// Authored datum features currently marked hidden in the model.
    pub hidden_datums: std::collections::BTreeSet<FeatureId>,
    /// Sketches whose single-body target lies on the +normal side (Cut stays Positive).
    pub sketch_cut_positive: Vec<DocumentSketchId>,
    /// Display layers / collections shown in the Model Browser Collections / Layers branch (#4260).
    pub layers: Vec<GuiBrowserLayer>,
    /// Named imported mesh entries listed under the 3rd Party browser folder.
    pub third_party_entries: Vec<String>,
    /// Editable extrusion distance sources, indexed by their current feature identities.
    pub extrusion_edits: std::collections::BTreeMap<FeatureId, GuiExtrudeEditSeed>,
    /// Authored radius expressions for editable Fillet features.
    pub fillet_edits: std::collections::BTreeMap<FeatureId, GuiFilletEditSeed>,
    /// Authored distance expressions for editable Chamfer features.
    pub chamfer_edits: std::collections::BTreeMap<FeatureId, GuiFilletEditSeed>,
    /// Placed components in assembly order, including their reference status.
    pub occurrences: Vec<GuiBrowserOccurrence>,
    /// Top-level assembly relationships listed under the Relationships folder.
    pub assembly_relationships: Vec<String>,
    /// The selected occurrence path, scoped to the current document generations.
    pub selected_occurrence: Option<GuiOccurrencePath>,
    /// The browser-focused occurrence path, retained when empty viewport space clears shading.
    pub focused_occurrence: Option<GuiOccurrencePath>,
    /// Active assembly viewport Select Other candidate list, when overlapping occurrences were picked.
    pub assembly_select_other: Option<GuiAssemblySelectOther>,
    /// Active part viewport Precision Selection ("Select Other") list when overlapping entities were hit.
    pub part_select_other: Option<GuiPartSelectOther>,
    pub selected_sketches: Vec<DocumentSketchId>,
    /// The feature row a press chose, when exactly one is selected.
    pub selected_feature: Option<FeatureId>,
    /// All feature rows chosen in the browser (single or multi-selection).
    pub selected_features: Vec<FeatureId>,
    /// The body row a press chose, by the feature that made it.
    pub selected_body: Option<FeatureId>,
    /// The document's own row is chosen.
    pub root_selected: bool,
    /// Where the document is saved, for the commands on its own row.
    pub path: Option<String>,
    /// The part's solids, each made by a feature of the program.
    pub bodies: Vec<GuiBrowserBody>,
    /// The part's named open shells, in their browser order.
    pub surface_bodies: Vec<GuiBrowserBody>,
    /// The part's 0-face 3D curve / wire bodies (e.g. `Curve3D`), in their browser order.
    pub curve_bodies: Vec<GuiBrowserBody>,
    pub appearances: Vec<crate::GuiAppearanceChoice>,
    /// Available part materials and the assigned part asset identities.
    pub materials: Vec<GuiMaterialChoice>,
    pub part_material: Option<String>,
    pub part_appearance: Option<String>,
    /// Appearance implied by the assigned part material.
    pub part_material_appearance: Option<String>,
}
/// Current authored inputs for a supported extrusion distance draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtrudeEditSeed {
    pub sketch: DocumentSketchId,
    pub profile_count: usize,
    pub distance: String,
    pub second_distance: Option<String>,
    pub direction: crate::GuiExtrudeDirection,
    pub taper: Option<String>,
}
/// Authored radius and document generation for a Fillet edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFilletEditSeed {
    pub generation: u64,
    pub radius: String,
    pub edge_count: usize,
}
/// A material available to a selector.
pub type GuiMaterialChoice = crate::GuiAssetChoice;
/// A generation-scoped route through assembly owners and occurrence ordinals.
pub type GuiOccurrencePath = Vec<(u64, u64, usize)>;
/// A placed assembly component and the occurrences under its referenced assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserOccurrence {
    pub path: GuiOccurrencePath,
    pub name: String,
    pub component: String,
    pub suppressed: bool,
    pub hidden: bool,
    pub disabled: bool,
    pub grounded: bool,
    pub virtual_: bool,
    pub bom_default: String,
    pub bom_override: String,
    pub deferred: bool,
    pub error: Option<String>,
    pub relationships: Vec<String>,
    pub children: Vec<GuiBrowserOccurrence>,
}
/// Pattern identity, authored settings and spacing source text for the browser editor.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserRectangularPattern {
    pub sketch: DocumentSketchId,
    pub ordinal: usize,
    pub pattern: crate::declarative::view_models::sketch::GuiSketchRectangularPattern,
    pub spacing: Result<[String; 2], String>,
}
/// Circular sketch pattern identity and browser ordinal.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserCircularPattern {
    pub sketch: DocumentSketchId,
    pub ordinal: usize,
    pub pattern: crate::declarative::view_models::sketch::GuiSketchCircularPattern,
}
/// A placed block's document identity and browser caption.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserBlockInstance {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub definition: String,
    pub ordinal: u64,
    pub style: crate::GuiSketchLineStyle,
}
/// One 3D Sketch Curve On Face entry listed under its owning 3D sketch in the model browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserCurveOnFace {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub ordinal: u64,
    pub closed: bool,
    pub link_broken: bool,
}
/// One 3D Sketch Project to Surface entry listed under its owning 3D sketch in the model browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserProjectedCurve {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub ordinal: u64,
}
/// One associative 2D-to-3D projection child listed under its owning 3D sketch (e.g. `Project from Sketch3`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserProjected2dSketch {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub label: String,
    pub selected: bool,
}
/// One associative 3D Silhouette Curve entry listed under a 3D sketch in the model browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserSilhouetteCurve {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub ordinal: u64,
}
/// One 2D sketch Equation Curve child row in the Model browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiBrowserEquationCurve {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub ordinal: u64,
}
/// Stable sketch identity paired with its current canonical API inspection or local decline.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserSketch {
    pub id: DocumentSketchId,
    pub inspection: Result<oblikovati_api::wire::SketchInfo, String>,
    pub name: String,
    pub visible: bool,
    pub consumed_by: Option<FeatureId>,
    pub line_style: crate::GuiSketchLineStyle,
    /// Its dimensions show while the sketch does.
    pub dimensions_shown: bool,
}
/// One solid in the part, named as the document names it; example: `Solid1` from `Extrude1`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserBody {
    pub name: String,
    pub feature: FeatureId,
    /// The body's stable reference, for what the owner changes on it.
    pub key: String,
    /// Where the part's API counts it.
    pub index: i64,
    pub visible: bool,
    /// The number of exact faces in this body.
    pub faces: usize,
    /// Its own appearance's id; empty when it looks as the part does.
    pub appearance: String,
    pub physical: Option<crate::GuiBodyPhysical>,
}
/// One authored feature in model program order, with its actual suppression state.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserFeature {
    pub id: FeatureId,
    pub name: String,
    pub suppressed: bool,
    /// What Show Extended Names adds to the row: its operation and depth.
    pub extended: Option<String>,
    /// What the Find dialog calls this kind of feature; example: `Extrusion`.
    pub kind: &'static str,
    /// Optional runtime performance summary line shown in the feature tree tooltip.
    pub perf_summary: Option<String>,
}
/// One Display Layer / Collection entry rendered under `Collections / Layers` in the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserLayer {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    pub pick_state_label: String,
    pub is_reference: bool,
    pub is_locked: bool,
    pub active: bool,
    pub member_count: usize,
}

/// Active assembly viewport Select Other candidate state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblySelectOther {
    /// Overlapping occurrence candidates in pick order (`(display_name, path)`).
    pub candidates: Vec<(String, GuiOccurrencePath)>,
    /// Index of the currently active candidate in `candidates`.
    pub active_index: usize,
    /// Whether the floating Select Other candidate control is visible.
    pub control_open: bool,
    /// Whether the dropdown candidate list is expanded.
    pub list_open: bool,
}

/// Active part viewport Precision Selection ("Select Other") candidate state (#4364).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPartSelectOther {
    /// Human-readable labels for every overlapping entity hit at the last viewport pick.
    pub candidates: Vec<String>,
    /// Index of the currently highlighted candidate in `candidates`.
    pub active_index: usize,
}
