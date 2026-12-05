// SPDX-License-Identifier: GPL-2.0-only
//! Shared mock `InteractiveTool` and sample `FeatureSlice`/`CommandSlice` fixtures for Tier-2 tests.

use oblikovati_api::{
    types::BASE_ENVIRONMENT,
    wire::{METHOD_COMMANDS_EXECUTE, METHOD_UI_SEARCH},
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CodecSpec, CommandBarGrammar, CommandDescriptor, CommandSlice,
    CommandToken, EvaluateSpec, FeatureSlice, InteractiveTool, PanelControlSpec, PanelSection,
    PanelValue, PropertyPanelSpec, ShortcutChord, Surface, ToolPick, ToolStepOutcome, TriggerMode,
    WireHandlerSpec,
};
use oblikovati_foundation::Dimension;

pub(crate) struct MockLineTool {
    points: Vec<[f64; 2]>,
    closed: bool,
}

impl MockLineTool {
    pub(crate) fn new() -> Self {
        Self {
            points: Vec::new(),
            closed: false,
        }
    }
}

impl InteractiveTool for MockLineTool {
    fn command_id(&self) -> &str {
        "Sketch.Line"
    }

    fn prompt(&self) -> &str {
        if self.points.is_empty() {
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

pub(crate) struct SampleFeatureSlice;

impl FeatureSlice for SampleFeatureSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut d = CommandDescriptor::builtin("Create.Loft", "Loft");
        d.tab = "3D Model".into();
        d.category = "Create".into();
        d.alias = "LOFT".into();
        d.keywords = vec!["blend".into(), "sections".into()];
        Surface::Provided(d)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "Create.Loft".into(),
            command_id: "Create.Loft".into(),
            display_name: "Loft".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+O").unwrap()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "LOFT".into(),
            aliases: vec!["LF".into()],
            syntax: "LOFT <section1> <section2>".into(),
            prompt_options: vec!["Rails".into(), "Closed".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(PropertyPanelSpec::new("Create.Loft", "Loft"))
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(MockLineTool::new()))
    }

    fn wire_handler(&self) -> Surface<WireHandlerSpec> {
        Surface::Provided(WireHandlerSpec {
            method: METHOD_COMMANDS_EXECUTE,
            description: "Execute Loft command",
        })
    }

    fn codec(&self) -> Surface<CodecSpec> {
        Surface::Provided(CodecSpec {
            section: "features",
            schema_version: 3,
        })
    }

    fn evaluate(&self) -> Surface<EvaluateSpec> {
        Surface::Provided(EvaluateSpec {
            stage: "part",
            deterministic: true,
        })
    }
}

pub(crate) struct SampleCommandSlice;

impl CommandSlice for SampleCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut d = CommandDescriptor::builtin("View.ZoomAll", "Zoom All");
        d.tab = "View".into();
        d.category = "Navigate".into();
        d.alias = "ZA".into();
        Surface::Provided(d)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "View.ZoomAll".into(),
            command_id: "View.ZoomAll".into(),
            display_name: "Zoom All".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+F6").unwrap()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "ZOOMALL".into(),
            aliases: vec!["ZA".into()],
            syntax: "ZOOMALL".into(),
            prompt_options: Vec::new(),
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(PropertyPanelSpec::new("View.ZoomAll", "Zoom All"))
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(MockLineTool::new()))
    }

    fn wire_handler(&self) -> Surface<WireHandlerSpec> {
        Surface::Provided(WireHandlerSpec {
            method: METHOD_UI_SEARCH,
            description: "Zoom all command",
        })
    }
}
