// SPDX-License-Identifier: GPL-2.0-only
//! Vertical-slice command contracts for Material Browser, Appearance Browser, Clear Appearance, and Adjust Appearance.

use crate::{
    AssetCodec, AssetWireService, ColorSchemeRegistry, DocumentAssets, ProjectAssetLibrary,
    ScopedAssets,
};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, LARGE_ICON_BUTTON, PART_RIBBON},
    wire::{
        METHOD_APPEARANCES_LIST, METHOD_COLOR_SCHEMES_LIST, METHOD_MATERIALS_LIST,
        METHOD_MODEL_ASSIGN_APPEARANCE,
    },
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, ShortcutChord, Surface, ToolLaunchMode, ToolPick,
    ToolStepOutcome, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::DomainError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AssetCommandKind {
    MaterialBrowser,
    AppearanceBrowser,
    ClearAppearance,
    AdjustAppearance,
}

/// Vertical-slice [`CommandSlice`] covering Material Browser, Appearance Browser, Clear Appearance, and Adjust Appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetCommandSlice(AssetCommandKind);

impl AssetCommandSlice {
    pub const fn material_browser() -> Self {
        Self(AssetCommandKind::MaterialBrowser)
    }

    pub const fn appearance_browser() -> Self {
        Self(AssetCommandKind::AppearanceBrowser)
    }

    pub const fn clear_appearance() -> Self {
        Self(AssetCommandKind::ClearAppearance)
    }

    pub const fn adjust_appearance() -> Self {
        Self(AssetCommandKind::AdjustAppearance)
    }

    /// Return all four canonical asset commands for catalog/router registration.
    pub const fn all() -> [Self; 4] {
        [
            Self::material_browser(),
            Self::appearance_browser(),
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
        let (word, alias, syntax) = match self.0 {
            AssetCommandKind::MaterialBrowser => ("MATERIAL", "MAT", "MATERIAL [search]"),
            AssetCommandKind::AppearanceBrowser => ("APPEARANCE", "APP", "APPEARANCE [search]"),
            AssetCommandKind::ClearAppearance => ("CLEARAPPEARANCE", "CA", "CLEARAPPEARANCE"),
            AssetCommandKind::AdjustAppearance => {
                ("ADJUSTAPPEARANCE", "AA", "ADJUSTAPPEARANCE <id>")
            }
        };
        Surface::Provided(CommandBarGrammar {
            primary_word: word.into(),
            aliases: vec![alias.into()],
            syntax: syntax.into(),
            prompt_options: vec!["Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(panel_spec_for(self.0))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(AssetBrowserTool::new(self.0, mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        let table = match self.0 {
            AssetCommandKind::MaterialBrowser => MATERIAL_ENDPOINTS,
            AssetCommandKind::AppearanceBrowser => APPEARANCE_ENDPOINTS,
            AssetCommandKind::ClearAppearance | AssetCommandKind::AdjustAppearance => {
                ASSIGN_ENDPOINTS
            }
        };
        Surface::Provided(table.iter().map(|&(m, d, h)| endpoint(m, d, h)).collect())
    }
}

type WireFn = fn(&str) -> Result<String, DomainError>;

const MATERIAL_ENDPOINTS: &[(&str, &str, WireFn)] = &[
    (METHOD_MATERIALS_LIST, "List materials", wire_list_materials),
    (
        METHOD_COLOR_SCHEMES_LIST,
        "List color schemes",
        wire_schemes,
    ),
];
const APPEARANCE_ENDPOINTS: &[(&str, &str, WireFn)] = &[(
    METHOD_APPEARANCES_LIST,
    "List appearances",
    wire_list_appearances,
)];
const ASSIGN_ENDPOINTS: &[(&str, &str, WireFn)] = &[(
    METHOD_MODEL_ASSIGN_APPEARANCE,
    "Validate appearance",
    wire_validate_assign,
)];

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
        AssetCommandKind::ClearAppearance => CLEAR_META,
        AssetCommandKind::AdjustAppearance => ADJUST_META,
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

fn panel_spec_for(kind: AssetCommandKind) -> PropertyPanelSpec {
    let (id, title, _, _) = command_meta(kind);
    let mut spec = PropertyPanelSpec::new(id, title);
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: title.into(),
        collapsed: false,
        controls: vec![panel_control_for(kind)],
    });
    spec
}

fn panel_control_for(kind: AssetCommandKind) -> PanelControlSpec {
    match kind {
        AssetCommandKind::ClearAppearance | AssetCommandKind::AdjustAppearance => {
            PanelControlSpec::Selector {
                id: "targets".into(),
                label: "Bodies or Faces".into(),
                kind: SelectorKind::Face,
                min_count: 1,
                max_count: None,
                selected_count: 0,
            }
        }
        _ => PanelControlSpec::TextInput {
            id: "search".into(),
            label: "Search Assets".into(),
            value: String::new(),
            required: false,
        },
    }
}

fn endpoint(
    method: &'static str,
    description: &'static str,
    handler: fn(&str) -> Result<String, DomainError>,
) -> WireEndpoint {
    WireEndpoint {
        method,
        description,
        handler,
    }
}

fn query_builtin(method: &str, req: &str) -> Result<String, DomainError> {
    let catalog = AssetCodec::load_builtin_catalog().map_err(|e| validation(method, e))?;
    let empty_doc = DocumentAssets::default();
    let empty_proj = ProjectAssetLibrary::default();
    let mats = ScopedAssets {
        document: empty_doc.materials(),
        project: empty_proj.materials(),
        builtin: catalog.materials(),
    };
    let apps = ScopedAssets {
        document: empty_doc.appearances(),
        project: empty_proj.appearances(),
        builtin: catalog.appearances(),
    };
    let bytes = AssetWireService::query(&mats, &apps, method, req.as_bytes())
        .map_err(|e| validation(method, e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| validation(method, e.to_string()))
}

fn wire_list_materials(req: &str) -> Result<String, DomainError> {
    query_builtin(METHOD_MATERIALS_LIST, req)
}

fn wire_list_appearances(req: &str) -> Result<String, DomainError> {
    query_builtin(METHOD_APPEARANCES_LIST, req)
}

fn wire_schemes(req: &str) -> Result<String, DomainError> {
    let mut reg = ColorSchemeRegistry::default();
    let bytes =
        AssetWireService::apply_color_scheme(&mut reg, METHOD_COLOR_SCHEMES_LIST, req.as_bytes())
            .map_err(|e| validation(METHOD_COLOR_SCHEMES_LIST, e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| validation(METHOD_COLOR_SCHEMES_LIST, e.to_string()))
}

fn wire_validate_assign(req: &str) -> Result<String, DomainError> {
    let catalog = AssetCodec::load_builtin_catalog()
        .map_err(|e| validation(METHOD_MODEL_ASSIGN_APPEARANCE, e))?;
    let doc = DocumentAssets::default();
    let proj = ProjectAssetLibrary::default();
    AssetWireService::prepare_assignment(
        &doc,
        &proj,
        &catalog,
        METHOD_MODEL_ASSIGN_APPEARANCE,
        req.as_bytes(),
        |_, _| Ok(()),
    )
    .map_err(|e| validation(METHOD_MODEL_ASSIGN_APPEARANCE, e.to_string()))?;
    Ok("{\"ok\":true}".into())
}

fn validation(subject: &str, expected: String) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected,
    }
}

struct AssetBrowserTool {
    kind: AssetCommandKind,
    search: String,
    editing: bool,
}

impl AssetBrowserTool {
    fn new(kind: AssetCommandKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            search: String::new(),
            editing: matches!(mode, ToolLaunchMode::Edit { .. }),
        }
    }
}

impl InteractiveTool for AssetBrowserTool {
    fn command_id(&self) -> &str {
        match self.kind {
            AssetCommandKind::MaterialBrowser => "Tools.MaterialBrowser",
            AssetCommandKind::AppearanceBrowser => "Tools.AppearanceBrowser",
            AssetCommandKind::ClearAppearance => "Tools.ClearAppearance",
            AssetCommandKind::AdjustAppearance => "Tools.AdjustAppearance",
        }
    }

    fn prompt(&self) -> &str {
        if self.editing {
            "Edit asset assignment [Done]:"
        } else {
            "Select asset or target [Done]:"
        }
    }

    fn options(&self) -> &[&str] {
        &["Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        panel_spec_for(self.kind)
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        match pick {
            ToolPick::Entity { id, role } => ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: Some(format!("Selected {role} {id}")),
            },
            _ => ToolStepOutcome::Rejected {
                reason: "expected entity pick".into(),
            },
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match (field_id, value) {
            ("search", PanelValue::Text(v)) => {
                self.search = v;
                ToolStepOutcome::Continue {
                    prompt: self.prompt().into(),
                    message: Some(format!("Asset filter set to {:?}", self.search)),
                }
            }
            _ => ToolStepOutcome::Rejected {
                reason: format!("unsupported field {field_id:?}"),
            },
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("Done") => self.on_enter(),
            CommandToken::Keyword(word) => ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: Some(format!("Asset command token: {word}")),
            },
            _ => ToolStepOutcome::Rejected {
                reason: "expected asset keyword or Done".into(),
            },
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: format!("Completed {}", self.command_id()),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", self.command_id()),
        }
    }
}
