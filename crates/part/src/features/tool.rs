// SPDX-License-Identifier: GPL-2.0-only
//! Stateful headless `InteractiveTool` shared by all vertical Part `FeatureSlice` modules.

use crate::features::{
    direct_edit, mirror,
    quantity_check::{
        extract_quantity_value, note_after, range_note, rows_error, turn_error,
        validate_quantity_value,
    },
    revolve,
    shown_fields::{computed_size, disabled_fields, is_shown, refusal, require_item},
    spec::{FieldBlueprint, InitialPanelValues, PartSliceSpec, build_panel},
    surfacing_slices::{follow_edit, help_note, place_tool, tool_prompt},
    thicken_offset,
};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
    ToolStepOutcome, collect_selected_tags,
};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

mod typed_point;

/// A reference such as `face:<key>` or `body/0/edge/1`; an option is one word.
fn is_reference(word: &str) -> bool {
    word.contains([':', '/'])
}

/// Stateful headless [`InteractiveTool`] shared by all Part vertical feature slices.
pub(crate) struct PartInteractiveTool {
    spec: &'static PartSliceSpec,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
    picks: Vec<String>,
    parameters: ParameterSheet,
    dim_focused: bool,
    /// The selector of the panel that the user activated.
    focus: Option<String>,
    step_prompt: String,
}

impl PartInteractiveTool {
    pub(crate) fn new(
        spec: &'static PartSliceSpec,
        mode: ToolLaunchMode,
        mut initial: InitialPanelValues,
        parameters: ParameterSheet,
    ) -> Self {
        let picks = collect_selected_tags(&initial);
        place_tool::show_points(spec.meta.command_id, &mut initial, &parameters);
        Self {
            spec,
            mode,
            values: initial,
            picks,
            parameters,
            dim_focused: false,
            focus: None,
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
        self.all_fields().find(|field| field.id() == field_id)
    }

    fn shows(&self, field_id: &str) -> bool {
        is_shown(self.spec.meta.command_id, field_id, &self.values)
    }

    /// Change a list through one of its controls: `<field>/<row>/<column>` or `<field>/add`.
    fn edit_list(&mut self, id: &str, place: &str, value: &PanelValue) -> Result<(), String> {
        match self.find_field(id) {
            Some(FieldBlueprint::Rows { spec, .. }) => {
                let mut rows = spec.rows(self.values.get(id));
                spec.edit(&mut rows, place, value)?;
                let text = serde_json::json!(rows).to_string();
                self.values.insert(id.into(), PanelValue::Text(text));
                rows_error(id, spec, &rows, &self.parameters).map_or(Ok(()), Err)
            }
            Some(FieldBlueprint::Steps { spec, .. }) => {
                spec.edit(id, &mut self.values, place, value)
            }
            _ => Err(format!(
                "field {id}/{place} is not declared on {}",
                self.spec.meta.command_id
            )),
        }
    }

    fn after_edit(&mut self, field_id: &str, done: Result<(), String>) -> ToolStepOutcome {
        self.picks = collect_selected_tags(&self.values);
        let command = self.spec.meta.command_id;
        follow_edit(command, field_id, &mut self.values, &self.parameters);
        if let Some(prompt) = tool_prompt(command, &self.values) {
            self.step_prompt = prompt.into();
        }
        match done {
            Ok(()) => self.continue_with(&format!("Updated {field_id}")),
            Err(reason) => ToolStepOutcome::Rejected { reason },
        }
    }

    fn next_selector_id(&self) -> Option<&'static str> {
        let mut fallback = None;
        for (id, min, max) in self
            .all_fields()
            .filter_map(FieldBlueprint::selector_bounds)
        {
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

    /// The required text of a tool that shows no selection, for example the path of a file.
    fn sole_text_field(&self) -> Option<&'static str> {
        let mut selectors = self
            .all_fields()
            .filter(|field| field.selector_bounds().is_some());
        if selectors.any(|field| self.shows(field.id())) {
            return None;
        }
        self.all_fields().find_map(|field| match field {
            FieldBlueprint::Text {
                id, required: true, ..
            } => Some(id),
            _ => None,
        })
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

    /// The field that a number on the command line changes.
    fn primary_quantity_id(&self) -> Option<&'static str> {
        if self.spec.meta.command_id != "Modify.DirectEdit" {
            let primary = self.spec.primary_quantity_id?;
            let mut shown = self.all_fields().filter(|field| self.shows(field.id()));
            return match self.shows(primary) {
                true => Some(primary),
                false => shown
                    .find_map(FieldBlueprint::quantity_id)
                    .or(Some(primary)),
            };
        }
        let mode = match self.values.get("mode") {
            Some(PanelValue::Choice(mode)) => Some(mode.as_str()),
            _ => None,
        };
        direct_edit::primary_quantity(mode)
    }

    fn requires_positive(&self, id: &str) -> bool {
        if self.offsets_a_surface(id) {
            return false;
        }
        let field = self.find_field(id);
        matches!(field, Some(FieldBlueprint::PositiveQuantity { .. }))
            || (self.spec.primary_quantity_id == Some(id) && self.spec.require_positive_primary)
    }

    /// An offset surface can lie on its source face, but a solid must have a thickness.
    fn offsets_a_surface(&self, id: &str) -> bool {
        let output = PanelValue::Choice(thicken_offset::SURFACE.into());
        self.spec.meta.command_id == thicken_offset::COMMAND
            && id == "distance"
            && self.values.get(thicken_offset::OUTPUT) == Some(&output)
    }

    fn set_primary_value(&mut self, value: f64) -> ToolStepOutcome {
        let Some(id) = self.primary_quantity_id() else {
            let command = self.spec.meta.command_id;
            return ToolStepOutcome::Rejected {
                reason: format!("{command} number {value}: expected a selection or an option"),
            };
        };
        if let Some(reason) = validate_primary_number(value, self.requires_positive(id)) {
            return ToolStepOutcome::Rejected { reason };
        }
        let formatted = format!("{value}");
        if let Some(FieldBlueprint::Choice { .. }) = self.find_field(id) {
            return self.on_panel_edit(id, PanelValue::Choice(formatted));
        }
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
        if let Some(id) = self.sole_text_field() {
            return self.on_panel_edit(id, PanelValue::Text(word.to_owned()));
        }
        if is_reference(word) {
            return self.record_pick(word.to_owned());
        }
        self.select_option_keyword(word)
    }

    fn select_option_keyword(&mut self, word: &str) -> ToolStepOutcome {
        let matched = self
            .spec
            .meta
            .options
            .iter()
            .copied()
            .find(|opt| opt.eq_ignore_ascii_case(word));
        let Some(matched) = matched else {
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
            .find_map(|field| field.option_named(option));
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
        if !self.shows(field.id()) {
            return None;
        }
        let (id, dimension) = match field {
            FieldBlueprint::Rows { id, spec } => {
                let rows = spec.rows(self.values.get(id));
                return rows_error(id, spec, &rows, &self.parameters);
            }
            FieldBlueprint::Quantity { id, dimension, .. }
            | FieldBlueprint::PositiveQuantity { id, dimension, .. } => (id, dimension),
            _ => return None,
        };
        let val = self.values.get(id)?;
        let positive = self.requires_positive(id);
        let err = validate_quantity_value(id, val, dimension, &self.parameters, positive);
        err.or_else(|| self.unit_interval_error(id, val))
            .or_else(|| self.negative_offset_error(id, val))
            .or_else(|| self.revolve_turn_error(id, val))
    }

    fn revolve_turn_error(&self, id: &str, val: &PanelValue) -> Option<String> {
        let is_revolve = self.spec.meta.command_id == revolve::COMMAND;
        is_revolve
            .then(|| turn_error(id, val, &self.parameters))
            .flatten()
    }

    /// The direction has its own field, thus the distance has no sign.
    fn negative_offset_error(&self, id: &str, val: &PanelValue) -> Option<String> {
        let (length, raw) = extract_quantity_value(val, &self.parameters)?;
        let is_negative = self.offsets_a_surface(id) && length.is_ok_and(|q| q.value < 0.0);
        is_negative
            .then(|| format!("field {id:?} got {raw:?}; expected Length quantity (finite >= 0)"))
    }

    fn unit_interval_error(&self, id: &str, val: &PanelValue) -> Option<String> {
        if self.spec.meta.command_id != "Create.Loft" || id != "placed_position" {
            return None;
        }
        let (qty, raw) = extract_quantity_value(val, &self.parameters)?;
        if qty.is_ok_and(|q| q.value > 0.0 && q.value < 1.0) {
            return None;
        }
        Some(format!(
            "field {id:?} got {raw:?}; expected Unitless quantity strictly between 0 and 1"
        ))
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

    fn attach_panel_notes(&self, panel: &mut PropertyPanelSpec) {
        for field in self.all_fields().filter(|field| self.shows(field.id())) {
            if let FieldBlueprint::Rows { id, spec } = field {
                let rows = spec.rows(self.values.get(id));
                range_note(panel, id, spec, &rows, &self.parameters);
            }
        }
        if let Some((above, text)) =
            computed_size(self.command_id(), &self.values, &self.parameters)
        {
            note_after(panel, above, "value", text);
        }
        if let Some((above, text)) = help_note(self.command_id(), &self.values) {
            note_after(panel, above, "help", text);
        }
    }

    fn validate_panel_field(&self, id: &str, value: &PanelValue) -> Result<FieldBlueprint, String> {
        let field = self
            .find_field(id)
            .ok_or_else(|| format!("field {id} is not declared on {}", self.command_id()))?;
        if !field.accepts(value) {
            return Err(format!("invalid value for panel field {id}"));
        }
        Ok(field)
    }
}

fn validate_primary_number(value: f64, positive: bool) -> Option<String> {
    if !value.is_finite() || (positive && value <= 0.0) {
        let msg = if positive {
            "numeric magnitude must be finite and strictly positive"
        } else {
            "numeric parameter must be finite"
        };
        return Some(msg.into());
    }
    None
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
        self.attach_panel_notes(&mut panel);
        let command = self.command_id();
        for field in disabled_fields(command, &self.values) {
            panel.set_enabled(field, false);
        }
        for field in self.all_fields() {
            let refused = || refusal(command, field.id(), &self.values, &self.parameters);
            if let Some(reason) = self.field_quantity_error(field).or_else(refused) {
                panel.refuse_field(field.id(), Diagnostic::new(Severity::Error, "P006", reason));
                require_item(&mut panel, field.id());
            }
        }
        panel
    }

    fn focus_selector(&mut self, field_id: Option<&str>) {
        self.focus = field_id.map(str::to_owned);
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
        match pick {
            ToolPick::Entity { id, role } if is_reference(&id) || role.is_empty() => {
                self.record_pick(id)
            }
            ToolPick::Entity { id, role } => self.record_pick(format!("{role}:{id}")),
            ToolPick::Point2D(point) => self.refuse_point(&point),
            ToolPick::Point3D(point) => self.pick_point(point),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if let Some((list, place)) = field_id.split_once('/') {
            let done = self.edit_list(list, place, &value);
            return self.after_edit(field_id, done);
        }
        let field = match self.validate_panel_field(field_id, &value) {
            Ok(field) => field,
            Err(reason) => return ToolStepOutcome::Rejected { reason },
        };
        match field {
            FieldBlueprint::Button { press, .. } => press(&mut self.values),
            _ => {
                let command = self.spec.meta.command_id;
                mirror::leave_other_sources(command, field_id, &value, &mut self.values);
                self.values.insert(field_id.into(), value);
            }
        }
        let error = self.field_quantity_error(field);
        self.after_edit(field_id, error.map_or(Ok(()), Err))
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(typed) => self.type_point(typed),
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
