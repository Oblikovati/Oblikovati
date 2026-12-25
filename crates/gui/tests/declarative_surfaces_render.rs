// SPDX-License-Identifier: GPL-2.0-only
//! Headless `GuiFrameEngine::frame_with_declarative` coverage for M50/M51 declarative surfaces.
use oblikovati_api::types::PART_RIBBON;
use oblikovati_api::wire::SubmitCommandLineArgs;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandCatalog, CommandDescriptor,
    CommandRepl, CommandToken, CustomViewId, InteractiveTool, KeyboardRouter, PanelControlSpec,
    PanelPreset, PanelSection, PanelValue, PropertyPanelSpec, RouteDecision, SelectorKind,
    ShortcutChord, ToolPick, ToolStepOutcome, TriggerMode,
};
use oblikovati_foundation::{Diagnostic, Dimension, FeatureId, Severity};
use oblikovati_gui::declarative::{
    BrowserFeatureRow, DeclarativeFrameContext, SoftwareUpdateSnapshot,
};
use oblikovati_gui::{
    GuiAccessibleRole, GuiFrameEngine, GuiFrameOutput, GuiInputEvent, GuiPointerButton,
};
use std::sync::Mutex;

static GUI_LOCK: Mutex<()> = Mutex::new(());

fn with_engine(run: impl FnOnce(&mut GuiFrameEngine)) {
    let _guard = GUI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = GuiFrameEngine::new().expect("headless GuiFrameEngine");
    run(&mut engine);
}

struct StubTool;

impl InteractiveTool for StubTool {
    fn command_id(&self) -> &str {
        "Create.Extrude"
    }
    fn prompt(&self) -> &str {
        "Select profile or enter distance:"
    }
    fn options(&self) -> &[&str] {
        &["Join", "Cut"]
    }
    fn panel_spec(&self) -> PropertyPanelSpec {
        rich_panel_spec()
    }
    fn on_viewport_pick(&mut self, _: ToolPick) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: None,
        }
    }
    fn on_panel_edit(&mut self, _: &str, _: PanelValue) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: None,
        }
    }
    fn on_command_token(&mut self, _: &CommandToken) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: "Created".into(),
        }
    }
    fn on_enter(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: "Committed".into(),
        }
    }
    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Cancelled".into(),
        }
    }
}

fn sample_catalog_and_router() -> (CommandCatalog, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    let mut desc = CommandDescriptor::builtin("Create.Extrude", "Extrude");
    desc.ribbon = PART_RIBBON;
    desc.tab = "3D Model".into();
    desc.category = "Create".into();
    desc.alias = "E".into();
    desc.availability = CommandAvailability::Always;
    catalog.register(desc).unwrap();
    let mut router = KeyboardRouter::with_canonical_defaults();
    router
        .register_operation(BindableOperation {
            operation_id: "Create.Extrude".into(),
            command_id: "Create.Extrude".into(),
            display_name: "Extrude".into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Ctrl+E").unwrap()),
        })
        .unwrap();
    (catalog, router)
}

fn primary_section() -> PanelSection {
    PanelSection {
        id: "geometry".into(),
        title: "Input Geometry".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::Selector {
                id: "profiles".into(),
                label: "Profiles".into(),
                kind: SelectorKind::Profile,
                min_count: 1,
                max_count: Some(4),
                selected_count: 1,
            },
            PanelControlSpec::QuantityInput {
                id: "distance".into(),
                label: "Distance".into(),
                dimension: Dimension::Length,
                expression: "25 mm".into(),
                parameter_menu: true,
            },
            PanelControlSpec::EnumChoice {
                id: "operation".into(),
                label: "Operation".into(),
                options: vec!["Join".into(), "Cut".into()],
                selected: "Join".into(),
                radio: true,
            },
            PanelControlSpec::EnumChoice {
                id: "direction".into(),
                label: "Direction".into(),
                options: vec!["Positive".into(), "Symmetric".into()],
                selected: "Positive".into(),
                radio: false,
            },
            PanelControlSpec::Toggle {
                id: "flip".into(),
                label: "Flip".into(),
                checked: false,
            },
            PanelControlSpec::TextInput {
                id: "label".into(),
                label: "Feature Name".into(),
                value: "Extrusion1".into(),
                required: true,
            },
            PanelControlSpec::CustomView {
                id: "rich_text".into(),
                label: "Rich Text".into(),
                view_id: CustomViewId("sketch.rich_text".into()),
            },
        ],
    }
}

fn extra_section() -> PanelSection {
    PanelSection {
        id: "extra".into(),
        title: "Extra".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::Selector {
                id: "edges".into(),
                label: "Edges".into(),
                kind: SelectorKind::Edge,
                min_count: 1,
                max_count: None,
                selected_count: 0,
            },
            PanelControlSpec::TextInput {
                id: "notes".into(),
                label: "Notes".into(),
                value: String::new(),
                required: false,
            },
        ],
    }
}

fn rich_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    spec.presets.push(PanelPreset {
        name: "10 mm Cut".into(),
        values: vec![("distance".into(), PanelValue::Expression("10 mm".into()))],
    });
    spec.presets.push(PanelPreset {
        name: "20 mm Join".into(),
        values: vec![("operation".into(), PanelValue::Choice("Join".into()))],
    });
    spec.sections.push(primary_section());
    spec.sections.push(extra_section());
    spec.sections.push(PanelSection {
        id: "collapsed".into(),
        title: "Advanced".into(),
        collapsed: true,
        controls: Vec::new(),
    });
    spec.diagnostics
        .push(Diagnostic::new(Severity::Error, "E1", "Zero length"));
    spec.diagnostics
        .push(Diagnostic::new(Severity::Warning, "W1", "Small radius"));
    spec.diagnostics
        .push(Diagnostic::new(Severity::Info, "I1", "Preview ready"));
    spec
}

fn render_decl(
    engine: &mut GuiFrameEngine,
    ctx: &DeclarativeFrameContext<'_>,
    events: &[GuiInputEvent],
    scale: [f32; 2],
) -> GuiFrameOutput {
    engine
        .frame_with_declarative([1600, 1000], scale, 1. / 60., events, Some("Ready"), ctx)
        .expect("frame_with_declarative")
}

fn click_widget(
    engine: &mut GuiFrameEngine,
    ctx: &DeclarativeFrameContext<'_>,
    out: &GuiFrameOutput,
    label: &str,
) -> GuiFrameOutput {
    let widget = out
        .accessible_widgets
        .iter()
        .rfind(|w| w.label == label)
        .unwrap_or_else(|| panic!("expected accessible widget {label:?}"));
    let pos = [
        (widget.bounds[0] + widget.bounds[2]) * 0.5,
        (widget.bounds[1] + widget.bounds[3]) * 0.5,
    ];
    let _ = render_decl(engine, ctx, &[GuiInputEvent::PointerMoved(pos)], [1., 1.]);
    for pressed in [true, false] {
        let ev = [GuiInputEvent::PointerButton {
            button: GuiPointerButton::Left,
            pressed,
        }];
        let _ = render_decl(engine, ctx, &ev, [1., 1.]);
    }
    render_decl(engine, ctx, &[], [1., 1.])
}

fn sample_browser_rows() -> Vec<BrowserFeatureRow> {
    vec![
        BrowserFeatureRow {
            id: FeatureId::new(1).unwrap(),
            name: "Extrusion1".into(),
            kind: "Extrude",
            suppressed: false,
            healthy: true,
            health_summary: String::new(),
            extended_name: None,
            editable: true,
        },
        BrowserFeatureRow {
            id: FeatureId::new(2).unwrap(),
            name: "Fillet1".into(),
            kind: "Fillet",
            suppressed: true,
            healthy: true,
            health_summary: String::new(),
            extended_name: None,
            editable: true,
        },
        BrowserFeatureRow {
            id: FeatureId::new(3).unwrap(),
            name: "Shell1".into(),
            kind: "Shell",
            suppressed: false,
            healthy: false,
            health_summary: "Degenerate face".into(),
            extended_name: None,
            editable: false,
        },
    ]
}

fn update_snapshots() -> Vec<SoftwareUpdateSnapshot> {
    vec![
        SoftwareUpdateSnapshot {
            available_version: Some("0.0017000.3.0".into()),
            release_notes_summary: "Bug fixes".into(),
            download_progress: Some(0.5),
            status_detail: "Downloading".into(),
            ..SoftwareUpdateSnapshot::default()
        },
        SoftwareUpdateSnapshot {
            available_version: Some("0.0017000.3.0".into()),
            download_progress: Some(f32::NAN),
            ready_to_apply: true,
            has_unsaved_documents: true,
            status_detail: "Save before restart".into(),
            ..SoftwareUpdateSnapshot::default()
        },
        SoftwareUpdateSnapshot {
            available_version: Some("0.0017000.3.0".into()),
            ready_to_apply: true,
            has_unsaved_documents: false,
            status_detail: "Ready to restart".into(),
            ..SoftwareUpdateSnapshot::default()
        },
        SoftwareUpdateSnapshot {
            package_manager_command: Some("apt upgrade oblikovati".into()),
            privileged_package_command: Some("pkexec apt upgrade oblikovati".into()),
            status_detail: "Managed by apt".into(),
            ..SoftwareUpdateSnapshot::default()
        },
    ]
}

fn exercise_engine_accessors(engine: &mut GuiFrameEngine) {
    engine.close_property_panel();
    assert!(!engine.property_panel().is_open());
    engine.set_show_key_tips(true);
    assert!(engine.show_key_tips());
    let _ = (
        engine.property_panel_mut().is_open(),
        engine.command_window().is_open(),
        engine.command_search_declarative().query().len(),
        engine.command_search_declarative_mut().open(),
        engine.quick_access_declarative().pinned_commands().len(),
        engine
            .quick_access_declarative_mut()
            .pinned_commands()
            .len(),
        engine.model_browser_declarative().is_open(),
        engine.software_update().is_open(),
        engine.software_update_mut().is_open(),
        engine.ribbon_declarative_mut().active_tab(),
    );
}

fn make_part_ctx<'a>(
    catalog: &'a CommandCatalog,
    repl: &'a CommandRepl,
    router: &'a KeyboardRouter,
    browser_rows: &'a [BrowserFeatureRow],
) -> DeclarativeFrameContext<'a> {
    DeclarativeFrameContext {
        document_title: "Part1.opd",
        ribbon_key: &PART_RIBBON,
        catalog,
        repl,
        router,
        browser_rows,
    }
}

#[test]
fn property_panel_and_engine_accessors_render_via_frame_with_declarative() {
    with_engine(|engine| {
        let (catalog, router) = sample_catalog_and_router();
        let repl = CommandRepl::new(catalog.clone());
        let rows = sample_browser_rows();
        let ctx = make_part_ctx(&catalog, &repl, &router, &rows);
        engine.open_property_panel(rich_panel_spec());
        engine.update_property_panel(rich_panel_spec());
        let out = render_decl(engine, &ctx, &[], [f32::NAN, 0.0]);
        let out = click_widget(engine, &ctx, &out, "10 mm Cut");
        let out = click_widget(engine, &ctx, &out, "Flip");
        let _ = click_widget(engine, &ctx, &out, "Cut");
        exercise_engine_accessors(engine);
    });
}

#[test]
fn command_window_browser_and_software_update_render_via_frame_with_declarative() {
    with_engine(|engine| {
        let (catalog, router) = sample_catalog_and_router();
        let mut repl = CommandRepl::new(catalog.clone());
        repl.register_tool_factory("Create.Extrude", || Box::new(StubTool));
        let rows = sample_browser_rows();
        engine.command_window_mut().set_open(true);
        engine.model_browser_declarative_mut().set_open(true);
        engine.open_software_update();
        assert!(
            engine.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('e') })
        );
        for snap in update_snapshots() {
            engine.set_update_snapshot(snap);
            let ctx = DeclarativeFrameContext {
                document_title: "Part1.opd",
                ribbon_key: &PART_RIBBON,
                catalog: &catalog,
                repl: &repl,
                router: &router,
                browser_rows: &rows,
            };
            let _ = render_decl(engine, &ctx, &[], [1., 1.]);
        }
        let _ = repl.submit(&SubmitCommandLineArgs { line: "e".into() });
        let ctx = DeclarativeFrameContext {
            document_title: "Part1.opd",
            ribbon_key: &PART_RIBBON,
            catalog: &catalog,
            repl: &repl,
            router: &router,
            browser_rows: &[],
        };
        assert!(
            !render_decl(engine, &ctx, &[], [1., 1.])
                .accessible_widgets
                .is_empty()
        );
    });
}

fn assert_radio_state(out: &GuiFrameOutput, label: &str, expected: bool) {
    let widget = out
        .accessible_widgets
        .iter()
        .find(|w| w.label == label)
        .unwrap_or_else(|| panic!("missing accessible widget {label:?}"));
    assert_eq!(widget.role, GuiAccessibleRole::RadioButton);
    assert_eq!(widget.checked, Some(expected));
}

fn assert_radio_checked(out: &GuiFrameOutput, join: bool, cut: bool) {
    assert_radio_state(out, "Join", join);
    assert_radio_state(out, "Cut", cut);
}

#[test]
fn radio_choice_controls_report_accesskit_checked_state() {
    with_engine(|engine| {
        let (catalog, router) = sample_catalog_and_router();
        let repl = CommandRepl::new(catalog.clone());
        let ctx = make_part_ctx(&catalog, &repl, &router, &[]);
        engine.open_property_panel(rich_panel_spec());
        let first = render_decl(engine, &ctx, &[], [f32::NAN, 0.0]);
        assert_radio_checked(&first, true, false);
        let clicked = click_widget(engine, &ctx, &first, "Cut");
        let after = render_decl(engine, &ctx, &[], [f32::NAN, 0.0]);
        assert_radio_state(&clicked, "Cut", true);
        assert_radio_checked(&after, false, true);
    });
}
