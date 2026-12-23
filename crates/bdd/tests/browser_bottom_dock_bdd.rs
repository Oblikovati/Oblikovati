// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box port of `#4298` #12 (`browser_bottom_native.rs`):
//! docks a panel to the inner-bottom dock (`dock != 0`), asserts non-empty dockable windows,
//! and verifies Model Browser + document tab row preservation across save, close, and restore.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    types::DOCK_BOTTOM,
    wire::{
        CaptureWindowArgs, CreateDocumentArgs, DockPlacementSpec, DockableWindowSpec,
        SaveDocumentAsArgs, SetDockableWindowArgs, SetDockableWindowVisibleArgs,
        SetWorkspaceLayoutArgs, WorkspaceLayoutSpec,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode, query_accessible_widgets};
use std::path::Path;

#[test]
fn live_inner_bottom_dock_preserves_model_browser_and_document_tabs_across_restore() {
    let config_dir = tempfile::tempdir().expect("config tempdir");
    let doc_dir = tempfile::tempdir().expect("doc tempdir");
    let part_path = doc_dir.path().join("BottomDockLayout.opd");
    let pid1 = run_initial_bottom_dock_session(config_dir.path(), doc_dir.path(), &part_path);
    let mut proc2 = spawn_live_window_with_config(config_dir.path(), &[part_path]);
    assert_ne!(
        proc2.pid(),
        pid1,
        "expected fresh PID after process restart"
    );
    // The window and the layout belong to the program that asked for them. The host does not show
    // them before that program asks again: nobody gives them content or hears their events (#4411).
    let left = proc2.client().dockable_windows().list().expect("list");
    assert_eq!(left.windows.unwrap_or_default(), Vec::new());
    dock_material_browser_inner_bottom(&proc2);
    verify_inner_bottom_dock_and_rows(&proc2, &doc_dir.path().join("after-restore.png"));
    proc2.shutdown();
}

fn run_initial_bottom_dock_session(config_dir: &Path, doc_dir: &Path, part_path: &Path) -> u32 {
    let mut proc1 = spawn_live_window_with_config(config_dir, &[]);
    let pid1 = proc1.pid();
    create_and_save_part(&proc1, part_path);
    verify_live_frame_dimensions(&proc1);
    dock_material_browser_inner_bottom(&proc1);
    verify_inner_bottom_dock_and_rows(&proc1, &doc_dir.join("before-restore.png"));
    proc1.shutdown();
    pid1
}

fn spawn_live_window_with_config(
    config_dir: &Path,
    documents: &[std::path::PathBuf],
) -> AppProcess {
    let cfg = config_dir.to_string_lossy().into_owned();
    let env = [
        ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
        ("OBK_CONFIG_DIR", cfg.as_str()),
        ("WAYLAND_DISPLAY", ""),
        ("WINIT_UNIX_BACKEND", "x11"),
    ];
    let proc = AppProcess::spawn_with_env(LaunchMode::LiveWindowTcp, documents, &env)
        .expect("spawn live oblikovati window");
    assert_mapped_os_window(&proc);
    proc
}

fn assert_mapped_os_window(proc: &AppProcess) {
    #[cfg(not(target_os = "linux"))]
    let _ = proc;
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
}

fn create_and_save_part(proc: &AppProcess, part_path: &Path) {
    let client = proc.client();
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "BottomDockLayout".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(doc.id > 0);
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc.id,
            new_full_document_name: part_path.to_string_lossy().into_owned(),
        })
        .expect("documents.saveAs(BottomDockLayout.opd)");
}

fn verify_live_frame_dimensions(proc: &AppProcess) {
    let frames = proc
        .client()
        .windows()
        .frames()
        .expect("windows.listFrames")
        .frames
        .unwrap_or_default();
    assert!(
        !frames.is_empty(),
        "expected at least one live window frame"
    );
    assert!(frames[0].width >= 640 && frames[0].height >= 400);
}

fn dock_material_browser_inner_bottom(proc: &AppProcess) {
    let client = proc.client();
    let placement = DockPlacementSpec {
        slot: DOCK_BOTTOM,
        ..Default::default()
    };
    let window = DockableWindowSpec {
        id: "material_browser".into(),
        title: "Material Browser".into(),
        dock: DOCK_BOTTOM,
        placement: Some(Box::new(placement)),
        visible: true,
        ..Default::default()
    };
    client
        .dockable_windows()
        .set(&SetDockableWindowArgs { window })
        .expect("dockableWindows.set(inner-bottom)");
    apply_inner_bottom_workspace_layout(proc);
}

fn apply_inner_bottom_workspace_layout(proc: &AppProcess) {
    let layout = WorkspaceLayoutSpec {
        left_width_px: 280,
        bottom_height_px: 200,
        ..Default::default()
    };
    proc.client()
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs { layout })
        .expect("ui.setWorkspaceLayout(inner-bottom)");
}

fn verify_inner_bottom_dock_and_rows(proc: &AppProcess, capture_path: &Path) {
    verify_non_empty_bottom_dock_id(proc);
    verify_model_browser_and_document_tab_row(proc);
    verify_window_capture_and_a11y_rows(proc, capture_path);
}

fn verify_non_empty_bottom_dock_id(proc: &AppProcess) {
    let client = proc.client();
    let api = client.dockable_windows();
    let windows = api.list().expect("list").windows.unwrap_or_default();
    assert!(
        !windows.is_empty(),
        "dockableWindows.list must not be empty"
    );
    let docked = windows
        .iter()
        .find(|w| w.id == "material_browser")
        .expect("material_browser in dockableWindows.list");
    assert!(docked.dock.0 != 0 && docked.dock == DOCK_BOTTOM && docked.visible);
    let vis = SetDockableWindowVisibleArgs {
        id: docked.id.clone(),
        visible: true,
    };
    api.set_visible(&vis).expect("setVisible");
}

fn verify_model_browser_and_document_tab_row(proc: &AppProcess) {
    let client = proc.client();
    let layout = client.ui().workspace_layout().expect("getWorkspaceLayout");
    assert!(layout.left_width_px == 280 && layout.bottom_height_px >= 100);
    let tabs = client
        .windows()
        .tabs()
        .expect("tabs")
        .tabs
        .unwrap_or_default();
    let has_active = tabs
        .iter()
        .any(|t| t.active && t.title.contains("BottomDockLayout"));
    assert!(has_active, "expected active BottomDockLayout tab: {tabs:?}");
}

fn verify_window_capture_and_a11y_rows(proc: &AppProcess, capture_path: &Path) {
    let cap = proc
        .client()
        .view()
        .capture_window(&CaptureWindowArgs {
            path: capture_path.to_string_lossy().into_owned(),
        })
        .expect("viewport.captureWindow");
    assert!(cap.width >= 640 && cap.height >= 400 && capture_path.is_file());
    // A failed or empty AT-SPI query must fail: skipping it passed the test
    // without looking at the Model Browser (PR #4375 review).
    let nodes = query_accessible_widgets(proc.pid())
        .unwrap_or_else(|e| panic!("AT-SPI query for pid {}: {e}", proc.pid()));
    assert!(
        nodes
            .iter()
            .any(|n| n.role.to_ascii_lowercase().contains("tree")),
        "expected Model Browser tree items in live AccessKit tree, got {} nodes",
        nodes.len()
    );
}
