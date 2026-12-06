// SPDX-License-Identifier: GPL-2.0-only
//! Stateful headless `InteractiveTool` shared by all vertical Part `FeatureSlice` modules.

use crate::features::spec::{FieldBlueprint, InitialPanelValues, PartSliceSpec, build_panel};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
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
        let mut picks = Vec::new();
        for val in initial.values() {
            if let PanelValue::Selection(items) = val {
                picks.extend(items.iter().cloned());
            }
        }
        Self {
            spec,
            mode,
            values: initial,
            picks,
            dim_focused: false,
            step_prompt: spec.meta.prompt.into(),
        }
    }

    fn find_field(&self, field_id: &str) -> Option<FieldBlueprint> {
        self.spec
            .sections
            .iter()
            .flat_map(|s| s.fields.iter())
            .copied()
            .find(|field| field_name(*field) == field_id)
    }

    fn first_selector_id(&self) -> Option<&'static str> {
        self.spec
            .sections
            .iter()
            .flat_map(|s| s.fields.iter())
            .find_map(|field| match field {
                FieldBlueprint::Selector { id, .. } => Some(*id),
                _ => None,
            })
    }

    fn record_pick(&mut self, tag: String) -> ToolStepOutcome {
        self.picks.push(tag.clone());
        if let Some(sel_id) = self.first_selector_id() {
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
        if !value.is_finite() || value <= 0.0 {
            return ToolStepOutcome::Rejected {
                reason: "numeric parameter must be finite and positive".into(),
            };
        }
        if let Some(id) = self.spec.primary_quantity_id {
            let formatted = format!("{value}");
            self.values
                .insert(id.into(), PanelValue::Expression(formatted.clone()));
            self.dim_focused = self.spec.meta.supports_dim_input;
            self.step_prompt = format!("{} ({id}={formatted})", self.spec.meta.prompt);
            return self.continue_with(&format!("Updated {id} to {formatted}"));
        }
        self.record_pick(format!("value:{value}"))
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
        for section in self.spec.sections {
            for field in section.fields {
                if let FieldBlueprint::Choice { id, options, .. } = field
                    && let Some(choice) = options.iter().find(|o| o.eq_ignore_ascii_case(option))
                {
                    self.values
                        .insert((*id).into(), PanelValue::Choice((*choice).into()));
                    return;
                }
            }
        }
    }

    fn continue_with(&self, message: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.step_prompt.clone(),
            message: Some(message.into()),
        }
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
        build_panel(self.spec, self.mode, &self.values)
    }

    fn dimension_input_focused(&self) -> bool {
        self.dim_focused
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
        if let PanelValue::Selection(items) = &value {
            self.picks = items.clone();
        }
        self.values.insert(field_id.into(), value);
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
