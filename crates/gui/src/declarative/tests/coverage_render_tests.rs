// SPDX-License-Identifier: GPL-2.0-only
//! Headless Dear ImGui render & interaction coverage tests for declarative surfaces:
//! `GenericPropertyPanel` controls/validation, `DeclarativeCommandWindow` keyboard/callbacks,
//! `DeclarativeSoftwareUpdate` edge states, `DeclarativeModelBrowser`, `part_select_other`,
//! and `EngineDeclarativeDocks` host integration.

use super::{StubTool, full_test_panel_spec, sample_catalog_and_router, *};
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiFrameEngine, GuiModelBrowser, GuiPartSelectOther};
use imgui::Key;
use oblikovati_api::types::PART_RIBBON;
use oblikovati_command_core::{
    CommandRepl, CustomViewId, PanelControlSpec, PanelPreset, PanelSection, PanelValue,
    PropertyPanelSpec, RouteDecision, SelectorKind,
};
use oblikovati_foundation::{Diagnostic, Dimension, FeatureId, Severity};

fn headless_context() -> crate::test_context::TestContext {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280.0, 720.0];
    ctx.fonts().build_rgba32_texture();
    ctx
}

fn rich_property_panel_spec() -> PropertyPanelSpec {
    let mut spec = full_test_panel_spec();
    spec.presets.push(PanelPreset {
        name: "20 mm Join".into(),
        values: vec![
            ("distance".into(), PanelValue::Expression("20 mm".into())),
            ("operation".into(), PanelValue::Choice("Join".into())),
        ],
    });
    spec.sections.push(PanelSection {
        id: "collapsed".into(),
        title: "Advanced".into(),
        collapsed: true,
        controls: vec![PanelControlSpec::Toggle {
            id: "thin".into(),
            label: "Thin Feature".into(),
            checked: false,
        }],
    });
    spec.sections.push(PanelSection {
        id: "extra".into(),
        title: "Extra Controls".into(),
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
            PanelControlSpec::QuantityInput {
                id: "taper".into(),
                label: "Taper".into(),
                dimension: Dimension::Angle,
                expression: "0 deg".into(),
                parameter_menu: false,
            },
            PanelControlSpec::TextInput {
                id: "notes".into(),
                label: "Notes".into(),
                value: String::new(),
                required: false,
            },
            PanelControlSpec::CustomView {
                id: "fallback_custom".into(),
                label: "Fallback View".into(),
                view_id: CustomViewId("test.fallback".into()),
            },
        ],
    });
    spec
}

#[test]
fn property_panel_controls_diagnostics_and_state_edge_cases() {
    let mut panel = GenericPropertyPanel::default();
    assert!(panel.apply_preset("10 mm Cut").is_empty());

    let mut spec = rich_property_panel_spec();
    spec.diagnostics
        .push(Diagnostic::new(Severity::Error, "E1", "Zero length"));
    spec.diagnostics
        .push(Diagnostic::new(Severity::Warning, "W1", "Small radius"));
    spec.diagnostics
        .push(Diagnostic::new(Severity::Info, "I1", "Preview ready"));
    panel.open(spec);

    assert!(panel.apply_preset("Does Not Exist").is_empty());
    panel.set_active_selector(Some("stale_selector".into()));
    assert_eq!(panel.active_selector(), Some("stale_selector"));
    let cloned = panel.active_spec().unwrap().clone();
    panel.update_spec(cloned);
    assert_eq!(panel.active_selector(), Some("profiles"));

    // Mismatched field IDs across every PanelValue variant return None without mutating.
    assert!(
        panel
            .edit_field("missing_qty", PanelValue::Expression("5 mm".into()))
            .is_none()
    );
    assert!(
        panel
            .edit_field("missing_choice", PanelValue::Choice("Cut".into()))
            .is_none()
    );
    assert!(
        panel
            .edit_field("missing_txt", PanelValue::Text("abc".into()))
            .is_none()
    );
    assert!(
        panel
            .edit_field("missing_sel", PanelValue::Selection(vec!["F1".into()]))
            .is_none()
    );

    let mut ctx = headless_context();
    let mut events = Vec::new();
    for _ in 0..2 {
        {
            let ui = ctx.frame();
            panel.draw(ui, None, &mut events);
        }
        let _ = ctx.render();
    }

    let mut no_cancel = PropertyPanelSpec::new("Test.NoCancel", "NoCancel");
    no_cancel.actions.can_cancel = false;
    panel.open(no_cancel);
    assert!(panel.trigger_cancel().is_none());
}

#[test]
fn command_window_keyboard_navigation_and_cursor_callback_in_headless_imgui() {
    let (catalog, _) = sample_catalog_and_router();
    let mut repl = CommandRepl::new(catalog);
    repl.register_tool_factory("Create.Extrude", || Box::new(StubTool));

    let mut cmd_win = DeclarativeCommandWindow::default();
    let mut ctx = headless_context();
    let mut events = Vec::new();

    // Frame 1: empty scrollback shows placeholder hint; seed activates input & CursorToEndCallback.
    assert!(cmd_win.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('e') }));
    for key in [
        None,
        Some(Key::DownArrow),
        Some(Key::UpArrow),
        Some(Key::Tab),
        Some(Key::Escape),
        Some(Key::Enter),
    ] {
        if let Some(k) = key {
            ctx.io_mut().add_key_event(k, true);
        }
        {
            let ui = ctx.frame();
            cmd_win.draw(ui, &repl, &mut events);
        }
        let _ = ctx.render();
        if let Some(k) = key {
            ctx.io_mut().add_key_event(k, false);
        }
    }

    // Exercise active-tool prompt row with options + OK/Cancel buttons.
    let _ = repl.submit(&oblikovati_api::wire::SubmitCommandLineArgs { line: "e".into() });
    assert!(repl.active_tool().is_some());
    {
        let ui = ctx.frame();
        cmd_win.draw(ui, &repl, &mut events);
    }
    let _ = ctx.render();
}

#[test]
fn software_update_covers_nan_progress_unprivileged_pkg_and_clean_restart() {
    let mut dialog = DeclarativeSoftwareUpdate::default();
    let mut ctx = headless_context();
    let mut events = Vec::new();

    // Closed early return
    {
        let ui = ctx.frame();
        dialog.draw(ui, &mut events);
    }
    let _ = ctx.render();

    dialog.set_open(true);
    let snapshots = [
        SoftwareUpdateSnapshot {
            available_version: Some("0.0017000.3.0".into()),
            download_progress: Some(f32::NAN),
            ready_to_apply: true,
            has_unsaved_documents: false,
            status_detail: "Ready to restart".into(),
            ..SoftwareUpdateSnapshot::default()
        },
        SoftwareUpdateSnapshot {
            origin_badge: "Homebrew".into(),
            package_manager_command: Some("brew upgrade oblikovati".into()),
            privileged_package_command: None,
            available_version: Some("0.0017000.3.0".into()),
            status_detail: "Upgrade via brew".into(),
            ..SoftwareUpdateSnapshot::default()
        },
    ];
    for snap in snapshots {
        dialog.set_snapshot(snap);
        {
            let ui = ctx.frame();
            dialog.draw(ui, &mut events);
        }
        let _ = ctx.render();
    }
}

#[test]
fn model_browser_covers_closed_empty_and_direct_edit_feature() {
    let mut browser = DeclarativeModelBrowser::default();
    let feat_id = FeatureId::new(11).unwrap();
    let mut events = Vec::new();

    browser.trigger_edit_feature(feat_id, &mut events);
    assert_eq!(browser.selected(), Some(feat_id));
    assert_eq!(events, [DeclarativeGuiEvent::EditFeature(feat_id)]);

    let mut ctx = headless_context();
    browser.set_open(false);
    {
        let ui = ctx.frame();
        browser.draw(ui, "Part1", &[], &mut events);
    }
    let _ = ctx.render();

    browser.set_open(true);
    {
        let ui = ctx.frame();
        browser.draw(ui, "Part1", &[], &mut events);
    }
    let _ = ctx.render();
}

#[test]
fn part_select_other_renders_candidates_and_empty_guards() {
    let area = WorkspaceArea {
        left: 100.0,
        top: 80.0,
        right: 900.0,
        bottom: 620.0,
    };
    let mut ctx = headless_context();
    let mut actions = Vec::new();

    // 1. No browser state -> early return
    let empty_state = GuiCommandState::default();
    {
        let ui = ctx.frame();
        crate::declarative::part_select_other::draw(ui, &empty_state, area, &mut actions);
    }
    let _ = ctx.render();

    // 2. Empty candidate list -> early return
    let no_candidates = GuiCommandState {
        document: Some(3),
        browser: Some(GuiModelBrowser {
            part_select_other: Some(GuiPartSelectOther {
                candidates: Vec::new(),
                active_index: 0,
            }),
            ..GuiModelBrowser::default()
        }),
        ..GuiCommandState::default()
    };
    {
        let ui = ctx.frame();
        crate::declarative::part_select_other::draw(ui, &no_candidates, area, &mut actions);
    }
    let _ = ctx.render();

    // 3. Populated candidates -> draws floating Select Other window with close button & rows
    let populated = GuiCommandState {
        document: Some(3),
        browser: Some(GuiModelBrowser {
            part_select_other: Some(GuiPartSelectOther {
                candidates: vec!["Face 1".into(), "Edge 2".into(), "Vertex 3".into()],
                active_index: 1,
            }),
            ..GuiModelBrowser::default()
        }),
        ..GuiCommandState::default()
    };
    for _ in 0..2 {
        {
            let ui = ctx.frame();
            crate::declarative::part_select_other::draw(ui, &populated, area, &mut actions);
        }
        let _ = ctx.render();
    }
}

#[test]
fn engine_host_covers_update_triggers_customize_modal_and_mut_accessors() {
    let (catalog, router) = sample_catalog_and_router();
    let repl = CommandRepl::new(catalog.clone());
    let mut docks = EngineDeclarativeDocks::for_engine();
    docks.customize_open = true;
    docks.model_browser.set_open(true);
    docks.property_panel.open(full_test_panel_spec());

    let ctx_data = DeclarativeFrameContext {
        document_title: "Part1",
        ribbon_key: &PART_RIBBON,
        catalog: &catalog,
        repl: &repl,
        router: &router,
        browser_rows: &[],
    };

    let mut ctx = headless_context();
    ctx.io_mut().key_ctrl = true;
    ctx.io_mut().key_shift = true;
    ctx.io_mut().add_key_event(Key::U, true);
    let emitted = {
        let ui = ctx.frame();
        docks.handle_update_triggers(ui, false, false);
        docks.handle_update_triggers(ui, true, false);
        docks.draw_frame_surfaces(ui, Some(&ctx_data))
    };
    let _ = ctx.render();
    assert!(docks.software_update.is_open());
    assert!(
        emitted
            .iter()
            .any(|e| matches!(e, DeclarativeGuiEvent::OpenSoftwareUpdate))
    );
    drop(ctx);

    let mut engine = GuiFrameEngine::new().unwrap();
    engine.property_panel_mut().open(full_test_panel_spec());
    assert!(engine.property_panel().is_open());
    engine.software_update_mut().set_open(true);
    assert!(engine.software_update().is_open());
}

/// The first window position of ImGui is (60, 60), which covers the ribbon and the browser.
#[test]
fn a_new_property_panel_opens_in_the_document_area() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.property_panel_mut().open(full_test_panel_spec());
    let request = crate::GuiFrameRequest {
        extent: [1440, 900],
        events: Vec::new(),
        commands: Default::default(),
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0; 2],
    };
    let mut output = engine.frame(&request).unwrap();
    for _ in 0..3 {
        output = engine.frame(&request).unwrap();
    }
    let [left, top, ..] = output.document_area.expect("document area");
    let panel = output.accessible_widgets.iter();
    let mut panel = panel.filter(|widget| widget.role == crate::GuiAccessibleRole::Dialog);
    let bounds = panel.next().expect("the panel").bounds;
    assert_eq!(
        [bounds[0], bounds[1]],
        [left as f32 + 8.0, top as f32 + 8.0]
    );
}
