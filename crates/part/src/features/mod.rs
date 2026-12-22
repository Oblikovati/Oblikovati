// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` registry for every Part feature and Datum constructor.

mod chamfer;
mod circular_pattern;
mod combine;
mod delete_body;
mod delete_face;
mod direct_edit;
mod draft;
mod extrude;
mod fillet;
mod hole;
mod loft;
mod mirror;
mod move_body;
mod rectangular_pattern;
mod registry;
mod replace_face;
mod revolve;
mod sculpt;
mod shell;
mod spec;
mod split;
mod surfacing_slices;
mod sweep;
mod thicken_offset;
mod tool;
mod wire;
mod wire_body_analysis;
mod wire_body_queries;
mod wire_continuity;
mod wire_continuity_curve;
mod wire_cut_edges;
mod wire_documents;
mod wire_ext;
pub(crate) mod wire_freeform;
mod wire_helpers;
mod wire_lifecycle;
mod wire_measure;
mod wire_perf;
mod wire_plane_ref;
mod wire_surfacing;
mod wire_surfacing_align;
mod wire_surfacing_boundary_patch;
mod wire_surfacing_curves;
mod wire_surfacing_curves_snap;
mod wire_surfacing_cv;
mod wire_surfacing_deform;
mod wire_surfacing_fill;
mod wire_surfacing_fillets;
mod wire_surfacing_inspect;
mod wire_surfacing_locators;
mod wire_surfacing_mesh;
mod wire_surfacing_primary;
mod wire_surfacing_refs;
mod wire_surfacing_studio;
mod wire_surfacing_subd;
mod wire_surfacing_trim;
mod wire_threads_model;
mod work_axis;
mod work_plane;
mod work_point;

#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tool_tests;
#[cfg(test)]
mod wire_plane_ref_tests;
#[cfg(test)]
mod wire_surfacing_assoc_tests;
#[cfg(test)]
mod wire_surfacing_boundary_r11_tests;
#[cfg(test)]
mod wire_surfacing_boundary_r13_tests;
#[cfg(test)]
mod wire_surfacing_dto_tests;
#[cfg(test)]
mod wire_surfacing_rim_r11_tests;
#[cfg(test)]
mod wire_wave4_r17_tests;
#[cfg(test)]
mod wire_wave4_tests;

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId as PartFeatureId, part::PartFeatureDefinition},
};
use oblikovati_command_core::{
    BindableOperation, BindingError, CommandBarGrammar, CommandCatalog, CommandDescriptor,
    CommandError, CommandRepl, CommandSlice, FeatureSlice, InteractiveTool, KeyboardRouter,
    PropertyPanelSpec, RecipeCodec, Surface, ToolLaunchMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
pub(crate) use registry::spec_for;
use registry::{datum_kind_from_def, evaluate_part_slice, solid_kind_from_def};
use serde::{Deserialize, Serialize};
use spec::{
    InitialPanelValues, build_bindings, build_descriptor, build_grammar, build_panel,
    part_recipe_codec,
};
use tool::PartInteractiveTool;

/// Exhaustive catalog of every user-facing Part feature and Datum constructor vertical slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PartFeatureKind {
    Extrude,
    Revolve,
    Sweep,
    Loft,
    Fillet,
    Chamfer,
    Draft,
    Hole,
    Shell,
    ThickenOffset,
    Combine,
    Split,
    DirectEdit,
    DeleteFace,
    ReplaceFace,
    Sculpt,
    MoveBody,
    DeleteBody,
    RectangularPattern,
    CircularPattern,
    Mirror,
    WorkPlaneOffset,
    WorkPlaneParallelThroughPoint,
    WorkPlaneThroughThreePoints,
    WorkPlaneLineThroughPoint,
    WorkPlaneNormalToAxis,
    WorkPlaneAtAngleAboutAxis,
    WorkPlaneThroughTwoAxes,
    WorkAxisLine,
    WorkAxisThroughPoints,
    WorkPointCoordinates,
    WorkPointAtReference,
    BoundaryPatch,
    RuledSurface,
    NetworkSurface,
    FillSurface,
    FitSurface,
    BridgeSurface,
    SurfaceOffset,
    SurfaceFillet,
    Trim,
    Extend,
    AlignSurface,
    RebuildSurface,
    FairSurface,
    CvCurve,
    EditPointCurve,
    BlendCurve,
    CvSculpt,
    Deform,
    FreeformBox,
    FreeformPlane,
    FreeformQuadBall,
    ConvertToBaseFeature,
    Mesh,
    Stitch,
}

impl PartFeatureKind {
    /// Complete ordered catalog of all 56 Part feature, Datum, and Surfacing constructor variants.
    pub const ALL: &'static [Self] = &[
        Self::Extrude,
        Self::Revolve,
        Self::Sweep,
        Self::Loft,
        Self::Fillet,
        Self::Chamfer,
        Self::Draft,
        Self::Hole,
        Self::Shell,
        Self::ThickenOffset,
        Self::Combine,
        Self::Split,
        Self::DirectEdit,
        Self::DeleteFace,
        Self::ReplaceFace,
        Self::Sculpt,
        Self::MoveBody,
        Self::DeleteBody,
        Self::RectangularPattern,
        Self::CircularPattern,
        Self::Mirror,
        Self::WorkPlaneOffset,
        Self::WorkPlaneParallelThroughPoint,
        Self::WorkPlaneThroughThreePoints,
        Self::WorkPlaneLineThroughPoint,
        Self::WorkPlaneNormalToAxis,
        Self::WorkPlaneAtAngleAboutAxis,
        Self::WorkPlaneThroughTwoAxes,
        Self::WorkAxisLine,
        Self::WorkAxisThroughPoints,
        Self::WorkPointCoordinates,
        Self::WorkPointAtReference,
        Self::BoundaryPatch,
        Self::RuledSurface,
        Self::NetworkSurface,
        Self::FillSurface,
        Self::FitSurface,
        Self::BridgeSurface,
        Self::SurfaceOffset,
        Self::SurfaceFillet,
        Self::Trim,
        Self::Extend,
        Self::AlignSurface,
        Self::RebuildSurface,
        Self::FairSurface,
        Self::CvCurve,
        Self::EditPointCurve,
        Self::BlendCurve,
        Self::CvSculpt,
        Self::Deform,
        Self::FreeformBox,
        Self::FreeformPlane,
        Self::FreeformQuadBall,
        Self::ConvertToBaseFeature,
        Self::Mesh,
        Self::Stitch,
    ];

    /// Resolve the canonical command ID (e.g. `"Create.Extrude"`, `"WorkPlane.Offset"`).
    pub const fn command_id(self) -> &'static str {
        spec_for(self).meta.command_id
    }

    /// Resolve the canonical display label (e.g. `"Extrude"`, `"Loft"`).
    pub const fn label(self) -> &'static str {
        spec_for(self).meta.label
    }

    /// Resolve the primary Command Bar alias (e.g. `"E"`, `"R"`, `"SW"`, `"LOFT"`).
    pub const fn alias(self) -> &'static str {
        spec_for(self).meta.alias
    }

    /// Resolve the canonical `features.add` / `features.list` wire kind string.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::PartFeatureKind;
    /// assert_eq!(PartFeatureKind::BoundaryPatch.wire_kind(), "boundaryPatch");
    /// ```
    pub const fn wire_kind(self) -> &'static str {
        registry::wire_kind_for(self)
    }

    /// Return `true` when `self` is a datum or body-delete slice rather than a `features.add` kind.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::PartFeatureKind;
    /// assert!(PartFeatureKind::WorkPlaneOffset.is_datum());
    /// assert!(!PartFeatureKind::BoundaryPatch.is_datum());
    /// ```
    pub const fn is_datum(self) -> bool {
        matches!(
            self,
            Self::DeleteBody
                | Self::WorkPlaneOffset
                | Self::WorkPlaneParallelThroughPoint
                | Self::WorkPlaneThroughThreePoints
                | Self::WorkPlaneLineThroughPoint
                | Self::WorkPlaneNormalToAxis
                | Self::WorkPlaneAtAngleAboutAxis
                | Self::WorkPlaneThroughTwoAxes
                | Self::WorkAxisLine
                | Self::WorkAxisThroughPoints
                | Self::WorkPointCoordinates
                | Self::WorkPointAtReference
        )
    }

    /// Map a concrete [`PartFeatureDefinition`] to its owning [`PartFeatureKind`], when covered.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{PartFeatureDefinition, PartFeatureKind};
    /// fn classify(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    ///     PartFeatureKind::from_definition(def)
    /// }
    /// ```
    pub fn from_definition(def: &PartFeatureDefinition) -> Option<Self> {
        solid_kind_from_def(def)
            .or_else(|| datum_kind_from_def(def))
            .or_else(|| surfacing_slices::surfacing_kind_from_def(def))
    }
}

/// Exhaustive compile-time vertical `FeatureSlice` for any [`PartFeatureKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartFeatureSlice {
    kind: PartFeatureKind,
}

impl PartFeatureSlice {
    /// Construct the vertical slice owning `kind`.
    pub const fn new(kind: PartFeatureKind) -> Self {
        Self { kind }
    }

    /// Return the underlying [`PartFeatureKind`].
    pub const fn kind(&self) -> PartFeatureKind {
        self.kind
    }

    /// Register all 24 Part feature and Datum slices into one [`CommandCatalog`].
    pub fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        for &kind in PartFeatureKind::ALL {
            catalog.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    /// Register interactive tool factories for all Part slices on [`CommandRepl`] using default
    /// units; prefer [`Self::register_tool_factories_with_parameters`] for live documents.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// oblikovati_part::PartFeatureSlice::register_tool_factories(&mut repl);
    /// ```
    pub fn register_tool_factories(repl: &mut CommandRepl) {
        let units = UnitsOfMeasure::default();
        Self::register_tool_factories_with_parameters(repl, move || {
            ParameterSheet::new(units.clone())
        });
    }

    /// Register interactive tool factories resolving live parameters from `parameters_provider`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// use oblikovati_foundation::UnitsOfMeasure;
    /// use oblikovati_parameters::ParameterSheet;
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// oblikovati_part::PartFeatureSlice::register_tool_factories_with_parameters(&mut repl, || ParameterSheet::new(UnitsOfMeasure::default()));
    /// ```
    pub fn register_tool_factories_with_parameters<F>(
        repl: &mut CommandRepl,
        parameters_provider: F,
    ) where
        F: Fn() -> ParameterSheet + 'static,
    {
        let provider = std::rc::Rc::new(parameters_provider);
        for &kind in PartFeatureKind::ALL {
            tool::register_one_factory(repl, Self::new(kind), std::rc::Rc::clone(&provider));
        }
    }

    /// Register all Part slice bindable keyboard operations into [`KeyboardRouter`].
    pub fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        for &kind in PartFeatureKind::ALL {
            router.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    /// Open a pre-populated Browser Edit [`InteractiveTool`] (`PropertyPanelSpec`) for `feature_id`.
    /// Shared by both Browser right-click Edit and Browser double-click Edit.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentId, FeatureId};
    /// use oblikovati_part::{PartDocument, PartFeatureSlice};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(PartFeatureSlice::edit_tool(&doc, FeatureId::new(1).unwrap()).is_err());
    /// ```
    pub fn edit_tool(
        doc: &PartDocument,
        feature_id: FeatureId,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        let authored = doc
            .features()
            .get(PartFeatureId(feature_id.raw()))
            .map_err(|e| wire_helpers::wire_err("edit_tool", e))?;
        let def = authored.definition();
        let kind = PartFeatureKind::from_definition(def)
            .ok_or_else(|| wire_helpers::wire_err("edit_tool", "supported PartFeatureKind"))?;
        let spec = spec_for(kind);
        let initial = (spec.hydrate_edit)(def, doc.parameters());
        let mode = ToolLaunchMode::Edit {
            target_id: feature_id,
        };
        Ok(Box::new(PartInteractiveTool::new(
            spec,
            mode,
            initial,
            doc.parameters().clone(),
        )))
    }

    /// Start an [`InteractiveTool`] bound to a live [`oblikovati_parameters::ParameterSheet`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_foundation::UnitsOfMeasure;
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
    /// let tool = PartFeatureSlice::new(PartFeatureKind::Extrude)
    ///     .start_tool_with_parameters(ToolLaunchMode::Create, ParameterSheet::new(UnitsOfMeasure::default()));
    /// assert_eq!(tool.command_id(), "Create.Extrude");
    /// ```
    pub fn start_tool_with_parameters(
        &self,
        mode: ToolLaunchMode,
        parameters: oblikovati_parameters::ParameterSheet,
    ) -> Box<dyn InteractiveTool> {
        Box::new(PartInteractiveTool::new(
            spec_for(self.kind),
            mode,
            InitialPanelValues::new(),
            parameters,
        ))
    }

    /// Dispatch one canonical `oblikovati_api::wire::METHOD_*` request against `doc` and `eval`.
    pub fn dispatch_wire(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(doc, eval, method, request_json)
    }

    /// Synchronize associative `CutEdge` sketch projections in place without disturbing authored geometry.
    pub fn sync_cut_edge_projections(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
    ) -> Result<bool, DomainError> {
        wire_cut_edges::sync_cut_edge_projections(doc, eval)
    }
}

impl CommandSlice for PartFeatureSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        Surface::Provided(build_descriptor(spec_for(self.kind)))
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(build_bindings(spec_for(self.kind)))
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(build_grammar(spec_for(self.kind)))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let init = InitialPanelValues::new();
        Surface::Provided(build_panel(
            spec_for(self.kind),
            ToolLaunchMode::Create,
            &init,
        ))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        let units = UnitsOfMeasure::default();
        let params = ParameterSheet::new(units);
        let tool = self.start_tool_with_parameters(mode, params);
        Surface::Provided(tool)
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(spec_for(self.kind).meta.wire_endpoints.to_vec())
    }
}

impl FeatureSlice for PartFeatureSlice {
    type Recipe = PartFeatureDefinition;
    type EvalContext<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);
    type EvalOutput = EvaluatedPart;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(part_recipe_codec())
    }

    fn evaluate(
        &self,
        feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        Surface::Provided(evaluate_part_slice(self.kind, feature_id, recipe, ctx))
    }
}
