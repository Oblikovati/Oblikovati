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
mod replace_face;
mod revolve;
mod sculpt;
mod shell;
mod spec;
mod split;
mod sweep;
mod thicken_offset;
mod tool;
mod wire;
mod wire_cut_edges;
mod wire_ext;
mod wire_helpers;
mod wire_plane_ref;
mod wire_surfacing;
mod wire_surfacing_align;
mod wire_surfacing_curves;
mod wire_surfacing_cv;
mod wire_surfacing_deform;
mod wire_surfacing_fillets;
mod wire_surfacing_inspect;
mod wire_surfacing_locators;
mod wire_surfacing_mesh;
mod wire_surfacing_primary;
mod wire_surfacing_refs;
mod wire_surfacing_studio;
mod wire_surfacing_subd;
mod wire_surfacing_trim;
mod work_axis;
mod work_plane;
mod work_point;

#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wire_plane_ref_tests;
#[cfg(test)]
mod wire_surfacing_assoc_tests;
#[cfg(test)]
mod wire_surfacing_dto_tests;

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
use oblikovati_foundation::{DomainError, FeatureId};
use serde::{Deserialize, Serialize};
use spec::{
    InitialPanelValues, PartSliceSpec, build_bindings, build_descriptor, build_grammar,
    build_panel, part_recipe_codec,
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
}

impl PartFeatureKind {
    /// Complete ordered catalog of all 32 Part feature and Datum constructor variants.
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

    /// Map a concrete [`PartFeatureDefinition`] to its owning [`PartFeatureKind`], when covered.
    pub const fn from_definition(def: &PartFeatureDefinition) -> Option<Self> {
        if let Some(kind) = solid_kind_from_def(def) {
            return Some(kind);
        }
        datum_kind_from_def(def)
    }
}

const fn solid_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    match def {
        PartFeatureDefinition::SketchPrism(_) => Some(PartFeatureKind::Extrude),
        PartFeatureDefinition::SketchRevolve(_) => Some(PartFeatureKind::Revolve),
        PartFeatureDefinition::SketchSweep(_) => Some(PartFeatureKind::Sweep),
        PartFeatureDefinition::SketchLoft(_) => Some(PartFeatureKind::Loft),
        PartFeatureDefinition::Fillet(_) => Some(PartFeatureKind::Fillet),
        PartFeatureDefinition::Chamfer(_) => Some(PartFeatureKind::Chamfer),
        PartFeatureDefinition::Draft(_) => Some(PartFeatureKind::Draft),
        PartFeatureDefinition::Hole(_) => Some(PartFeatureKind::Hole),
        PartFeatureDefinition::Shell(_) => Some(PartFeatureKind::Shell),
        PartFeatureDefinition::ThickenOffset(_) => Some(PartFeatureKind::ThickenOffset),
        PartFeatureDefinition::Combine(_) => Some(PartFeatureKind::Combine),
        PartFeatureDefinition::Split(_) => Some(PartFeatureKind::Split),
        PartFeatureDefinition::DirectEdit(_) => Some(PartFeatureKind::DirectEdit),
        PartFeatureDefinition::DeleteFace(_) => Some(PartFeatureKind::DeleteFace),
        PartFeatureDefinition::ReplaceFace(_) => Some(PartFeatureKind::ReplaceFace),
        PartFeatureDefinition::Sculpt(_) => Some(PartFeatureKind::Sculpt),
        PartFeatureDefinition::MoveBody(_) => Some(PartFeatureKind::MoveBody),
        PartFeatureDefinition::DeleteBody(_) => Some(PartFeatureKind::DeleteBody),
        PartFeatureDefinition::RectangularPattern(_) => Some(PartFeatureKind::RectangularPattern),
        PartFeatureDefinition::CircularPattern(_) => Some(PartFeatureKind::CircularPattern),
        PartFeatureDefinition::Mirror(_) => Some(PartFeatureKind::Mirror),
        _ => None,
    }
}

const fn datum_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Offset { .. } => Some(PartFeatureKind::WorkPlaneOffset),
        D::ParallelThroughPoint(_) => Some(PartFeatureKind::WorkPlaneParallelThroughPoint),
        D::ThroughThreePoints(_) => Some(PartFeatureKind::WorkPlaneThroughThreePoints),
        D::LineThroughPoint(_) => Some(PartFeatureKind::WorkPlaneLineThroughPoint),
        D::NormalToAxis(_) => Some(PartFeatureKind::WorkPlaneNormalToAxis),
        D::AtAngleAboutAxis(_) => Some(PartFeatureKind::WorkPlaneAtAngleAboutAxis),
        D::ThroughTwoAxes(_) => Some(PartFeatureKind::WorkPlaneThroughTwoAxes),
        D::Axis(_) => Some(PartFeatureKind::WorkAxisLine),
        D::AxisThroughPoints(_) => Some(PartFeatureKind::WorkAxisThroughPoints),
        D::Point(_) => Some(PartFeatureKind::WorkPointCoordinates),
        D::PointAtReference(_) => Some(PartFeatureKind::WorkPointAtReference),
        _ => None,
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

    /// Register interactive tool factories for all 24 Part slices on [`CommandRepl`].
    pub fn register_tool_factories(repl: &mut CommandRepl) {
        for &kind in PartFeatureKind::ALL {
            let slice = Self::new(kind);
            if let Some(desc) = slice.command_descriptor().into_option() {
                repl.register_tool_factory(desc.id, move || {
                    slice
                        .start_tool(ToolLaunchMode::Create)
                        .into_option()
                        .expect("Part slice always provides an InteractiveTool")
                });
            }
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
    pub fn edit_tool(
        doc: &PartDocument,
        feature_id: FeatureId,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        let part_id = PartFeatureId(feature_id.raw());
        let authored = doc
            .features()
            .get(part_id)
            .map_err(|e| wire_helpers::wire_err("edit_tool", e))?;
        let def = authored.definition();
        let kind = PartFeatureKind::from_definition(def)
            .ok_or_else(|| wire_helpers::wire_err("edit_tool", "supported PartFeatureKind"))?;
        let spec = spec_for(kind);
        let initial = (spec.hydrate_edit)(def, doc.parameters());
        let mode = ToolLaunchMode::Edit {
            target_id: feature_id,
        };
        Ok(Box::new(PartInteractiveTool::new(spec, mode, initial)))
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
        Surface::Provided(build_panel(
            spec_for(self.kind),
            ToolLaunchMode::Create,
            &InitialPanelValues::new(),
        ))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(PartInteractiveTool::new(
            spec_for(self.kind),
            mode,
            InitialPanelValues::new(),
        )))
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

fn evaluate_part_slice(
    expected_kind: PartFeatureKind,
    feature_id: FeatureId,
    recipe: &PartFeatureDefinition,
    ctx: &mut (&mut PartDocument, &mut PartEvaluationService),
) -> Result<EvaluatedPart, DomainError> {
    if PartFeatureKind::from_definition(recipe) != Some(expected_kind) {
        let exp = format!("{expected_kind:?}");
        return Err(wire_helpers::wire_err("partFeature.kind", exp));
    }
    let (doc, eval) = ctx;
    upsert_feature(doc, expected_kind, PartFeatureId(feature_id.raw()), recipe)?;
    eval.evaluate(doc)
}

fn upsert_feature(
    doc: &mut PartDocument,
    kind: PartFeatureKind,
    id: PartFeatureId,
    recipe: &PartFeatureDefinition,
) -> Result<(), DomainError> {
    if doc.features().get(id).is_ok() {
        doc.replace_feature(id, recipe.clone())?;
        return Ok(());
    }
    let name = format!("{} {}", kind.label(), doc.features().features().len() + 1);
    doc.append_feature(&name, recipe.clone())?;
    Ok(())
}

/// Exhaustive compile-time dispatch covering 100% of `PartFeatureKind` variants (zero wildcards).
pub(crate) const fn spec_for(kind: PartFeatureKind) -> &'static PartSliceSpec {
    use PartFeatureKind as K;
    match kind {
        K::Extrude | K::Revolve | K::Sweep | K::Loft => sketched_spec(kind),
        K::Fillet
        | K::Chamfer
        | K::Draft
        | K::Hole
        | K::Shell
        | K::ThickenOffset
        | K::Combine
        | K::Split
        | K::DirectEdit
        | K::DeleteFace
        | K::ReplaceFace
        | K::Sculpt
        | K::MoveBody
        | K::DeleteBody => mod_spec(kind),
        K::RectangularPattern | K::CircularPattern | K::Mirror => pattern_spec(kind),
        K::WorkPlaneOffset
        | K::WorkPlaneParallelThroughPoint
        | K::WorkPlaneThroughThreePoints
        | K::WorkPlaneLineThroughPoint
        | K::WorkPlaneNormalToAxis
        | K::WorkPlaneAtAngleAboutAxis
        | K::WorkPlaneThroughTwoAxes
        | K::WorkAxisLine
        | K::WorkAxisThroughPoints
        | K::WorkPointCoordinates
        | K::WorkPointAtReference => datum_spec(kind),
    }
}

const fn datum_spec(kind: PartFeatureKind) -> &'static PartSliceSpec {
    use PartFeatureKind as K;
    match kind {
        K::WorkAxisLine
        | K::WorkAxisThroughPoints
        | K::WorkPointCoordinates
        | K::WorkPointAtReference => axis_point_spec(kind),
        _ => plane_spec(kind),
    }
}

const fn sketched_spec(kind: PartFeatureKind) -> &'static PartSliceSpec {
    match kind {
        PartFeatureKind::Extrude => &extrude::SPEC,
        PartFeatureKind::Revolve => &revolve::SPEC,
        PartFeatureKind::Sweep => &sweep::SPEC,
        PartFeatureKind::Loft => &loft::SPEC,
        _ => unreachable!(),
    }
}

const fn mod_spec(kind: PartFeatureKind) -> &'static PartSliceSpec {
    match kind {
        PartFeatureKind::Fillet => &fillet::SPEC,
        PartFeatureKind::Chamfer => &chamfer::SPEC,
        PartFeatureKind::Draft => &draft::SPEC,
        PartFeatureKind::Hole => &hole::SPEC,
        PartFeatureKind::Shell => &shell::SPEC,
        PartFeatureKind::ThickenOffset => &thicken_offset::SPEC,
        PartFeatureKind::Combine => &combine::SPEC,
        PartFeatureKind::Split => &split::SPEC,
        PartFeatureKind::DirectEdit => &direct_edit::SPEC,
        PartFeatureKind::DeleteFace => &delete_face::SPEC,
        PartFeatureKind::ReplaceFace => &replace_face::SPEC,
        PartFeatureKind::Sculpt => &sculpt::SPEC,
        PartFeatureKind::MoveBody => &move_body::SPEC,
        PartFeatureKind::DeleteBody => &delete_body::SPEC,
        _ => unreachable!(),
    }
}

const fn pattern_spec(kind: PartFeatureKind) -> &'static PartSliceSpec {
    match kind {
        PartFeatureKind::RectangularPattern => &rectangular_pattern::SPEC,
        PartFeatureKind::CircularPattern => &circular_pattern::SPEC,
        PartFeatureKind::Mirror => &mirror::SPEC,
        _ => unreachable!(),
    }
}

const fn plane_spec(kind: PartFeatureKind) -> &'static PartSliceSpec {
    match kind {
        PartFeatureKind::WorkPlaneOffset => &work_plane::OFFSET_SPEC,
        PartFeatureKind::WorkPlaneParallelThroughPoint => &work_plane::PARALLEL_SPEC,
        PartFeatureKind::WorkPlaneThroughThreePoints => &work_plane::THREE_POINTS_SPEC,
        PartFeatureKind::WorkPlaneLineThroughPoint => &work_plane::LINE_POINT_SPEC,
        PartFeatureKind::WorkPlaneNormalToAxis => &work_plane::NORMAL_AXIS_SPEC,
        PartFeatureKind::WorkPlaneAtAngleAboutAxis => &work_plane::ANGLE_AXIS_SPEC,
        PartFeatureKind::WorkPlaneThroughTwoAxes => &work_plane::TWO_AXES_SPEC,
        _ => unreachable!(),
    }
}

const fn axis_point_spec(kind: PartFeatureKind) -> &'static PartSliceSpec {
    match kind {
        PartFeatureKind::WorkAxisLine => &work_axis::LINE_SPEC,
        PartFeatureKind::WorkAxisThroughPoints => &work_axis::THROUGH_POINTS_SPEC,
        PartFeatureKind::WorkPointCoordinates => &work_point::COORDINATES_SPEC,
        PartFeatureKind::WorkPointAtReference => &work_point::AT_REFERENCE_SPEC,
        _ => unreachable!(),
    }
}
