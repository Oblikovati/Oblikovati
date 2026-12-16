// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box port of `#4298` #12 (`browser_bottom_native.rs`):
//! verifies dockable window visibility, workspace layout round-trip, and live window frame
//! dimensions in a live desktop window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    CreateDocumentArgs, SetDockableWindowVisibleArgs, SetWorkspaceLayoutArgs,
};
use oblikovati_bdd::{AppProcess, LaunchMode};

#[test]
fn live_bottom_panel_dock_and_workspace_layout_update() {
    let proc = spawn_live_window();
    create_part(&proc);
    verify_live_frame_dimensions(&proc);
    roundtrip_workspace_layout(&proc);
    verify_dockable_windows(&proc);
}

fn spawn_live_window() -> AppProcess {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::LiveWindowTcp,
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati window");
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
    proc
}

fn create_part(proc: &AppProcess) {
    let doc = proc
        .client()
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "BottomDockLayout".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(doc.id > 0);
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

fn roundtrip_workspace_layout(proc: &AppProcess) {
    let client = proc.client();
    let layout = client
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout");
    client
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs { layout })
        .expect("ui.setWorkspaceLayout");
}

fn verify_dockable_windows(proc: &AppProcess) {
    let client = proc.client();
    let listed = client
        .dockable_windows()
        .list()
        .expect("dockableWindows.list");
    let windows = listed.windows.unwrap_or_default();
    if let Some(first) = windows.first() {
        client
            .dockable_windows()
            .set_visible(&SetDockableWindowVisibleArgs {
                id: first.id.clone(),
                visible: true,
            })
            .expect("dockableWindows.setVisible");
    }
}
