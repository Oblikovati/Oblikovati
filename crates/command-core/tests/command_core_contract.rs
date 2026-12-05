// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_api::{
    types::Environment,
    wire::{
        CreateCommandArgs, ExecuteCommandArgs, SearchCommandsArgs, SetCommandStateArgs,
        SubmitCommandLineArgs,
    },
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandLine, CommandSlice, CommandToken, FeatureSlice, FocusState, InteractiveTool, KeyCode,
    KeyEvent, KeyRouteDecision, Modifiers, PanelMode, PropertyControlSpec, PropertyPanelSpec,
    ShortcutChord, Surface, ToolInput, ToolStepOutcome, TriggerMode, WireMethodSpec, tokenize_line,
};
use oblikovati_foundation::{DomainError, Vec3};

struct LineTool {
    points: Vec<Vec3>,
    prompt: String,
    dim_focused: bool,
}

impl InteractiveTool for LineTool {
    fn command_id(&self) -> &str {
        "Sketch.Line"
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        PropertyPanelSpec::new("Sketch.Line", "Line", PanelMode::Create)
    }

    fn prompt(&self) -> &str {
        &self.prompt
    }

    fn is_dimension_input_focused(&self) -> bool {
        self.dim_focused
    }

    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError> {
        match input {
            ToolInput::CommandToken(CommandToken::CoordAbs(p)) => {
                self.points.push(p);
                self.dim_focused = true;
                self.prompt = "Pick next point or Enter to finish".into();
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: true,
                })
            }
            ToolInput::CommandToken(CommandToken::CoordRel(d)) => {
                let base = self.points.last().copied().unwrap_or(Vec3::ZERO);
                self.points.push(base + d);
                Ok(ToolStepOutcome::Continue {
                    prompt: self.prompt.clone(),
                    dimension_box_focused: true,
                })
            }
            ToolInput::Confirm => Ok(ToolStepOutcome::Commit {
                summary: format!("Created line with {} points", self.points.len()),
            }),
            ToolInput::Cancel => Ok(ToolStepOutcome::Cancelled),
            other => Err(DomainError::invariant(
                "Sketch.Line",
                format!("unexpected input {other:?}"),
            )),
        }
    }
}

struct LineSlice;

impl CommandSlice for LineSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let mut desc = CommandDescriptor::new("Sketch.Line", "Line");
        desc.tab = "Sketch".into();
        desc.panel = "Create".into();
        desc.alias = "L".into();
        desc.environment = Environment(2);
        desc.keywords = vec!["segment".into(), "draw".into()];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            id: "sketch.line.start".into(),
            command_id: "Sketch.Line".into(),
            label: "Line".into(),
            scope: BindingScope::Environment(2),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+L").unwrap()),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        Surface::Provided(
            CommandGrammar::new(
                "LINE",
                &["L"],
                "LINE <x,y> <@dx,dy>",
                &["Specify start point"],
            )
            .with_options(&["Arc", "Close"]),
        )
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(
            PropertyPanelSpec::new("Sketch.Line", "Line", PanelMode::Create).with_section(
                "Geometry",
                vec![PropertyControlSpec::Toggle {
                    id: "construction".into(),
                    label: "Construction".into(),
                    value: false,
                }],
            ),
        )
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(LineTool {
            points: Vec::new(),
            prompt: "Specify start point".into(),
            dim_focused: false,
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        Surface::Provided(WireMethodSpec {
            method: "sketch.addEntity".into(),
            summary: "Add a 2D line segment".into(),
            args_schema_json: "{}".into(),
        })
    }
}

impl FeatureSlice for LineSlice {
    fn feature_kind_name(&self) -> &'static str {
        "line"
    }

    fn recipe_section_key(&self) -> &'static str {
        "sketches"
    }

    fn supports_browser_edit(&self) -> bool {
        true
    }
}

#[test]
fn command_catalog_wire_methods_and_repl_round_trip() {
    let mut catalog = CommandCatalog::new();
    catalog.register_feature_slice(&LineSlice).unwrap();
    assert!(catalog.register_feature_slice(&LineSlice).is_err());

    // ui.search
    let search = catalog.handle_ui_search(&SearchCommandsArgs {
        query: "line".into(),
    });
    let found = search.commands.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "Sketch.Line");

    // commands.list & commands.execute
    let list = catalog.handle_commands_list().commands.unwrap();
    assert_eq!(list.len(), 1);
    let exec = catalog
        .handle_commands_execute(&ExecuteCommandArgs {
            id: "Sketch.Line".into(),
        })
        .unwrap();
    assert_eq!(exec.display_name, "Line");

    // commands.create (add-in command) & commands.setState
    let created = catalog
        .handle_commands_create(&CreateCommandArgs {
            id: "AddIn.Custom".into(),
            display_name: "Custom Tool".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(created.id, "AddIn.Custom");
    catalog
        .handle_commands_set_state(&SetCommandStateArgs {
            id: "AddIn.Custom".into(),
            active: true,
            enabled: Some(Box::new(false)),
            display_name: "Disabled Custom".into(),
        })
        .unwrap();
    assert!(
        catalog
            .handle_commands_execute(&ExecuteCommandArgs {
                id: "AddIn.Custom".into()
            })
            .is_err()
    );

    // CommandLine REPL: alias resolution, inline tokens, Enter-to-repeat, active tool, Escape cancel.
    let mut repl = CommandLine::default();
    assert!(!repl.autocomplete("li", &catalog).is_empty());
    let started = repl.submit(
        &SubmitCommandLineArgs {
            line: "L 0,0 @10,0 25mm --Arc".into(),
        },
        &catalog,
    );
    assert!(started.error.is_empty());
    assert_eq!(started.prompt, "Specify start point");

    // Enter repeats last command.
    let repeated = repl.submit(
        &SubmitCommandLineArgs {
            line: String::new(),
        },
        &catalog,
    );
    assert!(repeated.error.is_empty());

    // Drive active interactive tool via REPL tokens + Enter commit.
    let tool = LineSlice.start_tool().provided().unwrap();
    repl.set_active_tool(tool);
    let step = repl.submit(
        &SubmitCommandLineArgs {
            line: "0,0 @10,5".into(),
        },
        &catalog,
    );
    assert!(step.awaiting);
    assert!(repl.is_dimension_input_focused());
    let committed = repl.submit(
        &SubmitCommandLineArgs {
            line: String::new(),
        },
        &catalog,
    );
    assert!(!committed.awaiting);
    assert!(committed.output.unwrap()[0].contains("2 points"));

    // Escape cancels active tool and requests focus return to Command Bar.
    repl.set_active_tool(LineSlice.start_tool().provided().unwrap());
    let cancelled = repl.cancel_active();
    assert!(!cancelled.awaiting);
    assert!(repl.take_focus_request());

    // Token parser sanity check.
    let tokens = tokenize_line("LINE 0,0,0 @5,10 12.5mm --Close");
    assert_eq!(tokens.len(), 5);

    // KeyboardRouter respects active tool's dimension box over Command Bar.
    let focus = FocusState {
        tool_dimension_box_focused: true,
        active_environment: Environment(2),
        active_tool: Some("Sketch.Line".into()),
        ..Default::default()
    };
    assert_eq!(
        catalog
            .keyboard()
            .route(KeyEvent::new(KeyCode::Char('4'), Modifiers::NONE), &focus),
        KeyRouteDecision::RouteToToolDimensionBox
    );
}

#[test]
fn repl_handles_unknown_disabled_error_tokens_and_scrollback_bounds() {
    let mut catalog = CommandCatalog::new();
    catalog.register_feature_slice(&LineSlice).unwrap();
    catalog
        .handle_commands_set_state(&SetCommandStateArgs {
            id: "Sketch.Line".into(),
            active: false,
            enabled: Some(Box::new(false)),
            display_name: String::new(),
        })
        .unwrap();

    let mut repl = CommandLine::new(16);
    assert!(repl.autocomplete("", &catalog).is_empty());
    // Empty submit when no previous command is a no-op.
    assert!(
        !repl
            .submit(&SubmitCommandLineArgs { line: "  ".into() }, &catalog)
            .awaiting
    );
    // Cancel when idle still returns focus to Command Bar.
    assert!(!repl.cancel_active().awaiting);
    assert!(repl.take_focus_request());

    let unknown = repl.submit(
        &SubmitCommandLineArgs {
            line: "NOPE".into(),
        },
        &catalog,
    );
    assert!(unknown.error.contains("unknown command"));

    let bad_first = repl.submit(
        &SubmitCommandLineArgs {
            line: "10,20".into(),
        },
        &catalog,
    );
    assert!(bad_first.error.contains("unexpected token"));

    let disabled = repl.submit(&SubmitCommandLineArgs { line: "L".into() }, &catalog);
    assert!(disabled.error.contains("disabled"));

    // Active tool error handling + bounded scrollback eviction.
    repl.set_active_tool(LineSlice.start_tool().provided().unwrap());
    let tool_err = repl.submit(
        &SubmitCommandLineArgs {
            line: "badword".into(),
        },
        &catalog,
    );
    assert!(!tool_err.error.is_empty());
    assert!(tool_err.awaiting);
    for _ in 0..20 {
        let _ = repl.submit(&SubmitCommandLineArgs { line: "0,0".into() }, &catalog);
    }
    assert!(repl.scrollback().count() <= 16);
    assert!(!repl.history().is_empty());
}
