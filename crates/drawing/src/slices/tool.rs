// SPDX-License-Identifier: GPL-2.0-only
//! Headless `InteractiveTool` shared across vertical Drawing command slices.

use crate::slices::panel_rules;
use crate::slices::spec::{DrawingSliceSpec, FieldBlueprint, FieldKind, build_panel};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
use std::collections::BTreeMap;

/// Stateful headless [`InteractiveTool`] driving Drawing views, sheets, and annotations.
pub(crate) struct DrawingInteractiveTool {
    spec: &'static DrawingSliceSpec,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
    picks: Vec<String>,
    step_prompt: String,
}

impl DrawingInteractiveTool {
    pub(crate) fn new(spec: &'static DrawingSliceSpec, mode: ToolLaunchMode) -> Self {
        Self {
            spec,
            mode,
            values: BTreeMap::new(),
            picks: Vec::new(),
            step_prompt: spec.meta.prompt.into(),
        }
    }

    /// The tool with the values that an item of the drawing has now.
    pub(crate) fn with_values(mut self, values: BTreeMap<String, PanelValue>) -> Self {
        self.values = values;
        self
    }

    fn all_fields(&self) -> impl Iterator<Item = FieldBlueprint> + '_ {
        self.spec
            .sections
            .iter()
            .flat_map(|s| s.fields.iter().copied())
    }

    fn next_selector_id(&self) -> Option<&'static str> {
        let mut fallback = None;
        for (id, min, max) in self.selectors() {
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

    /// The selection fields that a click can fill now.
    fn selectors(&self) -> impl Iterator<Item = (&'static str, usize, Option<usize>)> + '_ {
        let command = self.spec.meta.command_id;
        let fields = self.all_fields().filter_map(selector_bounds);
        fields.filter(move |(id, ..)| panel_rules::takes_clicks(command, id, &self.values))
    }

    fn selection_len(&self, id: &str) -> usize {
        match self.values.get(id) {
            Some(PanelValue::Selection(items)) => items.len(),
            _ => 0,
        }
    }

    fn record_pick(&mut self, tag: String) -> ToolStepOutcome {
        self.picks.push(tag.clone());
        // The panel of a view that is on the sheet has its values, thus a click changes one of them.
        let has_empty = self
            .selectors()
            .any(|(id, min, _)| self.selection_len(id) < min);
        let is_edit = self.mode != ToolLaunchMode::Create;
        let is_full = self.next_selector_id().is_none() || (is_edit && !has_empty);
        // After the last field is full, a click moves it: the user looks for the best location.
        let last = self.selectors().last();
        let last = last.filter(|_| is_full).map(|(id, ..)| id);
        if let Some(id) = last {
            self.values.remove(id);
        }
        if let Some(sel_id) = last.or_else(|| self.next_selector_id()) {
            let entry = self
                .values
                .entry(sel_id.into())
                .or_insert_with(|| PanelValue::Selection(Vec::new()));
            if let PanelValue::Selection(items) = entry {
                items.push(tag);
            }
        }
        self.step_prompt = format!("{} (selected: {})", self.spec.meta.prompt, self.picks.len());
        self.continue_with("Recorded drawing pick")
    }

    fn set_primary_value(&mut self, value: f64) -> ToolStepOutcome {
        if !value.is_finite() || value <= 0.0 {
            return ToolStepOutcome::Rejected {
                reason: "drawing scalar must be finite and positive".into(),
            };
        }
        let Some(id) = self.spec.primary_quantity_id else {
            return self.record_pick(format!("value:{value}"));
        };
        let formatted = format!("{value}");
        self.values
            .insert(id.into(), PanelValue::Expression(formatted.clone()));
        self.step_prompt = format!("{} ({id}={formatted})", self.spec.meta.prompt);
        self.continue_with(&format!("Updated {id} to {formatted}"))
    }

    fn handle_keyword(&mut self, word: &str) -> ToolStepOutcome {
        if word.eq_ignore_ascii_case("DONE") || word.eq_ignore_ascii_case("OK") {
            return self.on_enter();
        }
        let Some(opt) = self
            .spec
            .meta
            .options
            .iter()
            .copied()
            .find(|o| o.eq_ignore_ascii_case(word))
        else {
            return ToolStepOutcome::Rejected {
                reason: format!("unknown option {word:?} for {}", self.spec.meta.command_id),
            };
        };
        self.apply_choice(opt);
        self.step_prompt = format!("{} [{opt}]", self.spec.meta.prompt);
        self.continue_with(&format!("Selected option {opt}"))
    }

    fn apply_choice(&mut self, opt: &str) {
        let hit = self.all_fields().find_map(|f| match_choice(f, opt));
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
}

impl InteractiveTool for DrawingInteractiveTool {
    fn command_id(&self) -> &str {
        self.spec.meta.command_id
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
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

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        self.values.clone()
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
            return ToolStepOutcome::Rejected {
                reason: format!("unknown panel field {field_id}"),
            };
        };
        if !value_matches(field, &value) {
            return ToolStepOutcome::Rejected {
                reason: format!("invalid value for panel field {field_id}"),
            };
        }
        let before = self.values.clone();
        self.values.insert(field_id.into(), value);
        let command = self.spec.meta.command_id;
        panel_rules::after_edit(command, field_id, &before, &mut self.values);
        self.continue_with(&format!("Updated {field_id}"))
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(c) => self.on_viewport_pick(ToolPick::Point2D([c.x, c.y])),
            CommandToken::Value(v) => self.set_primary_value(*v),
            CommandToken::Keyword(word) => self.handle_keyword(word),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        let needed = match self.mode {
            ToolLaunchMode::Create => self.spec.meta.min_picks,
            // The item gave its own values to the panel.
            ToolLaunchMode::Edit { .. } => 0,
        };
        if self.picks.len() < needed || !self.panel_spec().is_valid() {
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
}

fn selector_bounds(field: FieldBlueprint) -> Option<(&'static str, usize, Option<usize>)> {
    match field.kind {
        FieldKind::Selector(_, min_count, max_count) => Some((field.id, min_count, max_count)),
        _ => None,
    }
}

fn match_choice(field: FieldBlueprint, opt: &str) -> Option<(&'static str, &'static str)> {
    let FieldKind::Choice(options, _) = field.kind else {
        return None;
    };
    options
        .iter()
        .copied()
        .find(|o| o.eq_ignore_ascii_case(opt))
        .map(|choice| (field.id, choice))
}

fn field_name(field: FieldBlueprint) -> &'static str {
    field.id
}

fn value_matches(field: FieldBlueprint, value: &PanelValue) -> bool {
    match (field.kind, value) {
        (FieldKind::Selector(..), PanelValue::Selection(_))
        | (FieldKind::Quantity(..), PanelValue::Expression(_) | PanelValue::Quantity(_)) => true,
        (FieldKind::Choice(options, _), PanelValue::Choice(choice)) => {
            options.iter().any(|o| o == choice)
        }
        (FieldKind::Text, PanelValue::Text(_)) | (FieldKind::Toggle(_), PanelValue::Toggle(_)) => {
            true
        }
        _ => false,
    }
}
