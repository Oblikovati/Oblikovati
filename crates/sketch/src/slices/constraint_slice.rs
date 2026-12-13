// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `CommandSlice` + `FeatureSlice` implementation for all 13 sketch constraints
//! and `GeneralDimension` (`Sketch.Dimension`, alias `DIM`), backed by real `PlanarConstraint`.

use super::{
    SketchConstraintKind, SketchEvalContext, SketchEvalOutput, constraint_meta::constraint_meta,
    tool_eval::solve_sketch_output,
};
use crate::sketch::{
    DistanceMeasure, LineContactSide, LineRelation, PlanarConstraint, SketchConstraintId,
    SketchEntityId, SketchError,
};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, FeatureSlice, InteractiveTool, PanelControlSpec, PanelSection,
    PanelValue, PropertyPanelSpec, RecipeCodec, SelectorKind, ShortcutChord, Surface,
    ToolLaunchMode, ToolPick, ToolStepOutcome, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, FeatureId};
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
}

pub(super) fn create_constraint_tool(
    kind: SketchConstraintKind,
    mode: ToolLaunchMode,
) -> Box<dyn InteractiveTool> {
    Box::new(SketchConstraintTool::new(kind, mode))
}

impl CommandSlice for SketchConstraintSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let meta = constraint_meta(self.kind);
        let mut desc = CommandDescriptor::builtin(meta.command_id, meta.label);
        desc.ribbon = PART_RIBBON;
        desc.tab = "Sketch".into();
        desc.category = "Constrain".into();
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
            default_chord: meta.default_chord.map(|raw| {
                ShortcutChord::parse(raw).expect("Sketch constraint default chord obeys ADR-0048")
            }),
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
        Surface::Provided(constraint_panel(self.kind, 0, "10 mm"))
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

fn constraint_panel(
    kind: SketchConstraintKind,
    selected_count: usize,
    expr: &str,
) -> PropertyPanelSpec {
    let meta = constraint_meta(kind);
    let mut spec = PropertyPanelSpec::new(meta.command_id, meta.label);
    spec.sections.push(PanelSection {
        id: "constraint_inputs".into(),
        title: meta.label.into(),
        collapsed: false,
        controls: constraint_controls(kind, meta.min_entities, selected_count, expr),
    });
    spec.validate();
    spec
}

fn constraint_controls(
    kind: SketchConstraintKind,
    min_count: usize,
    selected_count: usize,
    expr: &str,
) -> Vec<PanelControlSpec> {
    let mut controls = vec![entity_selector(min_count, selected_count)];
    if kind == SketchConstraintKind::GeneralDimension {
        controls.push(dimension_input(expr));
    }
    controls
}

fn entity_selector(min_count: usize, selected_count: usize) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: "entities".into(),
        label: "Entities".into(),
        kind: SelectorKind::SketchEntity,
        min_count,
        max_count: Some(min_count.max(2)),
        selected_count,
    }
}

fn dimension_input(expr: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: "value".into(),
        label: "Dimension".into(),
        dimension: Dimension::Length,
        expression: expr.into(),
        parameter_menu: true,
    }
}

struct SketchConstraintTool {
    kind: SketchConstraintKind,
    mode: ToolLaunchMode,
    selected_count: usize,
    value_expr: String,
    dim_focused: bool,
}

impl SketchConstraintTool {
    fn new(kind: SketchConstraintKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            mode,
            selected_count: 0,
            value_expr: "10 mm".into(),
            dim_focused: false,
        }
    }

    fn continue_step(&self, message: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(message.into()),
        }
    }
}

impl InteractiveTool for SketchConstraintTool {
    fn command_id(&self) -> &str {
        constraint_meta(self.kind).command_id
    }

    fn prompt(&self) -> &str {
        "Select sketch entities to constrain"
    }

    fn options(&self) -> &[&str] {
        &["Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        constraint_panel(self.kind, self.selected_count, &self.value_expr)
    }

    fn dimension_input_focused(&self) -> bool {
        self.dim_focused
    }

    fn on_viewport_pick(&mut self, _pick: ToolPick) -> ToolStepOutcome {
        self.selected_count += 1;
        if self.kind == SketchConstraintKind::GeneralDimension && self.selected_count >= 2 {
            self.dim_focused = true;
        }
        self.continue_step("Selected sketch entity for constraint")
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match (field_id, value) {
            ("entities", PanelValue::Selection(ids)) => {
                self.selected_count = ids.len();
                self.dim_focused =
                    self.kind == SketchConstraintKind::GeneralDimension && self.selected_count >= 2;
                self.continue_step("Updated constraint selection")
            }
            ("value", PanelValue::Expression(expr))
                if self.kind == SketchConstraintKind::GeneralDimension =>
            {
                self.value_expr = expr;
                self.dim_focused = true;
                self.continue_step("Updated dimension value")
            }
            _ => ToolStepOutcome::Rejected {
                reason: format!("unsupported constraint field {field_id}"),
            },
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Value(v)
                if *v > 0.0
                    && v.is_finite()
                    && self.kind == SketchConstraintKind::GeneralDimension =>
            {
                self.value_expr = format!("{v} mm");
                self.dim_focused = true;
                self.continue_step("Updated dimension expression")
            }
            CommandToken::Keyword(w) if w.eq_ignore_ascii_case("DONE") => self.on_enter(),
            _ => ToolStepOutcome::Rejected {
                reason: "expected positive dimension value or Done".into(),
            },
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if !self.panel_spec().is_valid() {
            return ToolStepOutcome::Rejected {
                reason: "select required sketch entities before applying constraint".into(),
            };
        }
        self.dim_focused = false;
        let verb = match self.mode {
            ToolLaunchMode::Create => "Applied",
            ToolLaunchMode::Edit { .. } => "Updated",
        };
        ToolStepOutcome::Committed {
            message: format!("{verb} {}", constraint_meta(self.kind).label),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        self.dim_focused = false;
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", constraint_meta(self.kind).label),
        }
    }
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
