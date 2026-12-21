// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DeclarativeCommandWindow`, `DeclarativeModelBrowser`, and embedded
//! M50/M51 declarative surfaces hosted inside the single canonical `GuiFrameEngine` (`#4326`).

use super::{StubTool, full_test_panel_spec, sample_catalog_and_router, *};
use crate::{GuiFrameEngine, GuiInputEvent};
use oblikovati_api::{types::PART_RIBBON, wire::SubmitCommandLineArgs};
use oblikovati_command_core::{CommandRepl, RouteDecision};
use oblikovati_foundation::FeatureId;

#[test]
fn command_window_model_browser_and_gui_frame_engine_run_full_declarative_frame() {
    let (catalog, router) = sample_catalog_and_router();
    let mut repl = CommandRepl::new(catalog.clone());
    repl.register_tool_factory("Create.Extrude", || Box::new(StubTool));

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

    // ModelBrowser dispatches EditFeature only for editable rows (Part features), not occurrences/sheets.
    let mut browser = DeclarativeModelBrowser::default();
    let feat_id = FeatureId::new(7).unwrap();
    let editable_row = BrowserFeatureRow {
        id: feat_id,
        name: "Extrusion1".into(),
        kind: "Extrude".into(),
        editable: true,
        suppressed: false,
        healthy: true,
        health_summary: String::new(),
    };
    let occurrence_row = BrowserFeatureRow {
        id: FeatureId::new(1).unwrap(),
        name: "Bracket:1".into(),
        kind: "Occurrence".into(),
        editable: false,
        suppressed: false,
        healthy: true,
        health_summary: String::new(),
    };
    evs.clear();
    browser.trigger_edit_row(&occurrence_row, &mut evs);
    assert!(
        evs.is_empty(),
        "non-editable occurrence must not emit EditFeature"
    );
    browser.trigger_edit_row(&editable_row, &mut evs);
    assert_eq!(browser.selected(), Some(feat_id));
    assert_eq!(evs, [DeclarativeGuiEvent::EditFeature(feat_id)]);

    // GuiFrameEngine is the single canonical desktop shell: zero-doc HomeWorkspace active after
    // first frame, no floating declarative Command/Model windows on clean startup, full QAT/docks.
    let mut engine = GuiFrameEngine::new().unwrap();
    assert!(!engine.command_window().is_open());
    assert!(!engine.model_browser_declarative().is_open());
    assert_eq!(engine.quick_access_declarative().entries(&catalog).len(), 3);
    assert!(!engine.show_key_tips());
    engine.set_show_key_tips(true);
    assert!(engine.show_key_tips());

    engine.open_property_panel(full_test_panel_spec());
    assert!(engine.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('f') }));
    assert!(engine.command_window().is_open());
    engine.model_browser_declarative_mut().set_open(true);
    let rows = vec![editable_row];
    let out = engine
        .frame_with_declarative(
            [1280, 720],
            [1.0, 1.0],
            1.0 / 60.0,
            &[GuiInputEvent::PointerMoved([200.0, 120.0])],
            Some("Editing Extrusion1"),
            &DeclarativeFrameContext {
                document_title: "Part1",
                ribbon_key: &PART_RIBBON,
                catalog: &catalog,
                repl: &repl,
                router: &router,
                browser_rows: &rows,
            },
        )
        .unwrap();
    assert!(engine.home_in_front());
    assert_eq!(out.draws.extent, [1280, 720]);
    assert!(!out.draws.batches.is_empty());

    assert!(engine.atlas().extent[0] > 0);
    assert!(
        engine
            .resources()
            .binding(crate::GuiTextureKey::FONT.raw())
            .is_ok()
    );
    engine.update_property_panel(full_test_panel_spec());
    engine.close_property_panel();
    assert!(!engine.property_panel().is_open());
    engine.command_window_mut().set_open(false);
    assert!(!engine.command_window().is_open());
    engine.command_window_mut().set_open(true);
    engine.model_browser_declarative_mut().set_open(false);
    assert!(!engine.model_browser_declarative().is_open());
    engine.model_browser_declarative_mut().set_open(true);
    engine.ribbon_declarative_mut().select_tab("Tools");
    assert_eq!(engine.ribbon_declarative_mut().active_tab(), Some("Tools"));
    engine.command_search_declarative_mut().open();
    assert_eq!(engine.command_search_declarative().query(), "");
    engine.quick_access_declarative_mut().pin("Custom.Widget");

    let mixed_rows = vec![
        BrowserFeatureRow {
            id: feat_id,
            name: "Suppressed1".into(),
            kind: "Fillet".into(),
            editable: true,
            suppressed: true,
            healthy: true,
            health_summary: String::new(),
        },
        BrowserFeatureRow {
            id: FeatureId::new(8).unwrap(),
            name: "Broken1".into(),
            kind: "Shell".into(),
            editable: true,
            suppressed: false,
            healthy: false,
            health_summary: "zero thickness".into(),
        },
    ];
    let _ = engine
        .frame_with_declarative(
            [1280, 720],
            [0.0, -1.0],
            1.0 / 60.0,
            &[],
            None,
            &DeclarativeFrameContext {
                document_title: "Part1",
                ribbon_key: &PART_RIBBON,
                catalog: &catalog,
                repl: &repl,
                router: &router,
                browser_rows: &mixed_rows,
            },
        )
        .unwrap();
}

#[test]
fn software_update_dialog_and_status_bar_badge_render_inside_gui_frame_engine() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let catalog = CommandCatalog::new();
    let repl = CommandRepl::new(CommandCatalog::new());
    let router = KeyboardRouter::with_canonical_defaults();

    // 1. Standalone ready-to-apply with unsaved documents + progress bar + badge
    let snap = crate::declarative::SoftwareUpdateSnapshot {
        current_version: "0.0017000.1.0".into(),
        channel: "stable".into(),
        origin_badge: "Windows Per-User Setup".into(),
        package_manager_command: None,
        privileged_package_command: None,
        available_version: Some("0.0017000.2.0".into()),
        release_notes_summary: "Native installers and verified rollback.".into(),
        download_progress: Some(0.75),
        ready_to_apply: true,
        has_unsaved_documents: true,
        status_detail: "Verified update ready to install".into(),
    };
    assert_eq!(
        snap.status_bar_badge().as_deref(),
        Some("Update v0.0017000.2.0 available")
    );
    engine.set_update_snapshot(snap);
    engine.open_software_update();
    assert!(engine.software_update().is_open());

    let ctx = DeclarativeFrameContext {
        document_title: "Part1",
        ribbon_key: &PART_RIBBON,
        catalog: &catalog,
        repl: &repl,
        router: &router,
        browser_rows: &[],
    };
    let out = engine
        .frame_with_declarative(
            [1280, 720],
            [1.0, 1.0],
            1.0 / 60.0,
            &[],
            Some("Ready"),
            &ctx,
        )
        .unwrap();
    assert!(!out.draws.batches.is_empty());

    // 2. Package-managed APT install displays exact apt command + pkexec upgrade button
    engine.set_update_snapshot(crate::declarative::SoftwareUpdateSnapshot {
        current_version: "0.0017000.1.0".into(),
        channel: "stable".into(),
        origin_badge: "APT (.deb) Package".into(),
        package_manager_command: Some(
            "sudo apt-get update && sudo apt-get install --only-upgrade oblikovati".into(),
        ),
        privileged_package_command: Some(
            "pkexec apt-get install -y --only-upgrade oblikovati".into(),
        ),
        available_version: Some("0.0017000.2.0".into()),
        release_notes_summary: String::new(),
        download_progress: None,
        ready_to_apply: false,
        has_unsaved_documents: false,
        status_detail: "Update available via APT".into(),
    });
    let out2 = engine
        .frame_with_declarative(
            [1280, 720],
            [1.0, 1.0],
            1.0 / 60.0,
            &[],
            Some("Ready"),
            &ctx,
        )
        .unwrap();
    assert!(!out2.draws.batches.is_empty());

    // 3. Downloading state renders progress bar and hides Restart button until ready_to_apply
    engine.set_update_snapshot(crate::declarative::SoftwareUpdateSnapshot {
        current_version: "0.0017000.1.0".into(),
        channel: "stable".into(),
        origin_badge: "Linux AppImage".into(),
        package_manager_command: None,
        privileged_package_command: None,
        available_version: Some("0.0017000.2.0".into()),
        release_notes_summary: String::new(),
        download_progress: Some(0.42),
        ready_to_apply: false,
        has_unsaved_documents: false,
        status_detail: "Downloading verified update...".into(),
    });
    let out3 = engine
        .frame_with_declarative(
            [1280, 720],
            [1.0, 1.0],
            1.0 / 60.0,
            &[],
            Some("Ready"),
            &ctx,
        )
        .unwrap();
    assert!(!out3.draws.batches.is_empty());
}

#[test]
fn command_window_seed_push_focus_and_history_edge_cases() {
    let (catalog, _) = sample_catalog_and_router();
    let mut repl = CommandRepl::new(catalog);
    let mut cmd_win = DeclarativeCommandWindow::default();
    cmd_win.set_open(false);
    assert!(!cmd_win.apply_route_decision(&RouteDecision::ModalTextWidget));
    cmd_win.request_focus();
    assert!(!cmd_win.focus_requested());
    cmd_win.recall_history_up(&repl);
    cmd_win.recall_history_down(&repl);

    assert!(cmd_win.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('r') }));
    cmd_win.push_input_char('e');
    assert_eq!(cmd_win.input(), "re");
    cmd_win.request_focus();
    assert!(cmd_win.focus_requested());

    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "EXTRUDE".into(),
    });
    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "FILLET".into(),
    });
    cmd_win.recall_history_up(&repl);
    let newest = cmd_win.input().to_owned();
    cmd_win.recall_history_up(&repl);
    let older = cmd_win.input().to_owned();
    assert_ne!(newest, older);
    cmd_win.recall_history_up(&repl);
    assert_eq!(cmd_win.input(), older);
    cmd_win.recall_history_down(&repl);
    assert_eq!(cmd_win.input(), newest);
    cmd_win.recall_history_down(&repl);
    assert!(cmd_win.input().is_empty());
}

#[test]
fn gui_frame_engine_owns_the_single_shell_panel_lifecycle() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.open_shell_panel(ShellPanelKind::MaterialAppearanceBrowser);
    engine.shell_panel_interaction_mut().set_filter("Steel");
    assert_eq!(engine.shell_panel_interaction().filter_query(), "Steel");
    assert!(engine.take_committed_shell_spec().is_none());
    engine
        .declarative
        .sync_shell_panel_events(&[PropertyPanelEvent::Apply]);
    assert!(engine.take_committed_shell_spec().is_some());
    assert!(engine.take_committed_shell_spec().is_none());
    engine.close_shell_panel();
    assert_eq!(engine.active_shell_panel(), None);
    assert!(!engine.property_panel().is_open());
}

#[test]
fn opening_a_part_panel_closes_the_open_shell_panel() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.open_shell_panel(ShellPanelKind::ApplicationOptions);
    engine
        .declarative
        .sync_shell_panel_events(&[PropertyPanelEvent::Ok]);
    let spec = PartPanelKind::Coil.declarative_panel_spec("Coil".into());
    engine.open_part_property_panel(PartPanelKind::Coil, spec);
    assert_eq!(engine.active_shell_panel(), None);
    assert!(engine.take_committed_shell_spec().is_none());
    assert_eq!(engine.active_part_panel(), Some(PartPanelKind::Coil));
}

#[test]
fn standalone_cancel_and_title_bar_close_clear_shell_panel_state() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.open_shell_panel(ShellPanelKind::ApplicationOptions);
    engine
        .declarative
        .sync_shell_panel_events(&[PropertyPanelEvent::Cancel]);
    assert_eq!(engine.active_shell_panel(), None);
    assert!(!engine.property_panel().is_open());
    assert_eq!(
        engine.take_cancelled_shell_panel(),
        Some(ShellPanelKind::ApplicationOptions)
    );
    assert_eq!(engine.take_cancelled_shell_panel(), None);
}

#[test]
fn title_bar_close_without_event_clears_shell_panel_state() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.open_shell_panel(ShellPanelKind::Projects);
    engine.declarative.property_panel.close();
    engine.declarative.sync_shell_panel_events(&[]);
    assert_eq!(engine.active_shell_panel(), None);
    assert_eq!(
        engine.peek_cancelled_shell_panel(),
        Some(ShellPanelKind::Projects)
    );
    assert_eq!(
        engine.take_cancelled_shell_panel(),
        Some(ShellPanelKind::Projects)
    );
    assert_eq!(engine.peek_cancelled_shell_panel(), None);
}

#[test]
fn opening_a_shell_panel_cancels_active_sketch_panel() {
    use crate::declarative::SketchPanelKind;
    use oblikovati_command_core::ToolLaunchMode;
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    assert_eq!(
        engine.sketch_panels().active_panel(),
        Some(SketchPanelKind::Line)
    );
    engine.open_shell_panel(ShellPanelKind::ApplicationOptions);
    assert_eq!(engine.sketch_panels().active_panel(), None);
    assert_eq!(
        engine.active_shell_panel(),
        Some(ShellPanelKind::ApplicationOptions)
    );
}
