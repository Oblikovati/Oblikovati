// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests covering all 5 declarative `oblikovati-command-core` GUI surfaces:
//! `GenericPropertyPanel`, `CatalogCommandSearch`, `DeclarativeCommandWindow`,
//! `DeclarativeRibbon`/`DeclarativeQuickAccess`/`DeclarativeMarkingMenu`/`DeclarativeCustomize`,
//! `DeclarativeModelBrowser`, and `DeclarativeDesktopShell`.

use super::*;
use crate::GuiInputEvent;
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, PART_RIBBON, QUADRANT_NORTH},
    wire::{MarkingMenuItem, MarkingMenuView, SubmitCommandLineArgs},
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandCatalog, CommandDescriptor,
    CommandRepl, CustomViewId, InteractiveTool, KeyboardRouter, PanelControlSpec, PanelPreset,
    PanelSection, PanelValue, PropertyPanelSpec, RouteDecision, SelectorKind, ShortcutChord,
    ToolPick, ToolStepOutcome, TriggerMode,
};
use oblikovati_foundation::{Diagnostic, Dimension, FeatureId, Severity};

fn full_test_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    spec.presets.push(PanelPreset {
        name: "10 mm Cut".into(),
        values: vec![
            ("distance".into(), PanelValue::Expression("10 mm".into())),
            ("operation".into(), PanelValue::Choice("Cut".into())),
            ("flip".into(), PanelValue::Toggle(true)),
        ],
    });
    spec.sections.push(PanelSection {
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
                options: vec!["Join".into(), "Cut".into(), "Intersect".into()],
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
    });
    spec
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
        full_test_panel_spec()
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
    fn on_command_token(&mut self, _: &oblikovati_command_core::CommandToken) -> ToolStepOutcome {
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
    for (id, name, tab, category, alias, enabled) in [
        ("Create.Extrude", "Extrude", "3D Model", "Create", "E", true),
        ("Modify.Fillet", "Fillet", "3D Model", "Modify", "F", true),
        (
            "Modify.Chamfer",
            "Chamfer",
            "3D Model",
            "Modify",
            "CH",
            true,
        ),
        (
            "Custom.Widget",
            "Custom Widget",
            "Tools",
            "Add-Ins",
            "CW",
            true,
        ),
        (
            "Edit.DisabledOp",
            "Disabled Op",
            "3D Model",
            "Modify",
            "DO",
            false,
        ),
    ] {
        let mut desc = CommandDescriptor::builtin(id, name);
        desc.ribbon = PART_RIBBON;
        desc.tab = tab.into();
        desc.category = category.into();
        desc.alias = alias.into();
        desc.enabled = enabled;
        desc.availability = CommandAvailability::Always;
        catalog.register(desc).unwrap();
    }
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

#[test]
fn generic_property_panel_renders_all_controls_presets_validation_and_custom_views() {
    let mut panel = GenericPropertyPanel::default();
    let spec = full_test_panel_spec();
    panel.open(spec.clone());
    assert!(panel.is_open());
    assert_eq!(panel.active_selector(), Some("profiles"));
    assert_eq!(panel.trigger_ok(), Some(PropertyPanelEvent::Ok));
    assert_eq!(panel.trigger_apply(), Some(PropertyPanelEvent::Apply));

    let preset_events = panel.apply_preset("10 mm Cut");
    assert_eq!(preset_events.len(), 4);
    assert!(
        panel
            .edit_field("label", PanelValue::Text(String::new()))
            .is_some()
    );
    assert!(
        panel.trigger_ok().is_none(),
        "empty required text field must block OK via spec.validate()"
    );
    assert!(
        panel
            .edit_field("label", PanelValue::Text("Boss1".into()))
            .is_some()
    );
    assert!(
        panel
            .edit_field("profiles", PanelValue::Selection(vec!["P1".into()]))
            .is_some()
    );
    assert!(
        panel
            .edit_field("unknown", PanelValue::Toggle(true))
            .is_none()
    );

    // Render live inside an ImGui frame, exercising CustomView callback and diagnostics.
    let mut spec_with_diag = panel.active_spec().unwrap().clone();
    spec_with_diag.diagnostics.push(Diagnostic::new(
        Severity::Warning,
        "W1",
        "Check draft angle",
    ));
    panel.update_spec(spec_with_diag);

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut custom_seen = Vec::new();
    let mut events = Vec::new();
    {
        let ui = ctx.frame();
        let mut drawer = |_ui: &imgui::Ui, id: &CustomViewId| custom_seen.push(id.0.clone());
        panel.draw(ui, Some(&mut drawer), &mut events);
    }
    let _ = ctx.render();
    assert_eq!(custom_seen, ["sketch.rich_text"]);

    assert_eq!(panel.trigger_cancel(), Some(PropertyPanelEvent::Cancel));
    assert!(!panel.is_open());
}

#[test]
fn catalog_search_and_chrome_drive_qat_keytips_ribbon_marking_menu_and_customize() {
    let (catalog, router) = sample_catalog_and_router();

    // Global Command Search matches CommandCatalog::search + KeyboardRouter shortcut hints.
    let mut search = CatalogCommandSearch::default();
    search.set_query("extrude");
    let hits = search.matches(&catalog, Some(&router));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].command_id, "Create.Extrude");
    assert_eq!(hits[0].alias, "E");
    assert!(!hits[0].shortcut_hint.is_empty());
    assert_eq!(
        search.execute_first_enabled(&catalog, Some(&router)),
        Some(DeclarativeGuiEvent::ExecuteCommand("Create.Extrude".into()))
    );

    // Arbitrary catalog command added to QAT gets automatic icon key and sequential KeyTips.
    assert_eq!(qat_key_tip_for_index(0), "1");
    assert_eq!(qat_key_tip_for_index(8), "9");
    assert_eq!(qat_key_tip_for_index(9), "0A");
    assert_eq!(qat_key_tip_for_index(35), "01A");

    let mut qat = DeclarativeQuickAccess::with_commands(["Create.Extrude", "Custom.Widget"]);
    assert!(!qat.pin("Custom.Widget"));
    assert!(qat.pin("Modify.Fillet"));
    let entries = qat.entries(&catalog);
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[1].command_id, "Custom.Widget");
    assert_eq!(entries[1].icon_key, "cmd:Custom.Widget");
    assert_eq!(entries[1].key_tip, "2");
    assert!(qat.unpin("Modify.Fillet"));

    // Ribbon grouping + Marking Menu resolution + Customize view.
    let tabs = DeclarativeRibbon::tabs_for_ribbon(&catalog, &PART_RIBBON);
    assert!(tabs.iter().any(|t| t.tab == "3D Model"));
    assert!(tabs.iter().any(|t| t.tab == "Tools"));

    let mm_view = MarkingMenuView {
        environment: BASE_ENVIRONMENT,
        quadrants: Some(vec![MarkingMenuItem {
            quadrant: QUADRANT_NORTH,
            command_id: "Create.Extrude".into(),
        }]),
        overflow: None,
    };
    let sectors = DeclarativeMarkingMenu::resolve_sectors(&catalog, &mm_view);
    assert_eq!(sectors.len(), 1);
    assert_eq!(sectors[0].command_id, "Create.Extrude");

    let mut customize = DeclarativeCustomize::default();
    customize.set_filter("extrude");
    let rows = customize.rows(&router, &qat);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].pinned_to_qat);
}

#[test]
fn command_window_model_browser_and_desktop_shell_run_full_declarative_frame() {
    let (catalog, router) = sample_catalog_and_router();
    let mut repl = CommandRepl::new(catalog.clone());
    repl.register_tool_factory("Create.Extrude", || Box::new(StubTool));

    // CommandWindow reacts to KeyboardRouter BeginCommandTyping, autocomplete, history, and Escape.
    let mut cmd_win = DeclarativeCommandWindow::default();
    assert!(cmd_win.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('e') }));
    assert_eq!(cmd_win.input(), "e");
    assert!(cmd_win.focus_requested());
    assert!(!cmd_win.refresh_autocomplete(&repl).is_empty());

    let mut evs = Vec::new();
    cmd_win.submit_current(&mut evs);
    assert_eq!(evs, [DeclarativeGuiEvent::SubmitCommandLine("e".into())]);
    let _ = repl.submit(&SubmitCommandLineArgs { line: "e".into() });
    assert!(repl.active_tool().is_some());

    cmd_win.recall_history_up(&repl);
    assert_eq!(cmd_win.input(), "Create.Extrude");
    cmd_win.recall_history_down(&repl);
    assert!(cmd_win.input().is_empty());

    evs.clear();
    cmd_win.set_input("draft");
    cmd_win.handle_escape(&mut evs);
    assert!(cmd_win.input().is_empty());
    assert!(evs.is_empty());
    cmd_win.handle_escape(&mut evs);
    assert_eq!(evs, [DeclarativeGuiEvent::EscapeCommandLine]);

    // ModelBrowser unified EditFeature dispatch.
    let mut browser = DeclarativeModelBrowser::default();
    let feat_id = FeatureId::new(7).unwrap();
    evs.clear();
    browser.trigger_edit_feature(feat_id, &mut evs);
    assert_eq!(browser.selected(), Some(feat_id));
    assert_eq!(evs, [DeclarativeGuiEvent::EditFeature(feat_id)]);

    // Full DeclarativeDesktopShell multi-frame render packet capture.
    let mut shell = DeclarativeDesktopShell::new().unwrap();
    shell.open_property_panel(full_test_panel_spec());
    shell.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('f') });
    let rows = vec![BrowserFeatureRow {
        id: feat_id,
        name: "Extrusion1".into(),
        kind: "Extrude".into(),
        suppressed: false,
        healthy: true,
        health_summary: String::new(),
    }];
    let out = shell
        .draw_frame(DeclarativeFrameInput {
            extent: [1280, 720],
            framebuffer_scale: [1.0, 1.0],
            delta_seconds: 1.0 / 60.0,
            events: &[GuiInputEvent::PointerMoved([200.0, 120.0])],
            document_title: "Part1",
            ribbon_key: &PART_RIBBON,
            catalog: &catalog,
            repl: &repl,
            router: &router,
            browser_rows: &rows,
            status: Some("Editing Extrusion1"),
        })
        .unwrap();
    assert_eq!(out.draws.extent, [1280, 720]);
    assert!(!out.draws.batches.is_empty());

    // Exercise shell accessors, invalid scale fallback, and open/close transitions.
    assert!(shell.atlas().extent[0] > 0);
    assert!(
        shell
            .resources()
            .binding(crate::GuiTextureKey::FONT.raw())
            .is_ok()
    );
    shell.update_property_panel(full_test_panel_spec());
    shell.close_property_panel();
    assert!(!shell.property_panel().is_open());
    shell.command_window_mut().set_open(false);
    assert!(!shell.command_window().is_open());
    shell.command_window_mut().set_open(true);
    shell.model_browser_mut().set_open(false);
    assert!(!shell.model_browser().is_open());
    shell.model_browser_mut().set_open(true);
    shell.ribbon_mut().select_tab("Tools");
    assert_eq!(shell.ribbon_mut().active_tab(), Some("Tools"));
    shell.command_search_mut().open();
    assert_eq!(shell.command_search().query(), "");
    shell.quick_access_mut().pin("Custom.Widget");
    let unhealthy_rows = vec![
        BrowserFeatureRow {
            id: feat_id,
            name: "Suppressed1".into(),
            kind: "Fillet".into(),
            suppressed: true,
            healthy: true,
            health_summary: String::new(),
        },
        BrowserFeatureRow {
            id: FeatureId::new(8).unwrap(),
            name: "Broken1".into(),
            kind: "Shell".into(),
            suppressed: false,
            healthy: false,
            health_summary: "zero thickness".into(),
        },
    ];
    let _ = shell
        .draw_frame(DeclarativeFrameInput {
            extent: [1280, 720],
            framebuffer_scale: [0.0, -1.0],
            delta_seconds: 1.0 / 60.0,
            events: &[],
            document_title: "Part1",
            ribbon_key: &PART_RIBBON,
            catalog: &catalog,
            repl: &repl,
            router: &router,
            browser_rows: &unhealthy_rows,
            status: None,
        })
        .unwrap();
}

#[test]
fn search_popup_marking_menu_customize_and_command_window_cover_live_imgui_paths() {
    let (mut catalog, router) = sample_catalog_and_router();
    let mut svg_cmd = CommandDescriptor::builtin("Addin.Tool", "Addin Tool");
    svg_cmd.ribbon = PART_RIBBON;
    svg_cmd.icon_svg = "<svg/>".into();
    catalog.register(svg_cmd).unwrap();

    let mut repl = CommandRepl::new(catalog.clone());
    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "unknown_cmd".into(),
    });
    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "Modify.Fillet".into(),
    });
    let _ = repl.escape();

    let mut search = CatalogCommandSearch::default();
    search.open();
    search.set_query("e");
    let mut cmd_win = DeclarativeCommandWindow::default();
    cmd_win.set_input("Create");
    let mut qat = DeclarativeQuickAccess::with_commands(["Create.Extrude", "Addin.Tool"]);
    qat.pin("Edit.DisabledOp");
    let mut customize = DeclarativeCustomize::default();
    customize.set_filter("");
    let mm_view = MarkingMenuView {
        environment: BASE_ENVIRONMENT,
        quadrants: Some(vec![MarkingMenuItem {
            quadrant: QUADRANT_NORTH,
            command_id: "Create.Extrude".into(),
        }]),
        overflow: None,
    };

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut events = Vec::new();
    {
        let ui = ctx.frame();
        ui.window("TestChrome").build(|| {
            qat.draw(ui, &catalog, true, &mut events);
            search.draw(ui, &catalog, Some(&router), &mut events);
            customize.draw(ui, &router, &qat, &mut events);
            ui.open_popup("##test-mm");
            DeclarativeMarkingMenu::draw_popup(ui, "##test-mm", &catalog, &mm_view, &mut events);
        });
        cmd_win.draw(ui, &repl, &mut events);
    }
    let _ = ctx.render();
    assert!(!cmd_win.had_keyboard());

    // Empty-match search popup path.
    search.set_query("zzzz_no_such_command");
    assert!(
        search
            .execute_first_enabled(&catalog, Some(&router))
            .is_none()
    );
    {
        let ui = ctx.frame();
        ui.window("TestChrome").build(|| {
            search.draw(ui, &catalog, Some(&router), &mut events);
        });
    }
    let _ = ctx.render();
}
