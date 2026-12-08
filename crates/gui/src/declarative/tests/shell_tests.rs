// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DeclarativeCommandWindow`, `DeclarativeModelBrowser`, and `DeclarativeDesktopShell`.

use super::{StubTool, full_test_panel_spec, sample_catalog_and_router, *};
use crate::GuiInputEvent;
use oblikovati_api::{types::PART_RIBBON, wire::SubmitCommandLineArgs};
use oblikovati_command_core::{CommandRepl, RouteDecision};
use oblikovati_foundation::FeatureId;

#[test]
fn command_window_model_browser_and_desktop_shell_run_full_declarative_frame() {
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

    // DeclarativeDesktopShell default QAT entries resolve all 3 canonical commands in catalog.
    let mut shell = DeclarativeDesktopShell::new().unwrap();
    assert_eq!(shell.quick_access().entries(&catalog).len(), 3);
    assert!(!shell.show_key_tips());
    shell.set_show_key_tips(true);
    assert!(shell.show_key_tips());

    shell.open_property_panel(full_test_panel_spec());
    shell.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('f') });
    let rows = vec![editable_row];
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
            browser_rows: &mixed_rows,
            status: None,
        })
        .unwrap();
}

#[test]
fn software_update_dialog_and_status_bar_badge_render_for_standalone_and_package_managed() {
    let mut shell = DeclarativeDesktopShell::new().unwrap();
    let catalog = CommandCatalog::new();
    let repl = CommandRepl::new(CommandCatalog::new());
    let router = KeyboardRouter::with_canonical_defaults();

    // 1. Standalone ready-to-apply with unsaved documents + progress bar + badge
    let snap = crate::declarative::SoftwareUpdateSnapshot {
        current_version: "0.0016900.1.0".into(),
        channel: "stable".into(),
        origin_badge: "Windows Per-User Setup".into(),
        package_manager_command: None,
        privileged_package_command: None,
        available_version: Some("0.0016900.2.0".into()),
        release_notes_summary: "Native installers and verified rollback.".into(),
        download_progress: Some(0.75),
        ready_to_apply: true,
        has_unsaved_documents: true,
        status_detail: "Verified update ready to install".into(),
    };
    assert_eq!(
        snap.status_bar_badge().as_deref(),
        Some("Update v0.0016900.2.0 available")
    );
    shell.set_update_snapshot(snap);
    shell.software_update_mut().set_open(true);
    assert!(shell.software_update().is_open());

    let out = shell
        .draw_frame(DeclarativeFrameInput {
            extent: [1280, 720],
            framebuffer_scale: [1.0, 1.0],
            delta_seconds: 1.0 / 60.0,
            events: &[],
            document_title: "Part1",
            ribbon_key: &PART_RIBBON,
            catalog: &catalog,
            repl: &repl,
            router: &router,
            browser_rows: &[],
            status: Some("Ready"),
        })
        .unwrap();
    assert!(!out.draws.batches.is_empty());

    // 2. Package-managed APT install displays exact apt command + pkexec upgrade button
    shell.set_update_snapshot(crate::declarative::SoftwareUpdateSnapshot {
        current_version: "0.0016900.1.0".into(),
        channel: "stable".into(),
        origin_badge: "APT (.deb) Package".into(),
        package_manager_command: Some(
            "sudo apt-get update && sudo apt-get install --only-upgrade oblikovati".into(),
        ),
        privileged_package_command: Some(
            "pkexec apt-get install -y --only-upgrade oblikovati".into(),
        ),
        available_version: Some("0.0016900.2.0".into()),
        release_notes_summary: String::new(),
        download_progress: None,
        ready_to_apply: false,
        has_unsaved_documents: false,
        status_detail: "Update available via APT".into(),
    });
    let out2 = shell
        .draw_frame(DeclarativeFrameInput {
            extent: [1280, 720],
            framebuffer_scale: [1.0, 1.0],
            delta_seconds: 1.0 / 60.0,
            events: &[],
            document_title: "Part1",
            ribbon_key: &PART_RIBBON,
            catalog: &catalog,
            repl: &repl,
            router: &router,
            browser_rows: &[],
            status: Some("Ready"),
        })
        .unwrap();
    assert!(!out2.draws.batches.is_empty());

    // 3. Downloading state renders progress bar and hides Restart button until ready_to_apply
    shell.set_update_snapshot(crate::declarative::SoftwareUpdateSnapshot {
        current_version: "0.0016900.1.0".into(),
        channel: "stable".into(),
        origin_badge: "Linux AppImage".into(),
        package_manager_command: None,
        privileged_package_command: None,
        available_version: Some("0.0016900.2.0".into()),
        release_notes_summary: String::new(),
        download_progress: Some(0.42),
        ready_to_apply: false,
        has_unsaved_documents: false,
        status_detail: "Downloading verified update...".into(),
    });
    let out3 = shell
        .draw_frame(DeclarativeFrameInput {
            extent: [1280, 720],
            framebuffer_scale: [1.0, 1.0],
            delta_seconds: 1.0 / 60.0,
            events: &[],
            document_title: "Part1",
            ribbon_key: &PART_RIBBON,
            catalog: &catalog,
            repl: &repl,
            router: &router,
            browser_rows: &[],
            status: Some("Ready"),
        })
        .unwrap();
    assert!(!out3.draws.batches.is_empty());
}
