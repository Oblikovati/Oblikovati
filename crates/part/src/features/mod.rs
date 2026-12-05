// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` modules for all 16 `PartFeatureKind` variants (T07 #4270).

mod specs;
pub(crate) mod wire;

use crate::{
    document::PartDocument,
    features::specs::{build_panel_spec, extra_datum_descriptors, feature_meta},
    graph::{PartFeatureKind, PartFeatureRecipe},
};
use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandSlice, CommandToken, FeatureSlice, InteractiveTool, PanelMode, PropertyPanelSpec,
    ShortcutChord, Surface, ToolInput, ToolStepOutcome, TriggerMode, WireMethodSpec,
};
use oblikovati_foundation::{DomainError, FeatureId};

/// Exhaustive vertical slice covering all 16 `PartFeatureKind` variants across every
/// delivery surface (Ribbon, Command Search, Marking Menu, Shortcuts, Command Bar,
/// Declarative PropertyPanel, InteractiveTool, Model Browser Edit, and Wire API).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PartFeatureSlice(pub PartFeatureKind);

/// Lookup the vertical `PartFeatureSlice` for any `PartFeatureKind`.
pub fn part_feature_slice(kind: PartFeatureKind) -> PartFeatureSlice {
    PartFeatureSlice(kind)
}

impl CommandSlice for PartFeatureSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let meta = feature_meta(self.0);
        let mut desc = CommandDescriptor::new(meta.id, meta.display_name);
        desc.tab = "3D Model".into();
        desc.panel = meta.panel.into();
        desc.alias = meta.alias.into();
        desc.environment = Environment(1);
        desc.keywords = vec![
            meta.word.to_ascii_lowercase(),
            meta.alias.to_ascii_lowercase(),
            meta.panel.to_ascii_lowercase(),
        ];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = feature_meta(self.0);
        Surface::Provided(vec![BindableOperation {
            id: meta.id.to_ascii_lowercase(),
            command_id: meta.id.into(),
            label: meta.display_name.into(),
            scope: BindingScope::Environment(1),
            trigger: TriggerMode::PressOnce,
            default_chord: meta.chord.and_then(|c| ShortcutChord::parse(c).ok()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        let meta = feature_meta(self.0);
        Surface::Provided(CommandGrammar::new(
            meta.word,
            &[meta.alias],
            format!("{} <args>", meta.word),
            &[meta.prompt],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(build_panel_spec(self.0, PanelMode::Create, None))
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(PartFeatureTool::create(self.0)))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        let meta = feature_meta(self.0);
        Surface::Provided(WireMethodSpec {
            method: meta.wire_method.into(),
            summary: meta.display_name.into(),
            args_schema_json: "{}".into(),
        })
    }
}

impl FeatureSlice for PartFeatureSlice {
    fn feature_kind_name(&self) -> &'static str {
        feature_meta(self.0).word
    }

    fn recipe_section_key(&self) -> &'static str {
        "partFeatures"
    }

    fn supports_browser_edit(&self) -> bool {
        true
    }
}

struct PartFeatureTool {
    kind: PartFeatureKind,
    mode: PanelMode,
    spec: PropertyPanelSpec,
    prompt: String,
    step: usize,
    dimension_box_focused: bool,
}

impl PartFeatureTool {
    fn create(kind: PartFeatureKind) -> Self {
        let meta = feature_meta(kind);
        Self {
            kind,
            mode: PanelMode::Create,
            spec: build_panel_spec(kind, PanelMode::Create, None),
            prompt: format!("{}: {}", meta.display_name, meta.prompt),
            step: 0,
            dimension_box_focused: false,
        }
    }

    fn edit(recipe: &PartFeatureRecipe) -> Self {
        let kind = recipe.kind();
        let meta = feature_meta(kind);
        let mode = PanelMode::Edit(recipe.id);
        Self {
            kind,
            mode,
            spec: build_panel_spec(kind, mode, Some(recipe)),
            prompt: format!(
                "Edit {} ({}): adjust parameters or confirm",
                meta.display_name, recipe.name
            ),
            step: 0,
            dimension_box_focused: true,
        }
    }
}

impl InteractiveTool for PartFeatureTool {
    fn command_id(&self) -> &str {
        feature_meta(self.kind).id
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        self.spec.clone()
    }

    fn prompt(&self) -> &str {
        &self.prompt
    }

    fn is_dimension_input_focused(&self) -> bool {
        self.dimension_box_focused
    }

    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError> {
        let meta = feature_meta(self.kind);
        match input {
            ToolInput::CommandToken(CommandToken::Quantity { value, .. }) => {
                self.step += 1;
                self.dimension_box_focused = true;
                self.prompt = format!(
                    "{}: value {value} applied; press Enter to commit",
                    meta.display_name
                );
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: true,
                })
            }
            ToolInput::CommandToken(_) | ToolInput::ViewportPick(_) => {
                self.step += 1;
                self.dimension_box_focused = true;
                self.prompt = format!(
                    "{}: selection {} recorded; enter value or Confirm",
                    meta.display_name, self.step
                );
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: true,
                })
            }
            ToolInput::PanelFieldEdit { field, value } => {
                self.step += 1;
                self.prompt = format!("{}: set {field}={value}", meta.display_name);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: self.dimension_box_focused,
                })
            }
            ToolInput::Confirm => {
                let summary = match self.mode {
                    PanelMode::Create => format!("Created {}", meta.display_name),
                    PanelMode::Edit(id) => format!("Updated {} ({id})", meta.display_name),
                };
                Ok(ToolStepOutcome::Commit { summary })
            }
            ToolInput::Cancel => Ok(ToolStepOutcome::Cancelled),
        }
    }
}

/// Open the Model Browser Edit tool (`PanelMode::Edit(id)`) for ANY feature in `PartDocument`.
/// Used uniformly by both Model Browser right-click Edit and double-click Edit (T07 #4270).
pub fn edit_feature_tool(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let recipe = doc
        .features()
        .get(id)
        .ok_or_else(|| DomainError::NotFound {
            kind: "Feature",
            key: id.to_string(),
        })?;
    Ok(Box::new(PartFeatureTool::edit(recipe)))
}

/// Register every `PartFeatureKind` slice (plus the 8 extra datum constructors) into
/// `CommandCatalog` (which also populates `KeyboardRouter` and Command Bar grammars).
pub fn register_part_commands(catalog: &mut CommandCatalog) -> Result<(), DomainError> {
    for &kind in PartFeatureKind::ALL {
        let slice = PartFeatureSlice(kind);
        catalog.register_feature_slice(&slice)?;
    }
    for extra in extra_datum_descriptors() {
        catalog.register_descriptor(extra)?;
    }
    Ok(())
}
