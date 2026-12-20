// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PropertyPanelSpec`-backed `InteractiveTool` for standalone panels
//! (`Surface.Stitch`, `Surface.ZebraAnalysis`, `Surface.CurvatureComb`) (#4304).

use crate::workspace::Workspace;
use oblikovati_api::{
    types::BASE_ENVIRONMENT,
    wire::{METHOD_FEATURES_ADD, featureargs},
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
    TriggerMode, WireEndpoint,
};
use oblikovati_foundation::Dimension;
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
    /// ws.install_panel_spec_tool(PropertyPanelSpec::new("Surface.Stitch", "Stitch Surface"), "Select surfaces", ToolLaunchMode::Create);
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

/// Vertical `CommandSlice` for `Surface.Stitch` backed by [`stitch_standalone_tool`].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StitchSurfaceSlice;

impl CommandSlice for StitchSurfaceSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut desc = CommandDescriptor::builtin("Surface.Stitch", "Stitch Surface");
        desc.tab = "Surface".into();
        desc.category = "Surface".into();
        desc.alias = "SURFSTITCH".into();
        desc.availability = CommandAvailability::RequiresActiveDocument;
        desc.tooltip = "Stitch surfaces into a quilt or solid.".into();
        desc.tooltip_title = "Stitch Surface".into();
        desc.keywords = vec!["stitch".into(), "surfstitch".into(), "surface".into()];
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "Surface.Stitch".into(),
            command_id: "Surface.Stitch".into(),
            display_name: "Stitch Surface".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: None,
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "SURFSTITCH".into(),
            aliases: vec!["STITCH".into()],
            syntax: "SURFSTITCH (surfaces)".into(),
            prompt_options: vec!["Tolerance".into(), "MaintainAsSurface".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(stitch_panel_spec())
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(stitch_standalone_tool(mode))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(vec![WireEndpoint::host_command(
            METHOD_FEATURES_ADD,
            "Stitch adjacent surface bodies",
        )])
    }
}

fn stitch_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.Stitch", "Stitch Surface");
    spec.sections.push(PanelSection {
        id: "stitch_settings".into(),
        title: "Stitch".into(),
        collapsed: false,
        controls: stitch_panel_controls(),
    });
    spec
}

pub(crate) fn stitch_standalone_tool(mode: ToolLaunchMode) -> Box<dyn InteractiveTool> {
    Box::new(StandalonePanelTool::new(
        stitch_panel_spec(),
        "Select adjacent surface bodies to stitch",
        mode,
    ))
}

fn stitch_panel_controls() -> Vec<PanelControlSpec> {
    vec![
        stitch_surfaces_selector(),
        stitch_tolerance_input(),
        PanelControlSpec::Toggle {
            id: "maintainAsSurface".into(),
            label: "Maintain as Surface".into(),
            checked: false,
        },
    ]
}

fn stitch_surfaces_selector() -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: "surfaces".into(),
        label: "Surfaces".into(),
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
        selected_count: 0,
    }
}

fn stitch_tolerance_input() -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: "tolerance".into(),
        label: "Tolerance".into(),
        dimension: Dimension::Length,
        expression: "0.01 cm".into(),
        parameter_menu: false,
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

fn control_id(c: &PanelControlSpec) -> Option<&str> {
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
    ("Surface.Stitch", featureargs::KIND_STITCH),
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

pub(crate) fn expr_value<'a>(
    values: &'a BTreeMap<String, PanelValue>,
    key: &str,
) -> Option<&'a str> {
    match values.get(key) {
        Some(PanelValue::Expression(s)) => Some(s.as_str()),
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
