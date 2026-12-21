// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PropertyPanelSpec`-backed `InteractiveTool` for standalone diagnostic panels
//! (`Surface.ZebraAnalysis`, `Surface.CurvatureComb`) (#4304).

use crate::workspace::Workspace;
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::Severity;
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

impl<F: DocumentFiles> Workspace<F> {
    /// Install a standalone declarative [`PropertyPanelSpec`] into `CommandRepl` as the active tool.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.install_panel_spec_tool(PropertyPanelSpec::new("Surface.ZebraAnalysis", "Zebra Analysis"), "Inspect surface continuity", ToolLaunchMode::Create);
    /// ```
    pub fn install_panel_spec_tool(
        &mut self,
        spec: PropertyPanelSpec,
        prompt: &str,
        mode: ToolLaunchMode,
    ) {
        let tool = Box::new(StandalonePanelTool::new(spec, prompt, mode));
        let _ = self.state.repl.install_tool(tool);
    }
}

struct StandalonePanelTool {
    spec: PropertyPanelSpec,
    prompt: String,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
}

impl StandalonePanelTool {
    fn new(spec: PropertyPanelSpec, prompt: &str, mode: ToolLaunchMode) -> Self {
        Self {
            spec,
            prompt: prompt.to_owned(),
            mode,
            values: BTreeMap::new(),
        }
    }

    fn apply_value_to_spec(&mut self, field_id: &str, value: &PanelValue) -> bool {
        self.spec
            .sections
            .iter_mut()
            .flat_map(|s| &mut s.controls)
            .any(|c| update_control_in_place(c, field_id, value))
    }
}

fn update_control_in_place(c: &mut PanelControlSpec, target: &str, val: &PanelValue) -> bool {
    if control_id(c) != Some(target) {
        return false;
    }
    write_matching_control_value(c, val)
}

pub(crate) fn control_id(c: &PanelControlSpec) -> Option<&str> {
    match c {
        PanelControlSpec::QuantityInput { id, .. }
        | PanelControlSpec::EnumChoice { id, .. }
        | PanelControlSpec::Toggle { id, .. }
        | PanelControlSpec::TextInput { id, .. }
        | PanelControlSpec::Selector { id, .. } => Some(id.as_str()),
        PanelControlSpec::CustomView { .. } => None,
    }
}

fn write_matching_control_value(c: &mut PanelControlSpec, val: &PanelValue) -> bool {
    match (c, val) {
        (PanelControlSpec::QuantityInput { expression, .. }, PanelValue::Expression(v)) => {
            *expression = v.clone()
        }
        (PanelControlSpec::EnumChoice { selected, .. }, PanelValue::Choice(v)) => {
            *selected = v.clone()
        }
        (PanelControlSpec::Toggle { checked, .. }, PanelValue::Toggle(v)) => *checked = *v,
        (PanelControlSpec::TextInput { value: cur, .. }, PanelValue::Text(v)) => *cur = v.clone(),
        (PanelControlSpec::Selector { selected_count, .. }, PanelValue::Selection(items)) => {
            *selected_count = items.len()
        }
        _ => return false,
    }
    true
}

impl InteractiveTool for StandalonePanelTool {
    fn command_id(&self) -> &str {
        &self.spec.command_id
    }

    fn prompt(&self) -> &str {
        &self.prompt
    }

    fn options(&self) -> &[&str] {
        &["Done", "Cancel"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        self.spec.clone()
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        let mut merged = BTreeMap::new();
        for control in self.spec.sections.iter().flat_map(|s| &s.controls) {
            seed_default_value(control, &mut merged);
        }
        for (k, v) in &self.values {
            merged.insert(k.clone(), v.clone());
        }
        merged
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        if let ToolPick::Entity { id, .. } = pick
            && let Some(sel_id) = first_selector_id(&self.spec)
        {
            self.append_picked_entity(&sel_id, id);
        }
        ToolStepOutcome::Continue {
            prompt: self.prompt.clone(),
            message: None,
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if !self.apply_value_to_spec(field_id, &value) {
            return ToolStepOutcome::Rejected {
                reason: format!("field {field_id:?}: unknown panel control id"),
            };
        }
        self.values.insert(field_id.to_owned(), value);
        ToolStepOutcome::Continue {
            prompt: self.prompt.clone(),
            message: None,
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        if matches!(token, CommandToken::Keyword(w) if w.eq_ignore_ascii_case("Done")) {
            return self.on_enter();
        }
        ToolStepOutcome::Continue {
            prompt: self.prompt.clone(),
            message: None,
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        let errors: Vec<String> = self
            .spec
            .validate()
            .into_iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| d.message)
            .collect();
        if !errors.is_empty() {
            return ToolStepOutcome::Rejected {
                reason: format!(
                    "complete required inputs for {}: {}",
                    self.spec.title,
                    errors.join("; ")
                ),
            };
        }
        ToolStepOutcome::Committed {
            message: format!("Committed {}", self.spec.title),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", self.spec.title),
        }
    }
}

impl StandalonePanelTool {
    fn append_picked_entity(&mut self, sel_id: &str, id: String) {
        let mut items = match self.values.remove(sel_id) {
            Some(PanelValue::Selection(v)) => v,
            _ => Vec::new(),
        };
        if !items.contains(&id) {
            items.push(id);
        }
        let val = PanelValue::Selection(items);
        let _ = self.apply_value_to_spec(sel_id, &val);
        self.values.insert(sel_id.to_owned(), val);
    }
}

fn seed_default_value(control: &PanelControlSpec, out: &mut BTreeMap<String, PanelValue>) {
    match control {
        PanelControlSpec::QuantityInput { id, expression, .. } => {
            out.insert(id.clone(), PanelValue::Expression(expression.clone()));
        }
        PanelControlSpec::EnumChoice { id, selected, .. } => {
            out.insert(id.clone(), PanelValue::Choice(selected.clone()));
        }
        PanelControlSpec::Toggle { id, checked, .. } => {
            out.insert(id.clone(), PanelValue::Toggle(*checked));
        }
        PanelControlSpec::TextInput { id, value, .. } => {
            out.insert(id.clone(), PanelValue::Text(value.clone()));
        }
        PanelControlSpec::Selector { .. } | PanelControlSpec::CustomView { .. } => {}
    }
}

fn first_selector_id(spec: &PropertyPanelSpec) -> Option<String> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Selector { id, .. } => Some(id.clone()),
            _ => None,
        })
}

const WIRE_ADD_ALIASES: &[(&str, &str)] = &[
    ("Surface.Patch", featureargs::KIND_BOUNDARY_PATCH),
    ("Surface.Ruled", featureargs::KIND_RULED_SURFACE),
    ("Surface.Sculpt", featureargs::KIND_SCULPT),
    ("Surface.ThickenOffset", featureargs::KIND_THICKEN),
    ("Surface.DeleteFace", featureargs::KIND_DELETE_FACE),
    ("Surface.ReplaceFace", featureargs::KIND_REPLACE_FACE),
];

pub(crate) fn wire_add_kind_for_command(command_id: &str) -> Option<&'static str> {
    if let Some((_, kind)) = WIRE_ADD_ALIASES.iter().find(|(id, _)| *id == command_id) {
        return Some(*kind);
    }
    oblikovati_part::PartFeatureKind::ALL
        .iter()
        .find(|k| !k.is_datum() && k.command_id() == command_id)
        .map(|k| k.wire_kind())
}

pub(crate) fn expr_value(values: &BTreeMap<String, PanelValue>, key: &str) -> Option<String> {
    match values.get(key) {
        Some(PanelValue::Expression(s)) => Some(s.clone()),
        Some(PanelValue::Quantity(q)) => Some(q.format_expr()),
        _ => None,
    }
}

pub(crate) fn choice_value<'a>(
    values: &'a BTreeMap<String, PanelValue>,
    key: &str,
) -> Option<&'a str> {
    match values.get(key) {
        Some(PanelValue::Choice(s)) => Some(s.as_str()),
        _ => None,
    }
}

pub(crate) fn toggle_value(values: &BTreeMap<String, PanelValue>, key: &str) -> Option<bool> {
    match values.get(key) {
        Some(PanelValue::Toggle(v)) => Some(*v),
        _ => None,
    }
}

pub(crate) fn text_value(values: &BTreeMap<String, PanelValue>, key: &str) -> Option<String> {
    match values.get(key) {
        Some(PanelValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Committed value of an enum, toggle, or text control: the edited value, else the spec default.
pub(crate) fn scalar_create_arg<'a>(
    control: &'a PanelControlSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Option<(&'a str, serde_json::Value)> {
    match control {
        PanelControlSpec::EnumChoice { id, selected, .. } => Some((
            id,
            serde_json::json!(choice_value(values, id).unwrap_or(selected)),
        )),
        PanelControlSpec::Toggle { id, checked, .. } => Some((
            id,
            serde_json::json!(toggle_value(values, id).unwrap_or(*checked)),
        )),
        PanelControlSpec::TextInput { id, value, .. } => {
            let text = text_value(values, id).unwrap_or_else(|| value.clone());
            Some((id, serde_json::json!(text)))
        }
        _ => None,
    }
}

pub(crate) fn insert_selector_create_arg(
    id: &str,
    max_count: Option<usize>,
    values: &BTreeMap<String, PanelValue>,
    out: &mut serde_json::Map<String, serde_json::Value>,
) {
    let Some(PanelValue::Selection(items)) = values.get(id) else {
        return;
    };
    if items.is_empty() {
        return;
    }
    let val = if max_count == Some(1) && items.len() == 1 {
        serde_json::json!(items[0])
    } else {
        serde_json::json!(items)
    };
    out.insert(id.to_owned(), val);
}

pub(crate) fn insert_selector_edit_arg(
    id: &str,
    max_count: Option<usize>,
    values: &BTreeMap<String, PanelValue>,
    out: &mut serde_json::Map<String, serde_json::Value>,
) {
    let Some(PanelValue::Selection(items)) = values.get(id) else {
        return;
    };
    let val = if max_count == Some(1) && items.len() == 1 {
        serde_json::json!(items[0])
    } else {
        serde_json::json!(items)
    };
    out.insert(id.to_owned(), val);
}

pub(crate) fn loft_panel_edit_args(
    command_id: &str,
    args: oblikovati_api::json::JsonValue,
    values: &BTreeMap<String, PanelValue>,
    baseline: &BTreeMap<String, PanelValue>,
) -> oblikovati_api::json::JsonValue {
    if command_id != "Create.Loft" {
        return args;
    }
    let mut map = match args.0 {
        Some(serde_json::Value::Object(obj)) => obj,
        _ => serde_json::Map::new(),
    };
    map.insert("panelEdit".into(), serde_json::Value::Bool(true));
    if values.get("takeoff_weight") != baseline.get("takeoff_weight") {
        map.insert("takeoffDirty".into(), serde_json::Value::Bool(true));
    }
    if values.get("placed_position") != baseline.get("placed_position") {
        map.insert("placedDirty".into(), serde_json::Value::Bool(true));
    }
    oblikovati_api::json::JsonValue(Some(serde_json::Value::Object(map)))
}
