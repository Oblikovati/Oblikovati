// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `CommandSlice` + `FeatureSlice` implementation for all 11 sketch constraints
//! and `GeneralDimension` (`Sketch.Dimension`, alias `DIM`).

use super::{
    SketchConstraintKind, SketchEvalContext, SketchEvalOutput, constraint_meta::constraint_meta,
};
use crate::{error::SketchError, sketch2d::SketchConstraint};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, FeatureSlice, InteractiveTool, PanelControlSpec, PanelSection,
    PanelValue, PropertyPanelSpec, RecipeCodec, SelectorKind, ShortcutChord, Surface,
    ToolLaunchMode, ToolPick, ToolStepOutcome, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, FeatureId};
use serde::{Deserialize, Serialize};

/// Typed recipe for applying one [`SketchConstraintKind`] vertical slice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchConstraintRecipe {
    pub kind: SketchConstraintKind,
    pub first_id: u64,
    pub second_id: u64,
    pub fix_position: Option<[f64; 2]>,
    pub value: f64,
    pub parameter_id: Option<u64>,
    pub driven: bool,
}

/// Exhaustive vertical feature slice for one [`SketchConstraintKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchConstraintSlice {
    kind: SketchConstraintKind,
}

impl SketchConstraintSlice {
    /// Construct the vertical slice for `kind`.
    pub const fn new(kind: SketchConstraintKind) -> Self {
        Self { kind }
    }

    /// Return the underlying [`SketchConstraintKind`].
    pub const fn kind(&self) -> SketchConstraintKind {
        self.kind
    }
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
            default_chord: meta
                .default_chord
                .map(|raw| ShortcutChord::parse(raw).expect("valid constraint chord")),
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
        Surface::Provided(Box::new(SketchConstraintTool::new(self.kind, mode)))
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

fn evaluate_constraint(
    feature_id: FeatureId,
    recipe: &SketchConstraintRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<SketchEvalOutput, DomainError> {
    let cid = ctx.sketch.allocate_id();
    ctx.sketch.add_constraint(build_constraint(cid, recipe));
    let solve_report = ctx
        .sketch
        .solve(ctx.parameters)
        .map_err(SketchError::into_domain_error)?;
    Ok(SketchEvalOutput {
        feature_id,
        created_entity_ids: Vec::new(),
        created_constraint_ids: vec![cid],
        solve_report,
    })
}

fn build_constraint(id: u64, r: &SketchConstraintRecipe) -> SketchConstraint {
    use SketchConstraintKind as K;
    let (a, b) = (r.first_id, r.second_id);
    match r.kind {
        K::Coincident => SketchConstraint::Coincident {
            id,
            first_point: a,
            second_point: b,
        },
        K::Collinear => SketchConstraint::Collinear {
            id,
            first_line: a,
            second_line: b,
        },
        K::Concentric | K::Equal | K::Fix => build_concentric_equal_fix(id, r),
        _ => build_orientation_or_dim(id, r),
    }
}

fn build_concentric_equal_fix(id: u64, r: &SketchConstraintRecipe) -> SketchConstraint {
    let (a, b) = (r.first_id, r.second_id);
    match r.kind {
        SketchConstraintKind::Concentric => SketchConstraint::Concentric {
            id,
            first_curve: a,
            second_curve: b,
        },
        SketchConstraintKind::Equal => SketchConstraint::Equal {
            id,
            first_entity: a,
            second_entity: b,
        },
        _ => SketchConstraint::Fix {
            id,
            point: a,
            position: r.fix_position.unwrap_or([0.0; 2]),
        },
    }
}

fn build_orientation_or_dim(id: u64, r: &SketchConstraintRecipe) -> SketchConstraint {
    use SketchConstraintKind as K;
    let (a, b) = (r.first_id, r.second_id);
    match r.kind {
        K::Horizontal => SketchConstraint::Horizontal {
            id,
            first_point: a,
            second_point: b,
        },
        K::Vertical => SketchConstraint::Vertical {
            id,
            first_point: a,
            second_point: b,
        },
        K::Parallel | K::Perpendicular | K::Tangent => build_line_constraint(id, r),
        _ => build_distance_constraint(id, r),
    }
}

fn build_line_constraint(id: u64, r: &SketchConstraintRecipe) -> SketchConstraint {
    let (a, b) = (r.first_id, r.second_id);
    match r.kind {
        SketchConstraintKind::Parallel => SketchConstraint::Parallel {
            id,
            first_line: a,
            second_line: b,
        },
        SketchConstraintKind::Perpendicular => SketchConstraint::Perpendicular {
            id,
            first_line: a,
            second_line: b,
        },
        _ => SketchConstraint::Tangent {
            id,
            line: a,
            circle: b,
        },
    }
}

fn build_distance_constraint(id: u64, r: &SketchConstraintRecipe) -> SketchConstraint {
    SketchConstraint::DistanceDimension {
        id,
        first_point: r.first_id,
        second_point: r.second_id,
        value: r.value,
        parameter_id: r.parameter_id,
        driven: r.driven,
    }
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
        controls: constraint_controls(kind, selected_count, expr),
    });
    spec.validate();
    spec
}

fn constraint_controls(
    kind: SketchConstraintKind,
    selected_count: usize,
    expr: &str,
) -> Vec<PanelControlSpec> {
    let min_count = if kind == SketchConstraintKind::Fix {
        1
    } else {
        2
    };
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
        max_count: Some(2),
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
            ("value", PanelValue::Expression(expr)) => {
                self.value_expr = expr;
                self.dim_focused = self.kind == SketchConstraintKind::GeneralDimension;
                self.continue_step("Updated dimension value")
            }
            _ => ToolStepOutcome::Rejected {
                reason: format!("unsupported constraint field {field_id}"),
            },
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Value(v) if *v > 0.0 && v.is_finite() => {
                self.value_expr = format!("{v} mm");
                self.dim_focused = self.kind == SketchConstraintKind::GeneralDimension;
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
