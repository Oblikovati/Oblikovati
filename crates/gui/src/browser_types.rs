// SPDX-License-Identifier: GPL-2.0-only
//! Browser snapshots and their identity validation.

pub use crate::declarative::browser_relationship_types::*;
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
/// One assembly around a component that is edited in place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiEditedLevel {
    pub assembly: String,
    pub components: Vec<String>,
    /// The position of the edited component in `components`.
    pub edited: usize,
}
/// The direct inputs and the direct dependents of the selected features.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRelatedFeatures {
    pub inputs: Vec<FeatureId>,
    pub dependents: Vec<FeatureId>,
}
/// Immutable document structure; only the desktop owner can activate an edit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiModelBrowser {
    pub name: String,
    /// The assemblies around the document, from the top one, during an edit in place.
    pub edited_in: Vec<GuiEditedLevel>,
    pub kind: GuiBrowserKind,
    /// Persistent document identity used to emit document-qualified datum references (#3983).
    pub document_guid: Option<oblikovati_foundation::DocumentGuid>,
    pub has_origin: bool,
    /// The rows below Origin that the owner selected, by their number in the branch.
    pub selected_origin_rows: Vec<usize>,
    /// Part members owned by the document, including its active member.
    pub model_states: Option<crate::declarative::view_models::part_views::GuiModelStateMembers>,
    /// Persisted part views, including the active row and stored display settings.
    pub part_design_views: Option<crate::declarative::view_models::part_views::GuiPartDesignViews>,
    /// The members of the iPart table: identity, name, and whether the member is active.
    pub ipart_members: Vec<(u64, String, bool)>,
    pub sketches: Vec<GuiBrowserSketch>,
    /// Definitions and their placed instances, in authored order.
    pub block_definitions: Vec<String>,
    /// Effective Geometry Properties style for each block definition by name.
    pub block_definition_styles: std::collections::BTreeMap<String, crate::GuiSketchLineStyle>,
    /// Definitions without a color of their own whose instances have one: their properties vary.
    pub mixed_block_definitions: std::collections::BTreeSet<String>,
    /// The row of this placed block is selected.
    pub selected_block_instances: Vec<oblikovati_foundation::SketchLocalEntityId>,
    pub block_instances: Vec<GuiBrowserBlockInstance>,
    /// The images of each sketch.
    pub images: Vec<GuiBrowserImage>,
    /// Rectangular patterns owned by each sketch.
    pub rectangular_patterns: Vec<GuiBrowserSketchPattern>,
    /// Circular patterns owned by each sketch.
    pub circular_patterns: Vec<GuiBrowserSketchPattern>,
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
    /// The features that the assembly itself has.
    pub assembly_features: Vec<GuiAssemblyFeature>,
    /// The component patterns of the assembly.
    pub component_patterns: Vec<GuiComponentPattern>,
    /// The attached point clouds.
    pub scans: Vec<crate::GuiBrowserScan>,
    /// The measurements that the document keeps.
    pub locators: Vec<crate::GuiBrowserLocator>,
    /// The names of the cameras of the document.
    pub cameras: Vec<String>,
    /// Authored datum features currently marked hidden in the model.
    pub hidden_datums: std::collections::BTreeSet<FeatureId>,
    /// The work planes that can follow the size of the model, and whether each one does.
    pub plane_auto_resize: std::collections::BTreeMap<FeatureId, bool>,
    /// The work planes that stay in their place when a source changes.
    pub grounded_planes: std::collections::BTreeSet<FeatureId>,
    /// The origin planes and axes with a constant size; `None` when the document does not keep the setting.
    pub fixed_origin_items: Option<std::collections::BTreeSet<oblikovati_command_core::OriginItem>>,
    /// Sketches whose single-body target lies on the +normal side (Cut stays Positive).
    pub sketch_cut_positive: Vec<DocumentSketchId>,
    /// Display layers / collections shown in the Model Browser Collections / Layers branch (#4260).
    pub layers: Vec<GuiBrowserLayer>,
    pub groups: Vec<GuiBrowserGroup>,
    /// Named imported mesh entries listed under the 3rd Party browser folder.
    pub third_party_entries: Vec<String>,
    /// Placed components in assembly order, including their reference status.
    pub occurrences: Vec<GuiBrowserOccurrence>,
    /// Top-level assembly relationships listed under the Relationships folder.
    pub assembly_relationships: Vec<GuiBrowserRelationship>,
    /// The selected occurrence path, scoped to the current document generations.
    pub selected_occurrence: Option<GuiOccurrencePath>,
    /// The browser-focused occurrence path, retained when empty viewport space clears shading.
    pub focused_occurrence: Option<GuiOccurrencePath>,
    pub selected_sketches: Vec<DocumentSketchId>,
    /// The row that Find in Browser shows.
    pub found_row: Option<super::GuiFoundRow>,
    /// The feature row a press chose, when exactly one is selected.
    pub selected_feature: Option<FeatureId>,
    /// All feature rows chosen in the browser (single or multi-selection).
    pub selected_features: Vec<FeatureId>,
    /// The features that a selected feature reads, and the features that read it.
    pub related_features: GuiRelatedFeatures,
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
/// A material available to a selector.
pub type GuiMaterialChoice = crate::GuiAssetChoice;
/// A generation-scoped route through assembly owners and occurrence ordinals.
pub type GuiOccurrencePath = Vec<(u64, u64, usize)>;
/// A placed assembly component and the occurrences under its referenced assembly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
    /// The active model state of its document; empty for a component without one.
    pub model_state: String,
    /// The file of its document; empty for a document that has no file.
    pub file: String,
    pub deferred: bool,
    /// Why the picture of the component is not complete, for example a missing file.
    pub error: Option<String>,
    /// User Coordinate Systems authored in this component's part document (#4433).
    pub ucs: Vec<(FeatureId, String)>,
    pub relationships: Vec<GuiBrowserRelationship>,
    pub children: Vec<GuiBrowserOccurrence>,
}
/// A pattern of a sketch, and its number in the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserSketchPattern {
    pub sketch: DocumentSketchId,
    pub ordinal: usize,
    pub id: oblikovati_foundation::SketchLocalEntityId,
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
/// An image of a sketch, and its state for the menu of its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserImage {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub name: String,
    /// The image follows its file.
    pub linked: bool,
    pub visible: bool,
}
/// One 3D Sketch Curve On Face entry listed under its owning 3D sketch in the model browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserCurveOnFace {
    pub sketch: DocumentSketchId,
    pub id: oblikovati_foundation::SketchLocalEntityId,
    pub ordinal: u64,
    pub closed: bool,
    pub link_broken: bool,
    pub selected: bool,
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
impl GuiBrowserSketch {
    /// A shared sketch has a row below its feature and one more at the top level.
    ///
    /// # Example
    /// ```no_run
    /// fn has_two_rows(row: &oblikovati_gui::GuiBrowserSketch) -> bool {
    ///     row.is_shared() && row.consumed_by.is_some()
    /// }
    /// ```
    pub fn is_shared(&self) -> bool {
        self.inspection.as_ref().is_ok_and(|info| info.shared)
    }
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
    /// Why the feature did not build; the browser marks its row and gives this text as a tip.
    pub problem: Option<String>,
}
/// A group of bodies that the user picks together.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserGroup {
    pub name: String,
    /// The members in the order of the group. No other list of the browser has them.
    pub members: Vec<GuiBrowserBody>,
}
/// One layer, or one folder of layers, below `Collections / Layers` in the browser.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiBrowserLayer {
    /// The identity of the collection in the API, or of the folder in the document.
    pub id: String,
    pub name: String,
    pub visible: bool,
    /// The bodies of the collection are only a reference; a pick does not take them.
    pub is_locked: bool,
    /// The number of bodies; for a folder, the number of layers and folders directly in it.
    pub member_count: usize,
    pub is_folder: bool,
    /// The number of folders around the row.
    pub depth: usize,
    pub is_selected: bool,
    pub color: Option<[u8; 3]>,
}

/// The candidates of Select Other, from the front to the back (#4364, #4433).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPartSelectOther {
    /// Human-readable labels for every overlapping entity hit at the last viewport pick.
    pub candidates: Vec<String>,
    /// Index of the currently highlighted candidate in `candidates`.
    pub active_index: usize,
}
