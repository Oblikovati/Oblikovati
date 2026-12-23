// SPDX-License-Identifier: GPL-2.0-only
//! Second windows of a document, their cameras, and their sketch edits (#4308).

use super::*;
use oblikovati_gui::GuiShellAction;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

fn desktop_with_part() -> (Desktop, u64) {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").expect("runtime");
    desktop.run_action(&GuiShellAction::NewPart).unwrap();
    let part = desktop.workspace.active_document_id().expect("a part");
    (desktop, part.raw())
}

fn eye_to(desktop: &mut Desktop, eye: [f64; 3]) {
    desktop.workspace.camera_mut().eye = eye;
    desktop.sync_display_from_workspace().unwrap();
}

#[test]
fn each_window_keeps_its_own_camera() {
    let (mut desktop, part) = desktop_with_part();
    eye_to(&mut desktop, [0., 0., 30.]);
    desktop
        .run_action(&GuiShellAction::NewDocumentWindow)
        .unwrap();
    let commands = desktop.build_frame_commands();
    let numbers: Vec<u32> = commands
        .document_windows
        .iter()
        .map(|it| it.number)
        .collect();
    assert_eq!(numbers, [1, 2]);
    let second = commands.active_window.expect("the second window");
    assert_ne!(second, part);
    assert!(desktop.window_title().ends_with(":2 - Oblikovati"));
    eye_to(&mut desktop, [9., 9., 9.]);
    desktop
        .run_action(&GuiShellAction::ActivateWindow(part))
        .unwrap();
    assert_eq!(desktop.workspace.camera().eye, [0., 0., 30.]);
    desktop
        .run_action(&GuiShellAction::ActivateWindow(second))
        .unwrap();
    assert_eq!(desktop.workspace.camera().eye, [9., 9., 9.]);
}

#[test]
fn a_sketch_edit_waits_in_its_window() {
    let (mut desktop, part) = desktop_with_part();
    let request = br#"{"plane":"xy"}"#;
    let mut picture = || Err("no picture".to_owned());
    desktop
        .dispatch_wire("sketch.create", request, &mut picture)
        .unwrap();
    let edited = desktop.active_sketch_index();
    assert!(edited.is_some());
    desktop
        .run_action(&GuiShellAction::NewDocumentWindow)
        .unwrap();
    assert_eq!(desktop.active_sketch_index(), None);
    let second = desktop.build_frame_commands().active_window.unwrap();
    desktop
        .run_action(&GuiShellAction::CloseDocumentWindow(second))
        .unwrap();
    assert_eq!(desktop.active_sketch_index(), edited);
    assert_eq!(desktop.build_frame_commands().active_window, Some(part));
    assert!(!desktop.window_title().contains(':'));
}

/// An add-in or a test can change the document too; the edit must survive that (#4308).
#[test]
fn a_sketch_edit_survives_a_document_change_by_the_api() {
    let (mut desktop, part) = desktop_with_part();
    let mut picture = || Err("no picture".to_owned());
    let mut call = |desktop: &mut Desktop, method: &str, request: &str| {
        let reply = desktop.dispatch_wire(method, request.as_bytes(), &mut picture);
        reply.unwrap();
    };
    call(&mut desktop, "sketch.create", r#"{"plane":"xy"}"#);
    let edited = desktop.active_sketch_index();
    call(
        &mut desktop,
        "documents.create",
        r#"{"type":"part","name":"Other"}"#,
    );
    assert_eq!(desktop.active_sketch_index(), None);
    call(&mut desktop, "sketch.create", r#"{"plane":"xy"}"#);
    desktop
        .run_action(&GuiShellAction::ActivateWindow(part))
        .unwrap();
    assert!(edited.is_some());
    assert_eq!(desktop.active_sketch_index(), edited);
    let other = r#"{"id":2}"#;
    call(&mut desktop, "documents.activate", other);
    assert!(desktop.active_sketch_index().is_some());
}

#[test]
fn the_last_window_does_not_close_alone_and_a_closed_part_takes_its_windows() {
    let (mut desktop, part) = desktop_with_part();
    assert!(desktop.close_document_window(part).is_err());
    desktop
        .run_action(&GuiShellAction::NewDocumentWindow)
        .unwrap();
    let document = oblikovati_foundation::DocumentId::new(part).unwrap();
    desktop.workspace.close_document(document, true).unwrap();
    assert!(desktop.build_frame_commands().document_windows.is_empty());
}
