// SPDX-License-Identifier: GPL-2.0-only
//! Stateful headless `InteractiveTool` shared by all vertical Part `FeatureSlice` modules.

use crate::features::spec::{FieldBlueprint, InitialPanelValues, PartSliceSpec, build_panel};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolPick, ToolStepOutcome, collect_selected_tags,
};
use oblikovati_foundation::{Diagnostic, Dimension, Quantity, Severity};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// Stateful headless [`InteractiveTool`] shared by all Part vertical feature slices.
pub(crate) struct PartInteractiveTool {
    spec: &'static PartSliceSpec,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
    picks: Vec<String>,
    parameters: ParameterSheet,
    dim_focused: bool,
    step_prompt: String,
}

impl PartInteractiveTool {
    pub(crate) fn new(
        spec: &'static PartSliceSpec,
        mode: ToolLaunchMode,
        initial: InitialPanelValues,
        parameters: ParameterSheet,
    ) -> Self {
        let picks = collect_selected_tags(&initial);
        Self {
            spec,
            mode,
            values: initial,
            picks,
            parameters,
            dim_focused: false,
            step_prompt: spec.meta.prompt.into(),
        }
    }

    fn all_fields(&self) -> impl Iterator<Item = FieldBlueprint> + '_ {
        self.spec
            .sections
            .iter()
            .flat_map(|s| s.fields.iter().copied())
    }

    fn find_field(&self, field_id: &str) -> Option<FieldBlueprint> {
        self.all_fields()
            .find(|field| field_name(*field) == field_id)
    }

    fn next_selector_id(&self) -> Option<&'static str> {
        let mut fallback = None;
        for (id, min, max) in self.all_fields().filter_map(selector_bounds) {
            let count = self.selection_len(id);
            if count < min {
                return Some(id);
            }
            if fallback.is_none() && max.is_none_or(|limit| count < limit) {
                fallback = Some(id);
            }
        }
        fallback
    }

    fn selection_len(&self, id: &str) -> usize {
        match self.values.get(id) {
            Some(PanelValue::Selection(items)) => items.len(),
            _ => 0,
        }
    }

    fn record_pick(&mut self, tag: String) -> ToolStepOutcome {
        self.picks.push(tag.clone());
        if let Some(sel_id) = self.next_selector_id() {
            let entry = self
                .values
                .entry(sel_id.into())
                .or_insert_with(|| PanelValue::Selection(Vec::new()));
            if let PanelValue::Selection(items) = entry {
                items.push(tag);
            }
        }
        self.dim_focused = self.spec.meta.supports_dim_input;
        self.step_prompt = format!("{} (selected: {})", self.spec.meta.prompt, self.picks.len());
        self.continue_with("Recorded Part selection")
    }

    fn set_primary_value(&mut self, value: f64) -> ToolStepOutcome {
        if !value.is_finite() || (self.spec.require_positive_primary && value <= 0.0) {
            let msg = if self.spec.require_positive_primary {
                "numeric magnitude must be finite and strictly positive"
            } else {
                "numeric parameter must be finite"
            };
            return ToolStepOutcome::Rejected { reason: msg.into() };
        }
        let Some(id) = self.spec.primary_quantity_id else {
            return self.record_pick(format!("value:{value}"));
        };
        let formatted = format!("{value}");
        self.values
            .insert(id.into(), PanelValue::Expression(formatted.clone()));
        self.dim_focused = self.spec.meta.supports_dim_input;
        self.step_prompt = format!("{} ({id}={formatted})", self.spec.meta.prompt);
        self.continue_with(&format!("Updated {id} to {formatted}"))
    }

    fn handle_keyword(&mut self, word: &str) -> ToolStepOutcome {
        if word.eq_ignore_ascii_case("DONE") || word.eq_ignore_ascii_case("OK") {
            return self.on_enter();
        }
        let Some(matched) = self
            .spec
            .meta
            .options
            .iter()
            .copied()
            .find(|opt| opt.eq_ignore_ascii_case(word))
        else {
            return ToolStepOutcome::Rejected {
                reason: format!("unknown option {word:?} for {}", self.spec.meta.command_id),
            };
        };
        self.apply_option_keyword(matched);
        self.step_prompt = format!("{} [{matched}]", self.spec.meta.prompt);
        self.continue_with(&format!("Selected option {matched}"))
    }

    fn apply_option_keyword(&mut self, option: &str) {
        let hit = self
            .all_fields()
            .find_map(|field| match_choice_option(field, option));
        if let Some((id, choice)) = hit {
            self.values
                .insert(id.into(), PanelValue::Choice(choice.into()));
        }
    }

    fn continue_with(&self, message: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.step_prompt.clone(),
            message: Some(message.into()),
        }
    }

    fn field_quantity_error(&self, field: FieldBlueprint) -> Option<String> {
        let (id, dimension, positive_field) = match field {
            FieldBlueprint::Quantity { id, dimension, .. } => (id, dimension, false),
            FieldBlueprint::PositiveQuantity { id, dimension, .. } => (id, dimension, true),
            _ => return None,
        };
        self.quantity_error(id, dimension, positive_field)
    }

    fn quantity_error(
        &self,
        id: &str,
        expected: Dimension,
        positive_field: bool,
    ) -> Option<String> {
        let val = self.values.get(id)?;
        let (dim, require_positive) = self.effective_quantity_rule(id, expected, positive_field);
        validate_quantity_value(id, val, dim, &self.parameters, require_positive)
    }

    fn effective_quantity_rule(
        &self,
        id: &str,
        declared_dim: Dimension,
        positive_field: bool,
    ) -> (Dimension, bool) {
        if self.spec.meta.command_id == "Modify.DirectEdit" && id == "value" {
            return direct_edit_value_rule(&self.values);
        }
        let require_positive = positive_field
            || (self.spec.primary_quantity_id == Some(id) && self.spec.require_positive_primary);
        (declared_dim, require_positive)
    }

    fn enter_rejection(&self) -> Option<String> {
        if self.picks.len() < self.spec.meta.min_picks {
            return Some(format!(
                "{} requires at least {} selection(s)",
                self.spec.meta.command_id, self.spec.meta.min_picks
            ));
        }
        (!self.panel_spec().is_valid())
            .then(|| format!("complete required inputs for {}", self.spec.meta.label))
    }
}

impl InteractiveTool for PartInteractiveTool {
    fn command_id(&self) -> &str {
        self.spec.meta.command_id
    }

    fn prompt(&self) -> &str {
        &self.step_prompt
    }

    fn options(&self) -> &[&str] {
        self.spec.meta.options
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let mut panel = build_panel(self.spec, self.mode, &self.values);
        if self.spec.meta.command_id == "Modify.DirectEdit" {
            apply_direct_edit_dimension(&mut panel, &self.values);
        }
        for reason in self
            .all_fields()
            .filter_map(|f| self.field_quantity_error(f))
        {
            panel
                .diagnostics
                .push(Diagnostic::new(Severity::Error, "P006", reason));
        }
        panel
    }

    fn dimension_input_focused(&self) -> bool {
        self.dim_focused
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        self.values.clone()
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        let tag = match pick {
            ToolPick::Point2D([x, y]) => format!("pt2:{x:.3},{y:.3}"),
            ToolPick::Point3D([x, y, z]) => format!("pt3:{x:.3},{y:.3},{z:.3}"),
            ToolPick::Entity { id, role } => format!("{role}:{id}"),
        };
        self.record_pick(tag)
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        let Some(field) = self.find_field(field_id) else {
            return ToolStepOutcome::Rejected {
                reason: format!("field {field_id} is not declared on {}", self.command_id()),
            };
        };
        if !value_matches_field(field, &value) {
            return ToolStepOutcome::Rejected {
                reason: format!("invalid value for panel field {field_id}"),
            };
        }
        self.values.insert(field_id.into(), value);
        self.picks = collect_selected_tags(&self.values);
        if let Some(reason) = self.field_quantity_error(field) {
            return ToolStepOutcome::Rejected { reason };
        }
        self.continue_with(&format!("Updated {field_id}"))
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(c) => self.on_viewport_pick(ToolPick::Point3D([c.x, c.y, c.z])),
            CommandToken::Value(v) => self.set_primary_value(*v),
            CommandToken::Keyword(word) => self.handle_keyword(word),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if let Some(reason) = self.enter_rejection() {
            return ToolStepOutcome::Rejected { reason };
        }
        self.dim_focused = false;
        let verb = match self.mode {
            ToolLaunchMode::Create => "Created",
            ToolLaunchMode::Edit { .. } => "Updated",
        };
        ToolStepOutcome::Committed {
            message: format!("{verb} {}", self.spec.meta.label),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        self.dim_focused = false;
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", self.spec.meta.label),
        }
    }
}

fn selector_bounds(field: FieldBlueprint) -> Option<(&'static str, usize, Option<usize>)> {
    match field {
        FieldBlueprint::Selector {
            id,
            min_count,
            max_count,
            ..
        } => Some((id, min_count, max_count)),
        _ => None,
    }
}

fn match_choice_option(
    field: FieldBlueprint,
    option: &str,
) -> Option<(&'static str, &'static str)> {
    let FieldBlueprint::Choice { id, options, .. } = field else {
        return None;
    };
    options
        .iter()
        .copied()
        .find(|o| o.eq_ignore_ascii_case(option))
        .map(|choice| (id, choice))
}

fn field_name(field: FieldBlueprint) -> &'static str {
    match field {
        FieldBlueprint::Selector { id, .. }
        | FieldBlueprint::Quantity { id, .. }
        | FieldBlueprint::PositiveQuantity { id, .. }
        | FieldBlueprint::Choice { id, .. }
        | FieldBlueprint::Toggle { id, .. } => id,
    }
}

fn value_matches_field(field: FieldBlueprint, value: &PanelValue) -> bool {
    match (field, value) {
        (FieldBlueprint::Selector { .. }, PanelValue::Selection(_))
        | (
            FieldBlueprint::Quantity { .. } | FieldBlueprint::PositiveQuantity { .. },
            PanelValue::Expression(_) | PanelValue::Quantity(_),
        )
        | (FieldBlueprint::Toggle { .. }, PanelValue::Toggle(_)) => true,
        (FieldBlueprint::Choice { options, .. }, PanelValue::Choice(choice)) => {
            options.iter().any(|opt| opt == choice)
        }
        _ => false,
    }
}

fn direct_edit_value_rule(values: &BTreeMap<String, PanelValue>) -> (Dimension, bool) {
    let mode = match values.get("mode") {
        Some(PanelValue::Choice(choice)) => choice.as_str(),
        _ => "Scale",
    };
    match mode {
        "Move" | "Size" => (Dimension::Length, false),
        "Rotate" => (Dimension::Angle, false),
        "Delete" => (Dimension::Unitless, false),
        _ => (Dimension::Unitless, true),
    }
}

fn apply_direct_edit_dimension(
    panel: &mut PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) {
    let (dim, _) = direct_edit_value_rule(values);
    for control in panel.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::QuantityInput { id, dimension, .. } = control
            && id == "value"
        {
            *dimension = dim;
        }
    }
}

pub(crate) fn register_one_factory<F>(
    repl: &mut oblikovati_command_core::CommandRepl,
    slice: crate::features::PartFeatureSlice,
    provider: std::rc::Rc<F>,
) where
    F: Fn() -> ParameterSheet + 'static,
{
    use oblikovati_command_core::CommandSlice;

    let Some(desc) = slice.command_descriptor().into_option() else {
        return;
    };
    repl.register_tool_factory(desc.id, move || {
        slice.start_tool_with_parameters(ToolLaunchMode::Create, provider())
    });
}

fn validate_quantity_value(
    id: &str,
    val: &PanelValue,
    expected: Dimension,
    parameters: &ParameterSheet,
    require_positive: bool,
) -> Option<String> {
    let (qty, raw) = match val {
        PanelValue::Quantity(q) => (Ok(*q), format!("{} ({:?})", q.value, q.dimension)),
        PanelValue::Expression(expr) => (eval_quantity_expression(parameters, expr), expr.clone()),
        _ => return None,
    };
    let ok = qty.is_ok_and(|q| {
        (q.dimension == expected || q.dimension == Dimension::Unitless)
            && q.value.is_finite()
            && (!require_positive || q.value > 0.0)
    });
    (!ok).then(|| quantity_value_error(id, &raw, expected, require_positive))
}

fn eval_quantity_expression(parameters: &ParameterSheet, raw: &str) -> Result<Quantity, ()> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(());
    }
    parameters.evaluate_expression(trimmed).map_err(|_| ())
}

fn quantity_value_error(
    id: &str,
    raw: &str,
    expected: Dimension,
    require_positive: bool,
) -> String {
    let constraint = if require_positive {
        "finite > 0"
    } else {
        "finite"
    };
    format!("field {id:?} got {raw:?}; expected {expected:?} quantity ({constraint})")
}
