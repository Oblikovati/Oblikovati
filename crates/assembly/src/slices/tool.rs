// SPDX-License-Identifier: GPL-2.0-only
//! Headless `InteractiveTool` shared across vertical Assembly command slices.

use crate::slices::spec::{AssemblySliceSpec, FieldBlueprint, FieldKind, build_panel};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
    ToolStepOutcome, collect_selected_tags,
};
use std::collections::BTreeMap;

/// Stateful headless [`InteractiveTool`] driving Assembly placement, edits, and loading commands.
pub(crate) struct AssemblyInteractiveTool {
    spec: &'static AssemblySliceSpec,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
    picks: Vec<String>,
    step_prompt: String,
}

impl AssemblyInteractiveTool {
    pub(crate) fn new(spec: &'static AssemblySliceSpec, mode: ToolLaunchMode) -> Self {
        Self {
            spec,
            mode,
            values: BTreeMap::new(),
            picks: Vec::new(),
            step_prompt: spec.meta.prompt.into(),
        }
    }

    fn all_fields(&self) -> impl Iterator<Item = FieldBlueprint> + '_ {
        self.spec
            .sections
            .iter()
            .flat_map(|s| s.fields.iter().copied())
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
        self.step_prompt = format!("{} (selected: {})", self.spec.meta.prompt, self.picks.len());
        self.continue_with("Recorded assembly selection")
    }

    fn has_unsatisfied_selector(&self) -> bool {
        self.all_fields()
            .filter_map(selector_bounds)
            .any(|(id, min, _)| self.selection_len(id) < min)
    }

    fn set_primary_value(&mut self, value: f64) -> ToolStepOutcome {
        if !value.is_finite() {
            return ToolStepOutcome::Rejected {
                reason: format!("numeric parameter must be finite, got {value}"),
            };
        }
        let formatted = format!("{value}");
        if let Some(id) = self.spec.primary_quantity_id {
            return self.set_quantity_field(id, formatted);
        }
        if self.has_unsatisfied_selector() {
            return self.record_pick(formatted);
        }
        if let Some(id) = self.next_required_text_id() {
            return self.set_text_field(id, formatted);
        }
        self.record_pick(format!("value:{value}"))
    }

    fn set_quantity_field(&mut self, id: &'static str, formatted: String) -> ToolStepOutcome {
        self.values
            .insert(id.into(), PanelValue::Expression(formatted.clone()));
        self.step_prompt = format!("{} ({id}={formatted})", self.spec.meta.prompt);
        self.continue_with(&format!("Updated {id} to {formatted}"))
    }

    fn handle_keyword(&mut self, word: &str) -> ToolStepOutcome {
        if word.eq_ignore_ascii_case("DONE") || word.eq_ignore_ascii_case("OK") {
            return self.on_enter();
        }
        if let Some(opt) = self.find_option(word) {
            return self.apply_option(opt);
        }
        if self.has_unsatisfied_selector() {
            return self.handle_selector_keyword(word);
        }
        if let Some(id) = self.next_required_text_id() {
            return self.set_text_field(id, word.to_owned());
        }
        ToolStepOutcome::Rejected {
            reason: format!("unknown option {word:?} for {}", self.spec.meta.command_id),
        }
    }

    fn handle_selector_keyword(&mut self, word: &str) -> ToolStepOutcome {
        if word.starts_with("occ:") || word.starts_with("doc:") {
            return self.record_pick(word.to_owned());
        }
        ToolStepOutcome::Rejected {
            reason: format!(
                "expected selection before option {word:?} for {}",
                self.spec.meta.command_id
            ),
        }
    }

    fn apply_option(&mut self, opt: &'static str) -> ToolStepOutcome {
        if opt.eq_ignore_ascii_case("GROUND") {
            self.values
                .insert("grounded".into(), PanelValue::Toggle(true));
        } else if matches!(opt, "ON" | "OFF") {
            self.apply_toggle_option(opt == "ON");
        }
        self.step_prompt = format!("{} [{opt}]", self.spec.meta.prompt);
        self.continue_with(&format!("Selected option {opt}"))
    }

    fn apply_toggle_option(&mut self, enabled: bool) {
        let key = match self.spec.meta.command_id {
            "Assembly.Ground" => Some("grounded"),
            "Assembly.Suppress" => Some("suppressed"),
            _ => None,
        };
        if let Some(id) = key {
            self.values.insert(id.into(), PanelValue::Toggle(enabled));
        }
    }

    fn find_option(&self, word: &str) -> Option<&'static str> {
        self.spec
            .meta
            .options
            .iter()
            .copied()
            .find(|o| o.eq_ignore_ascii_case(word))
    }

    fn next_required_text_id(&self) -> Option<&'static str> {
        if self.spec.primary_quantity_id.is_some() {
            return None;
        }
        self.all_fields().find_map(|f| match f.kind {
            FieldKind::Text(_, true) if self.text_is_empty(f.id) => Some(f.id),
            _ => None,
        })
    }

    fn text_is_empty(&self, id: &str) -> bool {
        match self.values.get(id) {
            Some(PanelValue::Text(s)) => s.trim().is_empty(),
            _ => true,
        }
    }

    fn set_text_field(&mut self, id: &'static str, text: String) -> ToolStepOutcome {
        self.values
            .insert(id.into(), PanelValue::Text(text.clone()));
        self.step_prompt = format!("{} ({id}={text})", self.spec.meta.prompt);
        self.continue_with(&format!("Updated {id} to {text}"))
    }

    fn reject_unknown_field(&self, field_id: &str, value: &PanelValue) -> ToolStepOutcome {
        let expected: Vec<&str> = self.all_fields().map(field_name).collect();
        ToolStepOutcome::Rejected {
            reason: format!(
                "unknown panel field {field_id:?} (value {value:?}): expected one of [{}]",
                expected.join(", ")
            ),
        }
    }

    fn continue_with(&self, message: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.step_prompt.clone(),
            message: Some(message.into()),
        }
    }
}

impl InteractiveTool for AssemblyInteractiveTool {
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
        build_panel(self.spec, self.mode, &self.values)
    }

    fn dimension_input_focused(&self) -> bool {
        self.spec.primary_quantity_id.is_some()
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
        let Some(field) = self.all_fields().find(|f| field_name(*f) == field_id) else {
            return self.reject_unknown_field(field_id, &value);
        };
        if !value_matches(field, &value) {
            let expected = expected_field_shape(field.kind);
            return ToolStepOutcome::Rejected {
                reason: format!(
                    "invalid value {value:?} for panel field {field_id:?}: expected {expected}"
                ),
            };
        }
        let is_selector = matches!(field.kind, FieldKind::Selector(..));
        self.values.insert(field_id.into(), value);
        if is_selector {
            self.picks = collect_selected_tags(&self.values);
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
        if self.picks.len() < self.spec.meta.min_picks || !self.panel_spec().is_valid() {
            return ToolStepOutcome::Rejected {
                reason: format!("complete required inputs for {}", self.spec.meta.label),
            };
        }
        ToolStepOutcome::Committed {
            message: format!("Committed {}", self.spec.meta.label),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", self.spec.meta.label),
        }
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        let mut out = self
            .all_fields()
            .filter_map(|f| default_commit_value(f).map(|v| (f.id.to_owned(), v)))
            .collect::<BTreeMap<_, _>>();
        for (id, value) in &self.values {
            out.insert(id.clone(), value.clone());
        }
        out
    }
}

fn selector_bounds(field: FieldBlueprint) -> Option<(&'static str, usize, Option<usize>)> {
    match field.kind {
        FieldKind::Selector(_, min_count, max_count) => Some((field.id, min_count, max_count)),
        _ => None,
    }
}

fn expected_field_shape(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Selector(..) => "PanelValue::Selection",
        FieldKind::Quantity(..) => "PanelValue::Expression or PanelValue::Quantity",
        FieldKind::Toggle(_) => "PanelValue::Toggle",
        FieldKind::Text(..) => "PanelValue::Text",
    }
}

fn field_name(field: FieldBlueprint) -> &'static str {
    field.id
}

fn default_commit_value(field: FieldBlueprint) -> Option<PanelValue> {
    match field.kind {
        FieldKind::Quantity(_, def) => Some(PanelValue::Expression(def.into())),
        FieldKind::Toggle(def) => Some(PanelValue::Toggle(def)),
        FieldKind::Text(def, _) => Some(PanelValue::Text(def.into())),
        FieldKind::Selector(..) => None,
    }
}

fn value_matches(field: FieldBlueprint, value: &PanelValue) -> bool {
    matches!(
        (field.kind, value),
        (FieldKind::Selector(..), PanelValue::Selection(_))
            | (
                FieldKind::Quantity(..),
                PanelValue::Expression(_) | PanelValue::Quantity(_)
            )
            | (FieldKind::Toggle(_), PanelValue::Toggle(_))
            | (FieldKind::Text(..), PanelValue::Text(_))
    )
}
