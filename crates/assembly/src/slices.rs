// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` implementations for Assembly commands (T08 #4271).

use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandSlice, FeatureSlice, InteractiveTool, PanelMode, PropertyControlSpec, PropertyPanelSpec,
    ShortcutChord, Surface, ToolInput, ToolStepOutcome, TriggerMode, WireMethodSpec,
};
use oblikovati_foundation::DomainError;

/// Exhaustive discriminant over Assembly modeling & occurrence commands.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AssemblyCommandKind {
    Place,
    PlacePattern,
    CreateSketch,
    LoadFull,
    ToggleGround,
    SuppressOccurrence,
    OverrideAppearance,
    DeleteOccurrence,
}

impl AssemblyCommandKind {
    pub const ALL: &'static [Self] = &[
        Self::Place,
        Self::PlacePattern,
        Self::CreateSketch,
        Self::LoadFull,
        Self::ToggleGround,
        Self::SuppressOccurrence,
        Self::OverrideAppearance,
        Self::DeleteOccurrence,
    ];
}

struct AsmMeta {
    id: &'static str,
    name: &'static str,
    panel: &'static str,
    alias: &'static str,
    word: &'static str,
    chord: Option<&'static str>,
    wire_method: &'static str,
    prompt: &'static str,
}

fn asm_meta(kind: AssemblyCommandKind) -> AsmMeta {
    match kind {
        AssemblyCommandKind::Place => AsmMeta {
            id: "Assembly.Place",
            name: "Place Component",
            panel: "Component",
            alias: "P",
            word: "PLACE",
            chord: Some("Shift+P"),
            wire_method: "assembly.place",
            prompt: "Select component file and placement origin",
        },
        AssemblyCommandKind::PlacePattern => AsmMeta {
            id: "Assembly.Pattern",
            name: "Pattern Component",
            panel: "Pattern",
            alias: "APAT",
            word: "ASMPATTERN",
            chord: Some("Ctrl+Shift+A"),
            wire_method: "assembly.addPattern",
            prompt: "Select occurrences, count, and spacing",
        },
        AssemblyCommandKind::CreateSketch => AsmMeta {
            id: "Assembly.CreateSketch",
            name: "Start 2D Sketch",
            panel: "Sketch",
            alias: "ASK",
            word: "ASMSKETCH",
            chord: Some("Ctrl+Shift+K"),
            wire_method: "sketch.create",
            prompt: "Select assembly plane for layout sketch",
        },
        AssemblyCommandKind::LoadFull => AsmMeta {
            id: "Assembly.LoadFull",
            name: "Load Full",
            panel: "Express",
            alias: "LFULL",
            word: "LOADFULL",
            chord: Some("Alt+F"),
            wire_method: "assembly.loadFull",
            prompt: "Promote Express occurrences to Full B-Rep",
        },
        AssemblyCommandKind::ToggleGround => AsmMeta {
            id: "Assembly.ToggleGround",
            name: "Grounded",
            panel: "Position",
            alias: "GRD",
            word: "GROUND",
            chord: Some("Alt+G"),
            wire_method: "assembly.setGrounded",
            prompt: "Select occurrence to ground or unground",
        },
        AssemblyCommandKind::SuppressOccurrence => AsmMeta {
            id: "Assembly.Suppress",
            name: "Suppress Occurrence",
            panel: "Component",
            alias: "ASUP",
            word: "SUPPRESS",
            chord: Some("Alt+U"),
            wire_method: "assembly.setSuppressed",
            prompt: "Select occurrence to suppress",
        },
        AssemblyCommandKind::OverrideAppearance => AsmMeta {
            id: "Assembly.OverrideAppearance",
            name: "Override Appearance",
            panel: "Tools",
            alias: "AOA",
            word: "OVERRIDEAPP",
            chord: Some("Alt+O"),
            wire_method: "assembly.overrideAppearance",
            prompt: "Select occurrence and appearance preset",
        },
        AssemblyCommandKind::DeleteOccurrence => AsmMeta {
            id: "Assembly.DeleteOccurrence",
            name: "Delete Occurrence",
            panel: "Component",
            alias: "ADEL",
            word: "DELOCC",
            chord: Some("Alt+Delete"),
            wire_method: "assembly.delete",
            prompt: "Select occurrence to delete",
        },
    }
}

/// Vertical `FeatureSlice` for any `AssemblyCommandKind`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssemblyCommandSlice(pub AssemblyCommandKind);

pub fn assembly_command_slice(kind: AssemblyCommandKind) -> AssemblyCommandSlice {
    AssemblyCommandSlice(kind)
}

struct AssemblyTool {
    kind: AssemblyCommandKind,
    prompt: String,
    focused: bool,
}

impl InteractiveTool for AssemblyTool {
    fn command_id(&self) -> &str {
        asm_meta(self.kind).id
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let meta = asm_meta(self.kind);
        PropertyPanelSpec::new(meta.id, meta.name, PanelMode::Create).with_section(
            "Component",
            vec![PropertyControlSpec::Text {
                id: "component_path".into(),
                label: "Component".into(),
                value: String::new(),
            }],
        )
    }

    fn prompt(&self) -> &str {
        &self.prompt
    }

    fn is_dimension_input_focused(&self) -> bool {
        self.focused
    }

    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError> {
        let meta = asm_meta(self.kind);
        match input {
            ToolInput::Confirm => Ok(ToolStepOutcome::Commit {
                summary: format!("Committed {}", meta.name),
            }),
            ToolInput::Cancel => Ok(ToolStepOutcome::Cancelled),
            ToolInput::PanelFieldEdit { field, value } => {
                self.prompt = format!("{}: set {field}={value}", meta.name);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: self.focused,
                })
            }
            ToolInput::ViewportPick(_) | ToolInput::CommandToken(_) => {
                self.focused = true;
                self.prompt = format!("{}: confirm placement", meta.name);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: true,
                })
            }
        }
    }
}

impl CommandSlice for AssemblyCommandSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let meta = asm_meta(self.0);
        let mut desc = CommandDescriptor::new(meta.id, meta.name);
        desc.tab = "Assemble".into();
        desc.panel = meta.panel.into();
        desc.alias = meta.alias.into();
        desc.environment = Environment(3);
        desc.keywords = vec![
            meta.word.to_ascii_lowercase(),
            meta.alias.to_ascii_lowercase(),
            "assembly".into(),
        ];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = asm_meta(self.0);
        Surface::Provided(vec![BindableOperation {
            id: meta.id.to_ascii_lowercase(),
            command_id: meta.id.into(),
            label: meta.name.into(),
            scope: BindingScope::Environment(3),
            trigger: TriggerMode::PressOnce,
            default_chord: meta.chord.and_then(|c| ShortcutChord::parse(c).ok()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        let meta = asm_meta(self.0);
        Surface::Provided(CommandGrammar::new(
            meta.word,
            &[meta.alias],
            format!("{} <args>", meta.word),
            &[meta.prompt],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let meta = asm_meta(self.0);
        Surface::Provided(
            PropertyPanelSpec::new(meta.id, meta.name, PanelMode::Create).with_section(
                "Component",
                vec![PropertyControlSpec::Text {
                    id: "component_path".into(),
                    label: "Component".into(),
                    value: String::new(),
                }],
            ),
        )
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        let meta = asm_meta(self.0);
        Surface::Provided(Box::new(AssemblyTool {
            kind: self.0,
            prompt: format!("{}: {}", meta.name, meta.prompt),
            focused: false,
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        let meta = asm_meta(self.0);
        Surface::Provided(WireMethodSpec {
            method: meta.wire_method.into(),
            summary: meta.name.into(),
            args_schema_json: "{}".into(),
        })
    }
}

impl FeatureSlice for AssemblyCommandSlice {
    fn feature_kind_name(&self) -> &'static str {
        asm_meta(self.0).word
    }

    fn recipe_section_key(&self) -> &'static str {
        "assembly"
    }

    fn supports_browser_edit(&self) -> bool {
        true
    }
}

/// Register every Assembly `FeatureSlice` into `CommandCatalog`.
pub fn register_assembly_commands(catalog: &mut CommandCatalog) -> Result<(), DomainError> {
    for &kind in AssemblyCommandKind::ALL {
        catalog.register_feature_slice(&AssemblyCommandSlice(kind))?;
    }
    Ok(())
}
