// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn gather_floating_windows_moves_offscreen_to_main_screen() {
    let mut win = StudioWindowsState::default();
    win.floating_windows.push(StudioFloatingWindow {
        x: 3200,
        y: -400,
        monitor_connected: false,
    });
    win.gather_floating_windows();
    assert!(win.floating_windows[0].monitor_connected);
    assert!((0..1920).contains(&win.floating_windows[0].x));
    assert!((0..1080).contains(&win.floating_windows[0].y));
}

#[test]
fn default_xy_cplane_is_protected_from_deletion() {
    let mut win = StudioWindowsState::default();
    assert!(!win.try_delete_cplane("XY"));
    assert!(win.cplanes.iter().any(|p| p.name == "XY"));
    assert!(win.prompt_message.as_deref().unwrap().contains("protected"));
}

#[test]
fn sbd_group_delete_cascades_to_children() {
    let mut win = StudioWindowsState::default();
    win.sbd_nodes.insert(
        "Group1".into(),
        StudioSbdNode {
            name: "Group1".into(),
            parent: None,
            children: vec!["A".into(), "B".into()],
        },
    );
    win.sbd_nodes.insert(
        "A".into(),
        StudioSbdNode {
            name: "A".into(),
            parent: Some("Group1".into()),
            children: Vec::new(),
        },
    );
    win.sbd_nodes.insert(
        "B".into(),
        StudioSbdNode {
            name: "B".into(),
            parent: Some("Group1".into()),
            children: Vec::new(),
        },
    );
    assert!(win.delete_sbd_group("Group1"));
    assert!(win.sbd_nodes.is_empty());
}
