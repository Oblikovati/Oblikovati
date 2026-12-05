// SPDX-License-Identifier: GPL-2.0-only
//! Vertical slices for material and appearance commands (`CommandSlice` implementations).

use oblikovati_api::{
    types::{BASE_ENVIRONMENT, LARGE_ICON_BUTTON, PART_RIBBON},
    wire::{
        METHOD_APPEARANCES_CREATE, METHOD_APPEARANCES_GET, METHOD_APPEARANCES_LIST,
        METHOD_APPEARANCES_UPDATE, METHOD_COLOR_SCHEMES_GET_ACTIVE, METHOD_COLOR_SCHEMES_LIST,
        METHOD_COLOR_SCHEMES_SET_ACTIVE, METHOD_MATERIALS_CREATE, METHOD_MATERIALS_GET,
        METHOD_MATERIALS_LIST, METHOD_MATERIALS_UPDATE, METHOD_MODEL_ASSIGN_APPEARANCE,
        METHOD_MODEL_ASSIGN_MATERIAL,
    },
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, ShortcutChord, Surface, ToolLaunchMode, ToolPick,
    ToolStepOutcome, TriggerMode, WireEndpoint,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AssetCommandKind {
    MaterialBrowser,
    AppearanceBrowser,
    AssignAppearance,
    ClearAppearance,
    AdjustAppearance,
}

impl AssetCommandKind {
    const fn is_target_command(self) -> bool {
        matches!(
            self,
            Self::AssignAppearance | Self::ClearAppearance | Self::AdjustAppearance
        )
    }
}

/// Exhaustive vertical slice for Material Browser, Appearance Browser, Assign, Clear, and Adjust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetCommandSlice(AssetCommandKind);

impl AssetCommandSlice {
    /// Material Browser command slice (`Tools.MaterialBrowser`).
    pub const fn material_browser() -> Self {
        Self(AssetCommandKind::MaterialBrowser)
    }

    /// Appearance Browser command slice (`Tools.AppearanceBrowser`).
    pub const fn appearance_browser() -> Self {
        Self(AssetCommandKind::AppearanceBrowser)
    }

    /// Assign Appearance command slice (`Tools.AssignAppearance`).
    pub const fn assign_appearance() -> Self {
        Self(AssetCommandKind::AssignAppearance)
    }

    /// Clear Appearance command slice (`Tools.ClearAppearance`).
    pub const fn clear_appearance() -> Self {
        Self(AssetCommandKind::ClearAppearance)
    }

    /// Adjust Appearance command slice (`Tools.AdjustAppearance`).
    pub const fn adjust_appearance() -> Self {
        Self(AssetCommandKind::AdjustAppearance)
    }

    /// Return all asset vertical slices owned by `oblikovati-assets`.
    pub const fn all() -> [Self; 5] {
        [
            Self::material_browser(),
            Self::appearance_browser(),
            Self::assign_appearance(),
            Self::clear_appearance(),
            Self::adjust_appearance(),
        ]
    }
}

impl CommandSlice for AssetCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let (id, name, alias, availability) = command_meta(self.0);
        Surface::Provided(build_descriptor(id, name, alias, availability))
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let (id, name, _, _) = command_meta(self.0);
        let default_chord = matches!(self.0, AssetCommandKind::AdjustAppearance)
            .then(|| ShortcutChord::parse("Ctrl+Shift+A").expect("valid chord"));
        Surface::Provided(vec![BindableOperation {
            operation_id: id.into(),
            command_id: id.into(),
            display_name: name.into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord,
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        let (word, alias, syntax) = grammar_meta(self.0);
        Surface::Provided(CommandBarGrammar {
            primary_word: word.into(),
            aliases: vec![alias.into()],
            syntax: syntax.into(),
            prompt_options: vec!["Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(panel_spec_for(self.0, "", 0))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(AssetBrowserTool::new(self.0, mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(endpoints_for(self.0))
    }
}

const MATERIAL_QUERIES: &[(&str, &str)] = &[
    (METHOD_MATERIALS_LIST, "List materials across scopes"),
    (METHOD_MATERIALS_GET, "Get one material definition"),
    (METHOD_COLOR_SCHEMES_LIST, "List application color schemes"),
    (
        METHOD_COLOR_SCHEMES_GET_ACTIVE,
        "Get active application color scheme",
    ),
];
const MATERIAL_COMMANDS: &[(&str, &str)] = &[
    (METHOD_MATERIALS_CREATE, "Create project material"),
    (METHOD_MATERIALS_UPDATE, "Update project material"),
    (METHOD_MODEL_ASSIGN_MATERIAL, "Assign material to part/body"),
    (
        METHOD_COLOR_SCHEMES_SET_ACTIVE,
        "Set active application color scheme",
    ),
];
const APPEARANCE_QUERIES: &[(&str, &str)] = &[
    (METHOD_APPEARANCES_LIST, "List appearances across scopes"),
    (METHOD_APPEARANCES_GET, "Get one appearance definition"),
];
const APPEARANCE_COMMANDS: &[(&str, &str)] = &[
    (METHOD_APPEARANCES_CREATE, "Create project appearance"),
    (METHOD_APPEARANCES_UPDATE, "Update project appearance"),
];
const ASSIGN_COMMANDS: &[(&str, &str)] = &[(
    METHOD_MODEL_ASSIGN_APPEARANCE,
    "Assign or clear appearance on part, body, or face",
)];
const ADJUST_COMMANDS: &[(&str, &str)] = &[
    (
        METHOD_MODEL_ASSIGN_APPEARANCE,
        "Assign adjusted appearance on part, body, or face",
    ),
    (METHOD_APPEARANCES_UPDATE, "Update adjusted appearance"),
];

type RouteTable = &'static [(&'static str, &'static str)];

fn endpoints_for(kind: AssetCommandKind) -> Vec<WireEndpoint> {
    let (queries, commands): (RouteTable, RouteTable) = match kind {
        AssetCommandKind::MaterialBrowser => (MATERIAL_QUERIES, MATERIAL_COMMANDS),
        AssetCommandKind::AppearanceBrowser => (APPEARANCE_QUERIES, APPEARANCE_COMMANDS),
        AssetCommandKind::AssignAppearance | AssetCommandKind::ClearAppearance => {
            (&[], ASSIGN_COMMANDS)
        }
        AssetCommandKind::AdjustAppearance => (&[], ADJUST_COMMANDS),
    };
    queries
        .iter()
        .map(|&(m, d)| WireEndpoint::host_query(m, d))
        .chain(
            commands
                .iter()
                .map(|&(m, d)| WireEndpoint::host_command(m, d)),
        )
        .collect()
}

type CommandMeta = (
    &'static str,
    &'static str,
    &'static str,
    CommandAvailability,
);

const MATERIAL_META: CommandMeta = (
    "Tools.MaterialBrowser",
    "Material Browser",
    "MAT",
    CommandAvailability::RequiresActiveDocument,
);
const APPEARANCE_META: CommandMeta = (
    "Tools.AppearanceBrowser",
    "Appearance Browser",
    "APP",
    CommandAvailability::RequiresActiveDocument,
);
const ASSIGN_META: CommandMeta = (
    "Tools.AssignAppearance",
    "Assign Appearance",
    "ASSIGNAPP",
    CommandAvailability::RequiresSelection,
);
const CLEAR_META: CommandMeta = (
    "Tools.ClearAppearance",
    "Clear Appearance",
    "CLEARAPP",
    CommandAvailability::RequiresSelection,
);
const ADJUST_META: CommandMeta = (
    "Tools.AdjustAppearance",
    "Adjust Appearance",
    "ADJUSTAPP",
    CommandAvailability::RequiresSelection,
);

fn command_meta(kind: AssetCommandKind) -> CommandMeta {
    match kind {
        AssetCommandKind::MaterialBrowser => MATERIAL_META,
        AssetCommandKind::AppearanceBrowser => APPEARANCE_META,
        AssetCommandKind::AssignAppearance => ASSIGN_META,
        AssetCommandKind::ClearAppearance => CLEAR_META,
        AssetCommandKind::AdjustAppearance => ADJUST_META,
    }
}

fn grammar_meta(kind: AssetCommandKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        AssetCommandKind::MaterialBrowser => ("MATERIAL", "MAT", "MATERIAL [search]"),
        AssetCommandKind::AppearanceBrowser => ("APPEARANCE", "APP", "APPEARANCE [search]"),
        AssetCommandKind::AssignAppearance => ("ASSIGNAPPEARANCE", "AS", "ASSIGNAPPEARANCE <id>"),
        AssetCommandKind::ClearAppearance => ("CLEARAPPEARANCE", "CA", "CLEARAPPEARANCE"),
        AssetCommandKind::AdjustAppearance => ("ADJUSTAPPEARANCE", "AA", "ADJUSTAPPEARANCE <id>"),
    }
}

fn build_descriptor(
    id: &str,
    name: &str,
    alias: &str,
    availability: CommandAvailability,
) -> CommandDescriptor {
    let mut desc = CommandDescriptor::builtin(id, name);
    desc.ribbon = PART_RIBBON;
    desc.tab = "Tools".into();
    desc.category = "Material and Appearance".into();
    desc.alias = alias.into();
    desc.button_style = LARGE_ICON_BUTTON;
    desc.availability = availability;
    desc.tooltip_title = name.into();
    desc.keywords = vec!["material".into(), "appearance".into(), alias.to_lowercase()];
    desc
}

fn panel_spec_for(
    kind: AssetCommandKind,
    search: &str,
    selected_count: usize,
) -> PropertyPanelSpec {
    let (id, title, _, _) = command_meta(kind);
    let mut spec = PropertyPanelSpec::new(id, title);
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: title.into(),
        collapsed: false,
        controls: vec![panel_control_for(kind, search, selected_count)],
    });
    spec
}

fn panel_control_for(
    kind: AssetCommandKind,
    search: &str,
    selected_count: usize,
) -> PanelControlSpec {
    if kind.is_target_command() {
        target_selector_control(selected_count)
    } else {
        PanelControlSpec::TextInput {
            id: "search".into(),
            label: "Search Assets".into(),
            value: search.into(),
            required: false,
        }
    }
}

fn target_selector_control(selected_count: usize) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: "targets".into(),
        label: "Bodies or Faces".into(),
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
        selected_count,
    }
}

struct AssetBrowserTool {
    kind: AssetCommandKind,
    search: String,
    targets: Vec<String>,
    editing: bool,
}

impl AssetBrowserTool {
    fn new(kind: AssetCommandKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            search: String::new(),
            targets: Vec::new(),
            editing: matches!(mode, ToolLaunchMode::Edit { .. }),
        }
    }

    fn record_target(&mut self, id: &str) {
        if !self.targets.iter().any(|existing| existing == id) {
            self.targets.push(id.to_owned());
        }
    }

    fn apply_panel_edit(&mut self, field_id: &str, value: PanelValue) -> Option<String> {
        if self.kind.is_target_command() {
            let ("targets", PanelValue::Selection(ids)) = (field_id, value) else {
                return None;
            };
            self.targets = ids;
            Some(format!("Selected {} target(s)", self.targets.len()))
        } else {
            let ("search", PanelValue::Text(v)) = (field_id, value) else {
                return None;
            };
            self.search = v;
            Some(format!("Filter set to {:?}", self.search))
        }
    }
}

impl InteractiveTool for AssetBrowserTool {
    fn command_id(&self) -> &str {
        command_meta(self.kind).0
    }

    fn prompt(&self) -> &str {
        if self.editing {
            "Edit asset assignment [Done]:"
        } else if self.kind.is_target_command() {
            "Select bodies or faces [Done]:"
        } else {
            "Browse assets [Done]:"
        }
    }

    fn options(&self) -> &[&str] {
        &["Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        panel_spec_for(self.kind, &self.search, self.targets.len())
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        if !self.kind.is_target_command() {
            return ToolStepOutcome::Rejected {
                reason: "Asset browser does not accept viewport picks".into(),
            };
        }
        let ToolPick::Entity { id, .. } = pick else {
            return ToolStepOutcome::Rejected {
                reason: "Expected a body or face selection".into(),
            };
        };
        self.record_target(&id);
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(format!(
                "Picked target {id} ({} selected)",
                self.targets.len()
            )),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        let Some(message) = self.apply_panel_edit(field_id, value) else {
            return ToolStepOutcome::Rejected {
                reason: format!("unsupported field {field_id:?} for {}", self.command_id()),
            };
        };
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(message),
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("Done") => self.on_enter(),
            _ => ToolStepOutcome::Rejected {
                reason: "expected Done".into(),
            },
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if !self.panel_spec().is_valid() {
            return ToolStepOutcome::Rejected {
                reason: "Select at least one body or face before committing".into(),
            };
        }
        ToolStepOutcome::Committed {
            message: format!("Applied {}", self.command_id()),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", self.command_id()),
        }
    }
}
