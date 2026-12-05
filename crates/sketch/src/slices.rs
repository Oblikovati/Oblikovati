// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` implementations for all 26 `SketchToolKind`
//! and 11 `SketchConstraintKind` variants (T05 #4268, ADR-0048).

use crate::{
    model2d::SketchConstraintKind,
    tool_catalog::{SketchToolKind, tool_meta},
};
use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandSlice, CommandToken, CustomViewId, FeatureSlice, InteractiveTool, PanelMode,
    PropertyControlSpec, PropertyPanelSpec, ShortcutChord, Surface, ToolInput, ToolStepOutcome,
    TriggerMode, WireMethodSpec,
};
use oblikovati_foundation::DomainError;

struct SketchPlacementTool {
    command_id: &'static str,
    title: &'static str,
    custom_view: Option<CustomViewId>,
    supports_dimension_box: bool,
    dimension_box_focused: bool,
    step: usize,
    prompt: String,
}

impl InteractiveTool for SketchPlacementTool {
    fn command_id(&self) -> &str {
        self.command_id
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let mut spec = PropertyPanelSpec::new(self.command_id, self.title, PanelMode::Create);
        if let Some(view) = &self.custom_view {
            spec = spec.with_custom_view(view.clone());
        }
        spec
    }

    fn prompt(&self) -> &str {
        &self.prompt
    }

    fn is_dimension_input_focused(&self) -> bool {
        self.dimension_box_focused
    }

    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError> {
        match input {
            ToolInput::CommandToken(CommandToken::CoordAbs(_))
            | ToolInput::CommandToken(CommandToken::CoordRel(_))
            | ToolInput::ViewportPick(_) => {
                self.step += 1;
                self.dimension_box_focused = self.supports_dimension_box;
                self.prompt = format!("{}: specify next point or dimension", self.title);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: self.dimension_box_focused,
                })
            }
            ToolInput::Confirm => Ok(ToolStepOutcome::Commit {
                summary: format!("Committed {} ({} step(s))", self.title, self.step),
            }),
            ToolInput::Cancel => Ok(ToolStepOutcome::Cancelled),
            ToolInput::PanelFieldEdit { field, value } => {
                self.prompt = format!("{}: updated {field}={value}", self.title);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: self.dimension_box_focused,
                })
            }
            ToolInput::CommandToken(_) => Ok(ToolStepOutcome::Continue {
                prompt: self.prompt.clone(),
                dimension_box_focused: self.dimension_box_focused,
            }),
        }
    }
}

struct SketchToolSlice(SketchToolKind);

impl CommandSlice for SketchToolSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let meta = tool_meta(self.0);
        let mut desc = CommandDescriptor::new(meta.id, meta.display_name);
        desc.tab = "Sketch".into();
        desc.panel = meta.panel.into();
        desc.alias = meta.alias.into();
        desc.environment = Environment(2);
        desc.keywords = vec![
            meta.word.to_ascii_lowercase(),
            meta.panel.to_ascii_lowercase(),
        ];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = tool_meta(self.0);
        let mut ops = vec![BindableOperation {
            id: meta.id.to_ascii_lowercase(),
            command_id: meta.id.into(),
            label: meta.display_name.into(),
            scope: BindingScope::Environment(2),
            trigger: TriggerMode::PressOnce,
            default_chord: meta.chord.and_then(|c| ShortcutChord::parse(c).ok()),
        }];
        if self.0 == SketchToolKind::Line {
            ops.push(BindableOperation {
                id: "sketch.line.tangent_arc".into(),
                command_id: "Sketch.Line".into(),
                label: "Toggle Tangent Arc".into(),
                scope: BindingScope::ActiveTool("Sketch.Line".into()),
                trigger: TriggerMode::PressOnce,
                default_chord: ShortcutChord::parse("Alt+A").ok(),
            });
        }
        Surface::Provided(ops)
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        let meta = tool_meta(self.0);
        Surface::Provided(CommandGrammar::new(
            meta.word,
            &[meta.alias],
            format!("{} <points|options>", meta.word),
            &["Specify first point or pick geometry"],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let meta = tool_meta(self.0);
        let mut spec = PropertyPanelSpec::new(meta.id, meta.display_name, PanelMode::Create)
            .with_section(
                "Options",
                vec![PropertyControlSpec::Toggle {
                    id: "construction".into(),
                    label: "Construction".into(),
                    value: false,
                }],
            );
        if let Some(view) = meta.custom_view {
            spec = spec.with_custom_view(view);
        }
        Surface::Provided(spec)
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        let meta = tool_meta(self.0);
        Surface::Provided(Box::new(SketchPlacementTool {
            command_id: meta.id,
            title: meta.display_name,
            custom_view: meta.custom_view,
            supports_dimension_box: meta.supports_dimension_box,
            dimension_box_focused: false,
            step: 0,
            prompt: format!("{}: specify start point", meta.display_name),
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        let meta = tool_meta(self.0);
        Surface::Provided(WireMethodSpec {
            method: meta.wire_method.into(),
            summary: meta.display_name.into(),
            args_schema_json: "{}".into(),
        })
    }
}

impl FeatureSlice for SketchToolSlice {
    fn feature_kind_name(&self) -> &'static str {
        tool_meta(self.0).word
    }

    fn recipe_section_key(&self) -> &'static str {
        "sketches"
    }

    fn supports_browser_edit(&self) -> bool {
        true
    }
}

fn constraint_meta(
    kind: SketchConstraintKind,
) -> (
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
) {
    match kind {
        SketchConstraintKind::Coincident => {
            ("Sketch.Constrain.Coincident", "Coincident", "COINC", None)
        }
        SketchConstraintKind::Collinear => {
            ("Sketch.Constrain.Collinear", "Collinear", "COLL", None)
        }
        SketchConstraintKind::Concentric => {
            ("Sketch.Constrain.Concentric", "Concentric", "CONC", None)
        }
        SketchConstraintKind::Equal => ("Sketch.Constrain.Equal", "Equal", "EQ", None),
        SketchConstraintKind::Fix => ("Sketch.Constrain.Fix", "Fix", "FIX", None),
        SketchConstraintKind::Horizontal => {
            ("Sketch.Constrain.Horizontal", "Horizontal", "HORIZ", None)
        }
        SketchConstraintKind::Vertical => ("Sketch.Constrain.Vertical", "Vertical", "VERT", None),
        SketchConstraintKind::Parallel => ("Sketch.Constrain.Parallel", "Parallel", "PAR", None),
        SketchConstraintKind::Perpendicular => (
            "Sketch.Constrain.Perpendicular",
            "Perpendicular",
            "PERP",
            None,
        ),
        SketchConstraintKind::Tangent => ("Sketch.Constrain.Tangent", "Tangent", "TAN", None),
        SketchConstraintKind::GeneralDimension => (
            "Sketch.Dimension",
            "General Dimension",
            "DIM",
            Some("Shift+D"),
        ),
    }
}

struct SketchConstraintSlice(SketchConstraintKind);

impl CommandSlice for SketchConstraintSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let (id, name, alias, _) = constraint_meta(self.0);
        let mut desc = CommandDescriptor::new(id, name);
        desc.tab = "Sketch".into();
        desc.panel = "Constrain".into();
        desc.alias = alias.into();
        desc.environment = Environment(2);
        desc.keywords = vec!["constrain".into(), name.to_ascii_lowercase()];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let (id, name, _, chord) = constraint_meta(self.0);
        Surface::Provided(vec![BindableOperation {
            id: id.to_ascii_lowercase(),
            command_id: id.into(),
            label: name.into(),
            scope: BindingScope::Environment(2),
            trigger: TriggerMode::PressOnce,
            default_chord: chord.and_then(|c| ShortcutChord::parse(c).ok()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        let (_, name, alias, _) = constraint_meta(self.0);
        Surface::Provided(CommandGrammar::new(
            alias,
            &[alias],
            format!("{alias} <entity1> [entity2]"),
            &[name],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let (id, name, _, _) = constraint_meta(self.0);
        Surface::Provided(PropertyPanelSpec::new(id, name, PanelMode::Create))
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        let (id, name, _, _) = constraint_meta(self.0);
        Surface::Provided(Box::new(SketchPlacementTool {
            command_id: id,
            title: name,
            custom_view: None,
            supports_dimension_box: self.0 == SketchConstraintKind::GeneralDimension,
            dimension_box_focused: false,
            step: 0,
            prompt: format!("{name}: select geometry"),
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        let (_, name, _, _) = constraint_meta(self.0);
        let method = if self.0 == SketchConstraintKind::GeneralDimension {
            "sketch.addDimension"
        } else {
            "sketch.addConstraint"
        };
        Surface::Provided(WireMethodSpec {
            method: method.into(),
            summary: name.into(),
            args_schema_json: "{}".into(),
        })
    }
}

impl FeatureSlice for SketchConstraintSlice {
    fn feature_kind_name(&self) -> &'static str {
        constraint_meta(self.0).2
    }

    fn recipe_section_key(&self) -> &'static str {
        "sketches"
    }

    fn supports_browser_edit(&self) -> bool {
        true
    }
}

/// Start an interactive sketch placement tool for a given `SketchToolKind`.
pub fn start_sketch_tool(kind: SketchToolKind) -> Box<dyn InteractiveTool> {
    match SketchToolSlice(kind).start_tool() {
        Surface::Provided(tool) => tool,
        Surface::NotApplicable(_) => Box::new(SketchPlacementTool {
            command_id: "Sketch.Line",
            title: "Line",
            custom_view: None,
            supports_dimension_box: true,
            dimension_box_focused: false,
            step: 0,
            prompt: "Specify start point".into(),
        }),
    }
}

/// Exhaustively register all 26 `SketchToolKind` and 11 `SketchConstraintKind` slices into `CommandCatalog`.
pub fn register_sketch_slices(catalog: &mut CommandCatalog) -> Result<(), DomainError> {
    for &tool in SketchToolKind::ALL {
        catalog.register_feature_slice(&SketchToolSlice(tool))?;
    }
    for &constraint in SketchConstraintKind::ALL {
        catalog.register_feature_slice(&SketchConstraintSlice(constraint))?;
    }
    Ok(())
}
