// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` registry for every Part feature and Datum constructor.

mod chamfer;
mod circular_pattern;
mod delete_body;
mod extrude;
mod fillet;
mod hole;
mod loft;
mod mirror;
mod move_body;
mod rectangular_pattern;
mod revolve;
mod shell;
mod spec;
mod sweep;
mod tool;
mod wire;
mod wire_add;
mod wire_datums;
mod wire_edit;
mod work_axis;
mod work_plane;
mod work_point;

#[cfg(test)]
mod tests;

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
    Hole,
    Shell,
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
    /// Complete ordered catalog of all 24 Part feature and Datum constructor variants.
    pub const ALL: &'static [Self] = &[
        Self::Extrude,
        Self::Revolve,
        Self::Sweep,
        Self::Loft,
        Self::Fillet,
        Self::Chamfer,
        Self::Hole,
        Self::Shell,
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
        match def {
            PartFeatureDefinition::SketchPrism(_) => Some(Self::Extrude),
            PartFeatureDefinition::SketchRevolve(_) => Some(Self::Revolve),
            PartFeatureDefinition::SketchSweep(_) => Some(Self::Sweep),
            PartFeatureDefinition::SketchLoft(_) => Some(Self::Loft),
            PartFeatureDefinition::Fillet(_) => Some(Self::Fillet),
            PartFeatureDefinition::Chamfer(_) => Some(Self::Chamfer),
            PartFeatureDefinition::Hole(_) => Some(Self::Hole),
            PartFeatureDefinition::Shell(_) => Some(Self::Shell),
            PartFeatureDefinition::MoveBody(_) => Some(Self::MoveBody),
            PartFeatureDefinition::DeleteBody(_) => Some(Self::DeleteBody),
            PartFeatureDefinition::RectangularPattern(_) => Some(Self::RectangularPattern),
            PartFeatureDefinition::CircularPattern(_) => Some(Self::CircularPattern),
            PartFeatureDefinition::Mirror(_) => Some(Self::Mirror),
            PartFeatureDefinition::Offset { .. } => Some(Self::WorkPlaneOffset),
            PartFeatureDefinition::ParallelThroughPoint(_) => {
                Some(Self::WorkPlaneParallelThroughPoint)
            }
            PartFeatureDefinition::ThroughThreePoints(_) => Some(Self::WorkPlaneThroughThreePoints),
            PartFeatureDefinition::LineThroughPoint(_) => Some(Self::WorkPlaneLineThroughPoint),
            PartFeatureDefinition::NormalToAxis(_) => Some(Self::WorkPlaneNormalToAxis),
            PartFeatureDefinition::AtAngleAboutAxis(_) => Some(Self::WorkPlaneAtAngleAboutAxis),
            PartFeatureDefinition::ThroughTwoAxes(_) => Some(Self::WorkPlaneThroughTwoAxes),
            PartFeatureDefinition::Axis(_) => Some(Self::WorkAxisLine),
            PartFeatureDefinition::AxisThroughPoints(_) => Some(Self::WorkAxisThroughPoints),
            PartFeatureDefinition::Point(_) => Some(Self::WorkPointCoordinates),
            PartFeatureDefinition::PointAtReference(_) => Some(Self::WorkPointAtReference),
            _ => None,
        }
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
            .map_err(|e| wire_add::wire_err("edit_tool", e))?;
        let def = authored.definition();
        let kind = PartFeatureKind::from_definition(def)
            .ok_or_else(|| wire_add::wire_err("edit_tool", "supported PartFeatureKind"))?;
        let initial = hydrate_edit_values(kind, def, doc);
        let mode = ToolLaunchMode::Edit {
            target_id: feature_id,
        };
        Ok(Box::new(PartInteractiveTool::new(
            spec_for(kind),
            mode,
            initial,
        )))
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
        return Err(DomainError::Validation {
            subject: "partFeature.kind".into(),
            expected: format!("{expected_kind:?}"),
        });
    }
    let (doc, eval) = ctx;
    let part_id = PartFeatureId(feature_id.raw());
    if doc.features().get(part_id).is_ok() {
        doc.replace_feature(part_id, recipe.clone())?;
    } else {
        let name = format!(
            "{} {}",
            expected_kind.label(),
            doc.features().features().len() + 1
        );
        doc.append_feature(&name, recipe.clone())?;
    }
    eval.evaluate(doc)
}

/// Exhaustive compile-time dispatch covering 100% of `PartFeatureKind` variants (zero wildcards).
const fn spec_for(kind: PartFeatureKind) -> &'static PartSliceSpec {
    match kind {
        PartFeatureKind::Extrude => &extrude::SPEC,
        PartFeatureKind::Revolve => &revolve::SPEC,
        PartFeatureKind::Sweep => &sweep::SPEC,
        PartFeatureKind::Loft => &loft::SPEC,
        PartFeatureKind::Fillet => &fillet::SPEC,
        PartFeatureKind::Chamfer => &chamfer::SPEC,
        PartFeatureKind::Hole => &hole::SPEC,
        PartFeatureKind::Shell => &shell::SPEC,
        PartFeatureKind::MoveBody => &move_body::SPEC,
        PartFeatureKind::DeleteBody => &delete_body::SPEC,
        PartFeatureKind::RectangularPattern => &rectangular_pattern::SPEC,
        PartFeatureKind::CircularPattern => &circular_pattern::SPEC,
        PartFeatureKind::Mirror => &mirror::SPEC,
        PartFeatureKind::WorkPlaneOffset => &work_plane::OFFSET_SPEC,
        PartFeatureKind::WorkPlaneParallelThroughPoint => &work_plane::PARALLEL_SPEC,
        PartFeatureKind::WorkPlaneThroughThreePoints => &work_plane::THREE_POINTS_SPEC,
        PartFeatureKind::WorkPlaneLineThroughPoint => &work_plane::LINE_POINT_SPEC,
        PartFeatureKind::WorkPlaneNormalToAxis => &work_plane::NORMAL_AXIS_SPEC,
        PartFeatureKind::WorkPlaneAtAngleAboutAxis => &work_plane::ANGLE_AXIS_SPEC,
        PartFeatureKind::WorkPlaneThroughTwoAxes => &work_plane::TWO_AXES_SPEC,
        PartFeatureKind::WorkAxisLine => &work_axis::LINE_SPEC,
        PartFeatureKind::WorkAxisThroughPoints => &work_axis::THROUGH_POINTS_SPEC,
        PartFeatureKind::WorkPointCoordinates => &work_point::COORDINATES_SPEC,
        PartFeatureKind::WorkPointAtReference => &work_point::AT_REFERENCE_SPEC,
    }
}

/// Exhaustive Browser Edit hydration covering 100% of `PartFeatureKind` variants.
fn hydrate_edit_values(
    kind: PartFeatureKind,
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    match kind {
        PartFeatureKind::Extrude
        | PartFeatureKind::Revolve
        | PartFeatureKind::Sweep
        | PartFeatureKind::Loft
        | PartFeatureKind::Fillet
        | PartFeatureKind::Chamfer
        | PartFeatureKind::Hole
        | PartFeatureKind::Shell
        | PartFeatureKind::MoveBody
        | PartFeatureKind::DeleteBody
        | PartFeatureKind::RectangularPattern
        | PartFeatureKind::CircularPattern
        | PartFeatureKind::Mirror => hydrate_solid_edit(kind, def, doc),
        PartFeatureKind::WorkPlaneOffset
        | PartFeatureKind::WorkPlaneParallelThroughPoint
        | PartFeatureKind::WorkPlaneThroughThreePoints
        | PartFeatureKind::WorkPlaneLineThroughPoint
        | PartFeatureKind::WorkPlaneNormalToAxis
        | PartFeatureKind::WorkPlaneAtAngleAboutAxis
        | PartFeatureKind::WorkPlaneThroughTwoAxes
        | PartFeatureKind::WorkAxisLine
        | PartFeatureKind::WorkAxisThroughPoints
        | PartFeatureKind::WorkPointCoordinates
        | PartFeatureKind::WorkPointAtReference => hydrate_datum_edit(kind, def, doc),
    }
}

fn hydrate_solid_edit(
    kind: PartFeatureKind,
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let params = doc.parameters();
    match (kind, def) {
        (PartFeatureKind::Extrude, PartFeatureDefinition::SketchPrism(d)) => {
            extrude::hydrate_edit(d, params)
        }
        (PartFeatureKind::Revolve, PartFeatureDefinition::SketchRevolve(d)) => {
            revolve::hydrate_edit(d, params)
        }
        (PartFeatureKind::Sweep, PartFeatureDefinition::SketchSweep(d)) => {
            sweep::hydrate_edit(d, params)
        }
        (PartFeatureKind::Loft, PartFeatureDefinition::SketchLoft(d)) => loft::hydrate_edit(d),
        (PartFeatureKind::Fillet, PartFeatureDefinition::Fillet(d)) => {
            fillet::hydrate_edit(d, params)
        }
        (PartFeatureKind::Chamfer, PartFeatureDefinition::Chamfer(d)) => {
            chamfer::hydrate_edit(d, params)
        }
        (PartFeatureKind::Hole, PartFeatureDefinition::Hole(d)) => hole::hydrate_edit(d, params),
        (PartFeatureKind::Shell, PartFeatureDefinition::Shell(d)) => shell::hydrate_edit(d, params),
        (PartFeatureKind::MoveBody, PartFeatureDefinition::MoveBody(d)) => {
            move_body::hydrate_edit(d, params)
        }
        (PartFeatureKind::DeleteBody, PartFeatureDefinition::DeleteBody(d)) => {
            delete_body::hydrate_edit(d)
        }
        (PartFeatureKind::RectangularPattern, PartFeatureDefinition::RectangularPattern(d)) => {
            rectangular_pattern::hydrate_edit(d)
        }
        (PartFeatureKind::CircularPattern, PartFeatureDefinition::CircularPattern(d)) => {
            circular_pattern::hydrate_edit(d, params)
        }
        (PartFeatureKind::Mirror, PartFeatureDefinition::Mirror(d)) => mirror::hydrate_edit(d),
        _ => InitialPanelValues::new(),
    }
}

fn hydrate_datum_edit(
    kind: PartFeatureKind,
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let params = doc.parameters();
    match (kind, def) {
        (PartFeatureKind::WorkPlaneOffset, PartFeatureDefinition::Offset { base, distance }) => {
            work_plane::hydrate_offset(base, *distance, params)
        }
        (
            PartFeatureKind::WorkPlaneParallelThroughPoint,
            PartFeatureDefinition::ParallelThroughPoint(d),
        ) => work_plane::hydrate_parallel(d),
        (
            PartFeatureKind::WorkPlaneThroughThreePoints,
            PartFeatureDefinition::ThroughThreePoints(pts),
        ) => work_plane::hydrate_three_points(pts),
        (
            PartFeatureKind::WorkPlaneLineThroughPoint,
            PartFeatureDefinition::LineThroughPoint(d),
        )
        | (PartFeatureKind::WorkPlaneNormalToAxis, PartFeatureDefinition::NormalToAxis(d)) => {
            work_plane::hydrate_line_point(d)
        }
        (
            PartFeatureKind::WorkPlaneAtAngleAboutAxis,
            PartFeatureDefinition::AtAngleAboutAxis(d),
        ) => work_plane::hydrate_angle_axis(d, params),
        (PartFeatureKind::WorkPlaneThroughTwoAxes, PartFeatureDefinition::ThroughTwoAxes(axes)) => {
            work_plane::hydrate_two_axes(axes)
        }
        (PartFeatureKind::WorkAxisLine, PartFeatureDefinition::Axis(d)) => {
            work_axis::hydrate_line(d)
        }
        (PartFeatureKind::WorkAxisThroughPoints, PartFeatureDefinition::AxisThroughPoints(d)) => {
            work_axis::hydrate_through_points(d)
        }
        (PartFeatureKind::WorkPointCoordinates, PartFeatureDefinition::Point(coords)) => {
            work_point::hydrate_coordinates(coords, params)
        }
        (PartFeatureKind::WorkPointAtReference, PartFeatureDefinition::PointAtReference(r)) => {
            work_point::hydrate_at_reference(*r)
        }
        _ => InitialPanelValues::new(),
    }
}
