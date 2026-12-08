// SPDX-License-Identifier: GPL-2.0-only
//! Shared mock `InteractiveTool` and sample `FeatureSlice`/`CommandSlice` fixtures for Tier-2 tests.

use oblikovati_api::{
    types::BASE_ENVIRONMENT,
    wire::{METHOD_COMMANDS_EXECUTE, METHOD_FEATURES_GET, METHOD_UI_SEARCH},
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, FeatureSlice, InteractiveTool, PanelControlSpec, PanelSection,
    PanelValue, PropertyPanelSpec, RecipeCodec, ShortcutChord, Surface, ToolLaunchMode, ToolPick,
    ToolStepOutcome, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, FeatureId};

pub(crate) struct MockLineTool {
    points: Vec<[f64; 2]>,
    closed: bool,
    editing_target: Option<FeatureId>,
}

impl MockLineTool {
    pub(crate) fn new() -> Self {
        Self {
            points: Vec::new(),
            closed: false,
            editing_target: None,
        }
    }

    pub(crate) fn for_mode(mode: ToolLaunchMode) -> Self {
        match mode {
            ToolLaunchMode::Create => Self::new(),
            ToolLaunchMode::Edit { target_id } => Self {
                points: vec![[0.0, 0.0]],
                closed: false,
                editing_target: Some(target_id),
            },
        }
    }
}

impl InteractiveTool for MockLineTool {
    fn command_id(&self) -> &str {
        "Sketch.Line"
    }

    fn prompt(&self) -> &str {
        if self.editing_target.is_some() {
            "Edit line endpoint [Close/Undo]:"
        } else if self.points.is_empty() {
            "Specify first point:"
        } else {
            "Specify next point [Close/Undo]:"
        }
    }

    fn options(&self) -> &[&str] {
        &["Close", "Undo"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let mut spec = PropertyPanelSpec::new("Sketch.Line", "Line");
        spec.sections.push(PanelSection {
            id: "geometry".into(),
            title: "Geometry".into(),
            collapsed: false,
            controls: vec![PanelControlSpec::QuantityInput {
                id: "length".into(),
                label: "Length".into(),
                dimension: Dimension::Length,
                expression: "10 mm".into(),
                parameter_menu: true,
            }],
        });
        spec
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        match pick {
            ToolPick::Point2D(pt) => {
                self.points.push(pt);
                ToolStepOutcome::Continue {
                    prompt: self.prompt().into(),
                    message: Some(format!("Picked ({}, {})", pt[0], pt[1])),
                }
            }
            _ => ToolStepOutcome::Rejected {
                reason: "expected 2D point pick".into(),
            },
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match (field_id, value) {
            ("length", PanelValue::Quantity(q)) if q.value > 0.0 => ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: Some(format!("Length set to {}", q.value)),
            },
            _ => ToolStepOutcome::Rejected {
                reason: format!("unsupported panel edit {field_id:?}"),
            },
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(coord) => {
                let next = if coord.relative {
                    let prev = self.points.last().copied().unwrap_or([0.0, 0.0]);
                    [prev[0] + coord.x, prev[1] + coord.y]
                } else {
                    [coord.x, coord.y]
                };
                self.points.push(next);
                ToolStepOutcome::Continue {
                    prompt: self.prompt().into(),
                    message: Some(format!("Point ({}, {})", next[0], next[1])),
                }
            }
            CommandToken::Value(dist) if *dist > 0.0 => {
                let prev = self.points.last().copied().unwrap_or([0.0, 0.0]);
                self.points.push([prev[0] + dist, prev[1]]);
                ToolStepOutcome::Continue {
                    prompt: self.prompt().into(),
                    message: Some(format!("Distance {dist}")),
                }
            }
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("Close") => {
                self.closed = true;
                ToolStepOutcome::Committed {
                    message: format!("Closed polyline ({} points)", self.points.len()),
                }
            }
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("Undo") => {
                self.points.pop();
                ToolStepOutcome::Continue {
                    prompt: self.prompt().into(),
                    message: Some("Undid last point".into()),
                }
            }
            _ => ToolStepOutcome::Rejected {
                reason: "expected coordinate, positive distance, Close, or Undo".into(),
            },
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if self.points.len() >= 2 {
            ToolStepOutcome::Committed {
                message: format!("Committed line ({} points)", self.points.len()),
            }
        } else {
            ToolStepOutcome::Cancelled {
                message: "Line cancelled (fewer than 2 points)".into(),
            }
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        if self.points.pop().is_some() {
            return ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: Some("Stepped back one point".into()),
            };
        }
        ToolStepOutcome::Cancelled {
            message: "Line cancelled".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SampleLoftRecipe {
    pub(crate) sections: u32,
}

#[derive(Default)]
pub(crate) struct SampleEvalCtx {
    pub(crate) evaluated: Vec<FeatureId>,
}

fn encode_loft(recipe: &SampleLoftRecipe) -> Result<Vec<u8>, DomainError> {
    Ok(recipe.sections.to_le_bytes().to_vec())
}

fn decode_loft(bytes: &[u8]) -> Result<SampleLoftRecipe, DomainError> {
    let arr: [u8; 4] = bytes.try_into().map_err(|_| DomainError::Validation {
        subject: "SampleLoftRecipe".into(),
        expected: "4 bytes".into(),
    })?;
    Ok(SampleLoftRecipe {
        sections: u32::from_le_bytes(arr),
    })
}

fn handle_loft_wire(req: &str) -> Result<String, DomainError> {
    Ok(format!("loft-ok:{req}"))
}

fn handle_zoom_wire(req: &str) -> Result<String, DomainError> {
    Ok(format!("zoom-ok:{req}"))
}

pub(crate) struct SampleFeatureSlice;

impl CommandSlice for SampleFeatureSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut d = CommandDescriptor::builtin("Create.CustomLoft", "Custom Loft");
        d.tab = "3D Model".into();
        d.category = "Create".into();
        d.alias = "CLOFT".into();
        d.availability = CommandAvailability::RequiresSelection;
        d.keywords = vec!["blend".into(), "multisections".into()];
        Surface::Provided(d)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "Create.CustomLoft".into(),
            command_id: "Create.CustomLoft".into(),
            display_name: "Custom Loft".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+O").unwrap()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "CUSTOMLOFT".into(),
            aliases: vec!["CLOFT".into()],
            syntax: "CUSTOMLOFT <section1> <section2>".into(),
            prompt_options: vec!["Rails".into(), "Closed".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(PropertyPanelSpec::new("Create.CustomLoft", "Custom Loft"))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(MockLineTool::for_mode(mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(vec![
            WireEndpoint::stateless(
                METHOD_COMMANDS_EXECUTE,
                "Execute Custom Loft command",
                handle_loft_wire,
            ),
            WireEndpoint::host_command(METHOD_FEATURES_GET, "Inspect Custom Loft feature"),
        ])
    }
}

impl FeatureSlice for SampleFeatureSlice {
    type Recipe = SampleLoftRecipe;
    type EvalContext<'a> = SampleEvalCtx;
    type EvalOutput = String;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(RecipeCodec {
            section: "features",
            schema_version: 3,
            encode: encode_loft,
            decode: decode_loft,
        })
    }

    fn evaluate(
        &self,
        feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        ctx.evaluated.push(feature_id);
        Surface::Provided(Ok(format!("loft:{}:{}", feature_id.raw(), recipe.sections)))
    }
}

pub(crate) struct SampleCommandSlice;

impl CommandSlice for SampleCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut d = CommandDescriptor::builtin("View.CustomZoomAll", "Custom Zoom All");
        d.tab = "View".into();
        d.category = "Navigate".into();
        d.alias = "CZA".into();
        Surface::Provided(d)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "View.CustomZoomAll".into(),
            command_id: "View.CustomZoomAll".into(),
            display_name: "Custom Zoom All".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+F6").unwrap()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "CUSTOMZOOMALL".into(),
            aliases: vec!["CZA".into()],
            syntax: "CUSTOMZOOMALL".into(),
            prompt_options: Vec::new(),
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(PropertyPanelSpec::new(
            "View.CustomZoomAll",
            "Custom Zoom All",
        ))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(MockLineTool::for_mode(mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(vec![WireEndpoint::stateless(
            METHOD_UI_SEARCH,
            "Zoom all command",
            handle_zoom_wire,
        )])
    }
}
