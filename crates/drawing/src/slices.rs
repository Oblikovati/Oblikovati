// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` implementations for Drawing commands (T08 #4271).

use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandSlice, FeatureSlice, InteractiveTool, PanelMode, PropertyControlSpec, PropertyPanelSpec,
    ShortcutChord, Surface, ToolInput, ToolStepOutcome, TriggerMode, WireMethodSpec,
};
use oblikovati_foundation::DomainError;

/// Exhaustive discriminant over Drawing view, sheet, and annotation commands.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DrawingCommandKind {
    BaseView,
    ProjectedView,
    SectionView,
    DetailView,
    AddSheet,
    AddNote,
    AddDimension,
    AddCenterline,
    AddGdtFrame,
    AddPartsList,
    AddRevisionCloud,
}

impl DrawingCommandKind {
    pub const ALL: &'static [Self] = &[
        Self::BaseView,
        Self::ProjectedView,
        Self::SectionView,
        Self::DetailView,
        Self::AddSheet,
        Self::AddNote,
        Self::AddDimension,
        Self::AddCenterline,
        Self::AddGdtFrame,
        Self::AddPartsList,
        Self::AddRevisionCloud,
    ];
}

struct DrawMeta {
    id: &'static str,
    name: &'static str,
    panel: &'static str,
    alias: &'static str,
    word: &'static str,
    chord: Option<&'static str>,
    wire_method: &'static str,
    prompt: &'static str,
}

fn draw_meta(kind: DrawingCommandKind) -> DrawMeta {
    match kind {
        DrawingCommandKind::BaseView => DrawMeta {
            id: "Drawing.BaseView",
            name: "Base View",
            panel: "Create",
            alias: "BV",
            word: "BASEVIEW",
            chord: Some("Shift+B"),
            wire_method: "drawing.addBaseView",
            prompt: "Select source model, orientation, and sheet origin",
        },
        DrawingCommandKind::ProjectedView => DrawMeta {
            id: "Drawing.ProjectedView",
            name: "Projected View",
            panel: "Create",
            alias: "PV",
            word: "PROJVIEW",
            chord: Some("Shift+P"),
            wire_method: "drawing.addProjectedView",
            prompt: "Select parent view and projection direction",
        },
        DrawingCommandKind::SectionView => DrawMeta {
            id: "Drawing.SectionView",
            name: "Section View",
            panel: "Create",
            alias: "SV",
            word: "SECTVIEW",
            chord: Some("Alt+X"),
            wire_method: "drawing.addSectionView",
            prompt: "Select parent view and section cutting plane",
        },
        DrawingCommandKind::DetailView => DrawMeta {
            id: "Drawing.DetailView",
            name: "Detail View",
            panel: "Create",
            alias: "DV",
            word: "DETAILVIEW",
            chord: Some("Alt+D"),
            wire_method: "drawing.addDetailView",
            prompt: "Select parent view, fence center, and detail scale",
        },
        DrawingCommandKind::AddSheet => DrawMeta {
            id: "Drawing.AddSheet",
            name: "New Sheet",
            panel: "Sheets",
            alias: "NS",
            word: "NEWSHEET",
            chord: Some("Ctrl+Shift+N"),
            wire_method: "drawing.addSheet",
            prompt: "Specify sheet format and paper size",
        },
        DrawingCommandKind::AddNote => DrawMeta {
            id: "Drawing.Note",
            name: "Text Note",
            panel: "Annotate",
            alias: "NT",
            word: "NOTE",
            chord: Some("Alt+N"),
            wire_method: "drawing.addAnnotation",
            prompt: "Pick sheet location and enter annotation text",
        },
        DrawingCommandKind::AddDimension => DrawMeta {
            id: "Drawing.Dimension",
            name: "Drawing Dimension",
            panel: "Annotate",
            alias: "DD",
            word: "DRAWDIM",
            chord: Some("Shift+D"),
            wire_method: "drawing.addAnnotation",
            prompt: "Select two projected endpoints for linear dimension",
        },
        DrawingCommandKind::AddCenterline => DrawMeta {
            id: "Drawing.Centerline",
            name: "Centerline",
            panel: "Annotate",
            alias: "CL",
            word: "CENTERLINE",
            chord: Some("Alt+L"),
            wire_method: "drawing.addAnnotation",
            prompt: "Select two edges or axis endpoints",
        },
        DrawingCommandKind::AddGdtFrame => DrawMeta {
            id: "Drawing.FeatureControlFrame",
            name: "Feature Control Frame",
            panel: "Annotate",
            alias: "GDT",
            word: "FCF",
            chord: Some("Alt+F"),
            wire_method: "drawing.addAnnotation",
            prompt: "Specify GD&T symbol, tolerance, and datum",
        },
        DrawingCommandKind::AddPartsList => DrawMeta {
            id: "Drawing.PartsList",
            name: "Parts List",
            panel: "Table",
            alias: "BOM",
            word: "PARTSLIST",
            chord: Some("Alt+B"),
            wire_method: "drawing.addAnnotation",
            prompt: "Select assembly view and table insertion point",
        },
        DrawingCommandKind::AddRevisionCloud => DrawMeta {
            id: "Drawing.RevisionCloud",
            name: "Revision Cloud",
            panel: "Annotate",
            alias: "RC",
            word: "REVCLOUD",
            chord: Some("Alt+R"),
            wire_method: "drawing.addAnnotation",
            prompt: "Pick revision cloud boundary vertices",
        },
    }
}

/// Vertical `FeatureSlice` for any `DrawingCommandKind`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawingCommandSlice(pub DrawingCommandKind);

pub fn drawing_command_slice(kind: DrawingCommandKind) -> DrawingCommandSlice {
    DrawingCommandSlice(kind)
}

struct DrawingTool {
    kind: DrawingCommandKind,
    prompt: String,
    focused: bool,
}

impl InteractiveTool for DrawingTool {
    fn command_id(&self) -> &str {
        draw_meta(self.kind).id
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let meta = draw_meta(self.kind);
        PropertyPanelSpec::new(meta.id, meta.name, PanelMode::Create).with_section(
            "Options",
            vec![PropertyControlSpec::QuantityExpression {
                id: "scale".into(),
                label: "Scale".into(),
                expression: "1.0".into(),
                unit: "ul".into(),
                allow_parameter_menu: false,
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
        let meta = draw_meta(self.kind);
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
                self.prompt = format!("{}: confirm placement on sheet", meta.name);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: true,
                })
            }
        }
    }
}

impl CommandSlice for DrawingCommandSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let meta = draw_meta(self.0);
        let mut desc = CommandDescriptor::new(meta.id, meta.name);
        desc.tab = "Place Views".into();
        desc.panel = meta.panel.into();
        desc.alias = meta.alias.into();
        desc.environment = Environment(4);
        desc.keywords = vec![
            meta.word.to_ascii_lowercase(),
            meta.alias.to_ascii_lowercase(),
            "drawing".into(),
        ];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = draw_meta(self.0);
        Surface::Provided(vec![BindableOperation {
            id: meta.id.to_ascii_lowercase(),
            command_id: meta.id.into(),
            label: meta.name.into(),
            scope: BindingScope::Environment(4),
            trigger: TriggerMode::PressOnce,
            default_chord: meta.chord.and_then(|c| ShortcutChord::parse(c).ok()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        let meta = draw_meta(self.0);
        Surface::Provided(CommandGrammar::new(
            meta.word,
            &[meta.alias],
            format!("{} <args>", meta.word),
            &[meta.prompt],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let meta = draw_meta(self.0);
        Surface::Provided(
            PropertyPanelSpec::new(meta.id, meta.name, PanelMode::Create).with_section(
                "Options",
                vec![PropertyControlSpec::QuantityExpression {
                    id: "scale".into(),
                    label: "Scale".into(),
                    expression: "1.0".into(),
                    unit: "ul".into(),
                    allow_parameter_menu: false,
                }],
            ),
        )
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        let meta = draw_meta(self.0);
        Surface::Provided(Box::new(DrawingTool {
            kind: self.0,
            prompt: format!("{}: {}", meta.name, meta.prompt),
            focused: false,
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        let meta = draw_meta(self.0);
        Surface::Provided(WireMethodSpec {
            method: meta.wire_method.into(),
            summary: meta.name.into(),
            args_schema_json: "{}".into(),
        })
    }
}

impl FeatureSlice for DrawingCommandSlice {
    fn feature_kind_name(&self) -> &'static str {
        draw_meta(self.0).word
    }

    fn recipe_section_key(&self) -> &'static str {
        "drawing"
    }

    fn supports_browser_edit(&self) -> bool {
        true
    }
}

/// Register every Drawing `FeatureSlice` into `CommandCatalog`.
pub fn register_drawing_commands(catalog: &mut CommandCatalog) -> Result<(), DomainError> {
    for &kind in DrawingCommandKind::ALL {
        catalog.register_feature_slice(&DrawingCommandSlice(kind))?;
    }
    Ok(())
}
