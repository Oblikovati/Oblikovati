// SPDX-License-Identifier: GPL-2.0-only
//! Stateful headless `InteractiveTool` shared by all vertical Part `FeatureSlice` modules.

use crate::features::spec::{FieldBlueprint, InitialPanelValues, PartSliceSpec, build_panel};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
use oblikovati_foundation::{Diagnostic, Dimension, Severity, UnitsOfMeasure, unit_category};
use oblikovati_parameters::Expression;
use std::collections::BTreeMap;

/// Stateful headless [`InteractiveTool`] shared by all Part vertical feature slices.
pub(crate) struct PartInteractiveTool {
    spec: &'static PartSliceSpec,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
    picks: Vec<String>,
    dim_focused: bool,
    step_prompt: String,
}

impl PartInteractiveTool {
    pub(crate) fn new(
        spec: &'static PartSliceSpec,
        mode: ToolLaunchMode,
        initial: InitialPanelValues,
    ) -> Self {
        let picks = collect_selected_tags(&initial);
        Self {
            spec,
            mode,
            values: initial,
            picks,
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

    fn primary_quantity_error(&self) -> Option<String> {
        let id = self.spec.primary_quantity_id?;
        let val = self.values.get(id)?;
        validate_primary_value(id, val, self.spec.require_positive_primary)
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
        if let Some(reason) = self.primary_quantity_error() {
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
        if self.spec.primary_quantity_id == Some(field_id)
            && let Some(reason) = self.primary_quantity_error()
        {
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

fn collect_selected_tags(values: &BTreeMap<String, PanelValue>) -> Vec<String> {
    values
        .values()
        .filter_map(|v| match v {
            PanelValue::Selection(items) => Some(items.iter().cloned()),
            _ => None,
        })
        .flatten()
        .collect()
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
        | FieldBlueprint::Choice { id, .. }
        | FieldBlueprint::Toggle { id, .. } => id,
    }
}

fn value_matches_field(field: FieldBlueprint, value: &PanelValue) -> bool {
    match (field, value) {
        (FieldBlueprint::Selector { .. }, PanelValue::Selection(_))
        | (FieldBlueprint::Quantity { .. }, PanelValue::Expression(_) | PanelValue::Quantity(_))
        | (FieldBlueprint::Toggle { .. }, PanelValue::Toggle(_)) => true,
        (FieldBlueprint::Choice { options, .. }, PanelValue::Choice(choice)) => {
            options.iter().any(|opt| opt == choice)
        }
        _ => false,
    }
}

enum PrimaryEval {
    Value(f64),
    UnboundReference,
    Invalid,
}

fn validate_primary_value(id: &str, val: &PanelValue, require_positive: bool) -> Option<String> {
    let (eval, raw) = match val {
        PanelValue::Quantity(q) => (PrimaryEval::Value(q.value), q.value.to_string()),
        PanelValue::Expression(expr) => (eval_primary_expression(expr), expr.clone()),
        _ => return None,
    };
    let ok = match eval {
        PrimaryEval::Value(v) => v.is_finite() && (!require_positive || v > 0.0),
        PrimaryEval::UnboundReference => true,
        PrimaryEval::Invalid => false,
    };
    (!ok).then(|| primary_value_error(id, &raw, require_positive))
}

fn eval_primary_expression(raw: &str) -> PrimaryEval {
    let units = UnitsOfMeasure::default();
    let trimmed = raw.trim();
    if let Ok(expr) = Expression::parse(trimmed, &units) {
        return eval_parsed_expression(&expr, false);
    }
    let Some((head, suffix)) = trimmed.rsplit_once(char::is_whitespace) else {
        return PrimaryEval::Invalid;
    };
    if unit_category(suffix).is_err() {
        return PrimaryEval::Invalid;
    }
    match Expression::parse(head.trim_end(), &units) {
        Ok(expr) => eval_parsed_expression(&expr, true),
        Err(_) => PrimaryEval::Invalid,
    }
}

fn eval_parsed_expression(expr: &Expression, require_unitless: bool) -> PrimaryEval {
    if !expr.references().is_empty() {
        return PrimaryEval::UnboundReference;
    }
    match expr.evaluate() {
        Ok(q) if !require_unitless || q.dimension == Dimension::Unitless => {
            PrimaryEval::Value(q.value)
        }
        _ => PrimaryEval::Invalid,
    }
}

fn primary_value_error(id: &str, raw: &str, require_positive: bool) -> String {
    let expected = if require_positive {
        "a finite value > 0"
    } else {
        "a finite value"
    };
    format!("field {id:?} got {raw:?}; expected {expected}")
}
