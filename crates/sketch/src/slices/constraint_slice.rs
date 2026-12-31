// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `CommandSlice` + `FeatureSlice` implementation for all 13 sketch constraints
//! and `GeneralDimension` (`Sketch.Dimension`, alias `DIM`), backed by real `PlanarConstraint`.

use super::{
    SketchConstraintKind, SketchEvalContext, SketchEvalOutput, constraint_meta::constraint_meta,
    constraint_session::create_constraint_tool, tool_eval::solve_sketch_output,
};
use crate::sketch::{
    DistanceMeasure, LineContactSide, LineRelation, PlanarConstraint, SketchConstraintId,
    SketchEntityId, SketchError,
};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, FeatureSlice, InteractiveTool, PropertyPanelSpec, RecipeCodec, ShortcutChord,
    Surface, ToolLaunchMode, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId};
use serde::{Deserialize, Serialize};

/// Typed recipe for applying one [`SketchConstraintKind`] vertical slice to [`crate::Sketch2D`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchConstraintRecipe {
    pub kind: SketchConstraintKind,
    pub first_id: u64,
    pub second_id: u64,
    pub third_id: Option<u64>,
    pub fix_position: Option<[f64; 2]>,
    pub parameter_id: Option<u64>,
}

/// Exhaustive vertical feature slice for one [`SketchConstraintKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchConstraintSlice {
    kind: SketchConstraintKind,
}

impl SketchConstraintSlice {
    /// Construct the vertical slice for `kind`.
    ///
    /// # Example
    /// ```no_run
    /// let slice = oblikovati_sketch::SketchConstraintSlice::new(oblikovati_sketch::SketchConstraintKind::Horizontal); assert_eq!(slice.kind(), oblikovati_sketch::SketchConstraintKind::Horizontal);
    /// ```
    pub const fn new(kind: SketchConstraintKind) -> Self {
        Self { kind }
    }

    /// Return the underlying [`SketchConstraintKind`].
    ///
    /// # Example
    /// ```no_run
    /// let slice = oblikovati_sketch::SketchConstraintSlice::new(oblikovati_sketch::SketchConstraintKind::Vertical); assert_eq!(slice.kind(), oblikovati_sketch::SketchConstraintKind::Vertical);
    /// ```
    pub const fn kind(&self) -> SketchConstraintKind {
        self.kind
    }

    /// The name of the undo step of this tool, which the history shows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchConstraintKind, SketchConstraintSlice};
    /// let parallel = SketchConstraintSlice::new(SketchConstraintKind::Parallel);
    /// assert_eq!(parallel.undo_step_name(), "Create Parallel Constraint");
    /// ```
    pub fn undo_step_name(&self) -> String {
        format!("Create {}", constraint_meta(self.kind).label)
    }

    /// True for the relations that can hold a point. Their tools select the end of a line when
    /// the click is on it; the other tools select the line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchConstraintKind, SketchConstraintSlice};
    /// assert!(SketchConstraintSlice::new(SketchConstraintKind::Coincident).relates_points());
    /// assert!(!SketchConstraintSlice::new(SketchConstraintKind::Tangent).relates_points());
    /// ```
    pub const fn relates_points(&self) -> bool {
        matches!(
            self.kind,
            SketchConstraintKind::Coincident
                | SketchConstraintKind::Fix
                | SketchConstraintKind::Horizontal
                | SketchConstraintKind::Vertical
                | SketchConstraintKind::Symmetric
                | SketchConstraintKind::GeneralDimension
        )
    }

    /// True for the relations that give the handle of a spline a direction.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchConstraintKind, SketchConstraintSlice};
    /// assert!(SketchConstraintSlice::new(SketchConstraintKind::Horizontal).relates_handles());
    /// assert!(!SketchConstraintSlice::new(SketchConstraintKind::Fix).relates_handles());
    /// ```
    pub const fn relates_handles(&self) -> bool {
        matches!(
            self.kind,
            SketchConstraintKind::Horizontal | SketchConstraintKind::Vertical
        )
    }
}

impl CommandSlice for SketchConstraintSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let meta = constraint_meta(self.kind);
        let mut desc = CommandDescriptor::builtin(meta.command_id, meta.label);
        desc.ribbon = PART_RIBBON;
        desc.tab = "Sketch".into();
        desc.category = if self.kind == SketchConstraintKind::Perpendicular {
            "Sketch > Constrain > Perpendicular".into()
        } else {
            "Constrain".into()
        };
        desc.alias = meta.aliases.first().copied().unwrap_or_default().into();
        desc.button_style = LARGE_ICON_BUTTON;
        desc.availability = CommandAvailability::RequiresEnvironment(SKETCH_ENVIRONMENT);
        desc.tooltip_title = meta.label.into();
        desc.keywords = constraint_keywords(meta.label, meta.primary_word);
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = constraint_meta(self.kind);
        Surface::Provided(vec![BindableOperation {
            operation_id: meta.command_id.into(),
            command_id: meta.command_id.into(),
            display_name: meta.label.into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: meta
                .default_chord
                .and_then(|raw| ShortcutChord::parse(raw).ok()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        let meta = constraint_meta(self.kind);
        Surface::Provided(CommandBarGrammar {
            primary_word: meta.primary_word.into(),
            aliases: meta.aliases.iter().map(|s| (*s).into()).collect(),
            syntax: format!("{} <entity1> [entity2]", meta.primary_word),
            prompt_options: vec!["Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let tool = create_constraint_tool(self.kind, ToolLaunchMode::Create);
        Surface::Provided(tool.panel_spec())
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(create_constraint_tool(self.kind, mode))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        let meta = constraint_meta(self.kind);
        Surface::Provided(vec![WireEndpoint::host_command(
            meta.wire_method,
            meta.label,
        )])
    }
}

impl FeatureSlice for SketchConstraintSlice {
    type Recipe = SketchConstraintRecipe;
    type EvalContext<'a> = SketchEvalContext<'a>;
    type EvalOutput = SketchEvalOutput;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(RecipeCodec {
            section: "sketchConstraint",
            schema_version: 1,
            encode: encode_constraint,
            decode: decode_constraint,
        })
    }

    fn evaluate(
        &self,
        feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        if recipe.kind != self.kind {
            return Surface::Provided(Err(DomainError::Validation {
                subject: "sketchConstraint.kind".into(),
                expected: format!("{:?}", self.kind),
            }));
        }
        Surface::Provided(evaluate_constraint(feature_id, recipe, ctx))
    }
}

fn constraint_keywords(label: &str, word: &str) -> Vec<String> {
    vec![
        "sketch".into(),
        "constrain".into(),
        label.to_ascii_lowercase(),
        word.to_ascii_lowercase(),
    ]
}

fn next_constraint_id(sketch: &crate::sketch::Sketch2D) -> SketchConstraintId {
    let max_id = sketch
        .constraints()
        .iter()
        .map(|c| c.id.0)
        .max()
        .unwrap_or(0);
    SketchConstraintId(max_id + 1)
}

fn evaluate_constraint(
    feature_id: FeatureId,
    recipe: &SketchConstraintRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<SketchEvalOutput, DomainError> {
    let cid = next_constraint_id(ctx.sketch);
    let relation = build_planar_constraint(recipe).map_err(SketchError::into_domain_error)?;
    ctx.sketch
        .add_constraint(cid, relation)
        .map_err(SketchError::into_domain_error)?;
    solve_sketch_output(feature_id, ctx, (Vec::new(), vec![cid.0]))
}

fn line_rel(a: SketchEntityId, b: SketchEntityId, relation: LineRelation) -> PlanarConstraint {
    PlanarConstraint::Lines {
        lines: [a, b],
        relation,
    }
}

fn build_planar_constraint(r: &SketchConstraintRecipe) -> Result<PlanarConstraint, SketchError> {
    use SketchConstraintKind as K;
    let (a, b) = (SketchEntityId(r.first_id), SketchEntityId(r.second_id));
    match r.kind {
        K::Coincident => Ok(PlanarConstraint::Coincident { points: [a, b] }),
        K::Collinear => Ok(line_rel(a, b, LineRelation::Collinear)),
        K::Concentric => Ok(PlanarConstraint::Concentric { curves: [a, b] }),
        K::Equal => Ok(line_rel(a, b, LineRelation::EqualLength)),
        K::Fix => Ok(PlanarConstraint::Fix {
            point: a,
            position: r.fix_position.unwrap_or([0.0; 2]),
        }),
        _ => build_orientation_or_dim(r, a, b),
    }
}

fn build_orientation_or_dim(
    r: &SketchConstraintRecipe,
    a: SketchEntityId,
    b: SketchEntityId,
) -> Result<PlanarConstraint, SketchError> {
    use SketchConstraintKind as K;
    match r.kind {
        K::Horizontal if a == b => Ok(PlanarConstraint::LineHorizontal { line: a }),
        K::Horizontal => Ok(PlanarConstraint::Horizontal { points: [a, b] }),
        K::Vertical if a == b => Ok(PlanarConstraint::LineVertical { line: a }),
        K::Vertical => Ok(PlanarConstraint::Vertical { points: [a, b] }),
        K::Parallel => Ok(line_rel(a, b, LineRelation::Parallel)),
        K::Perpendicular => Ok(line_rel(a, b, LineRelation::Perpendicular)),
        _ => build_advanced_constraint(r, a, b),
    }
}

fn build_advanced_constraint(
    r: &SketchConstraintRecipe,
    a: SketchEntityId,
    b: SketchEntityId,
) -> Result<PlanarConstraint, SketchError> {
    use SketchConstraintKind as K;
    match r.kind {
        K::Tangent => Ok(PlanarConstraint::LineTangent {
            line: a,
            curve: b,
            side: LineContactSide::Left,
        }),
        K::Symmetric => build_symmetric(a, b, r.third_id),
        K::Smooth => Ok(PlanarConstraint::Smooth { curves: [a, b] }),
        K::GeneralDimension => build_distance(a, b, r.parameter_id),
        _ => Err(SketchError::Definition(
            "unreachable constraint kind".into(),
        )),
    }
}

fn build_symmetric(
    a: SketchEntityId,
    b: SketchEntityId,
    axis: Option<u64>,
) -> Result<PlanarConstraint, SketchError> {
    let axis = axis.ok_or_else(|| {
        SketchError::Definition("Symmetric constraint requires third_id symmetry axis".into())
    })?;
    Ok(PlanarConstraint::Symmetric {
        elements: [a, b],
        axis: SketchEntityId(axis),
    })
}

fn build_distance(
    a: SketchEntityId,
    b: SketchEntityId,
    parameter: Option<u64>,
) -> Result<PlanarConstraint, SketchError> {
    let parameter = parameter.ok_or_else(|| {
        SketchError::Definition("GeneralDimension requires a bound parameter_id".into())
    })?;
    Ok(PlanarConstraint::Distance {
        points: [a, b],
        measure: DistanceMeasure::Aligned,
        parameter,
    })
}

fn encode_constraint(recipe: &SketchConstraintRecipe) -> Result<Vec<u8>, DomainError> {
    serde_json::to_vec(recipe).map_err(|err| DomainError::Validation {
        subject: "sketchConstraint.encode".into(),
        expected: err.to_string(),
    })
}

fn decode_constraint(bytes: &[u8]) -> Result<SketchConstraintRecipe, DomainError> {
    serde_json::from_slice(bytes).map_err(|err| DomainError::Validation {
        subject: "sketchConstraint.decode".into(),
        expected: err.to_string(),
    })
}
