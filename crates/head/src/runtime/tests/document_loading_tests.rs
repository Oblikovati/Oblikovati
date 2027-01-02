// SPDX-License-Identifier: GPL-2.0-only
//! The window names a file before it reads the file (#4439).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, frame, open_sketch},
};
use oblikovati_api::wire::*;
use serde_json::json;

fn open_files(rt: &Runtime) -> usize {
    rt.workspace().documents().len()
}

fn loading_name(rt: &Runtime) -> Option<String> {
    let state = rt.build_frame_commands().document_loading;
    state.map(|state| state.filename)
}

#[test]
fn the_window_shows_the_name_of_a_file_before_it_reads_the_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let path = "/work/bracket.opd";
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": path}),
    );
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, json!({"force": true}));
    frame(&mut rt);
    assert_eq!((open_files(&rt), loading_name(&rt)), (0, None));

    rt.show_and_open(OpenDocumentArgs {
        full_document_name: path.into(),
        visible: true,
        ..Default::default()
    });
    for _ in 0..2 {
        assert_eq!(loading_name(&rt).as_deref(), Some("bracket.opd"));
        let output = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
        assert!(output.activity.needs_frame(), "the read needs a next frame");
        assert_eq!(open_files(&rt), 0);
    }
    frame(&mut rt);
    assert_eq!((open_files(&rt), loading_name(&rt)), (1, None));
}

#[test]
fn a_file_that_does_not_open_gives_the_reason_and_the_next_file_opens() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    for path in ["/missing/first.opd", "/missing/second.opd"] {
        rt.show_and_open(OpenDocumentArgs {
            full_document_name: path.into(),
            ..Default::default()
        });
    }
    for name in ["first.opd", "second.opd"] {
        assert_eq!(loading_name(&rt).as_deref(), Some(name));
        for _ in 0..3 {
            frame(&mut rt);
        }
        assert!(
            rt.status_message().contains(name),
            "{}",
            rt.status_message()
        );
    }
    assert_eq!(loading_name(&rt), None);
}

#[test]
fn a_file_with_an_old_form_shows_its_warning_one_time() {
    let _lease = crate::test_context::acquire();
    let mut files = oblikovati_workspace::MemoryDocumentFiles::default();
    let path = std::path::Path::new("/work/old-plane.opd");
    let bytes = include_bytes!(
        "../../../../../test-utilities/fixtures/old-freeform/edited-plane-delete-face.opd"
    );
    files.insert(path, bytes.to_vec()).unwrap();
    let mut rt = Runtime::new(files, "0.171.0").unwrap();
    rt.open_initial_paths(&[path.to_path_buf()]).unwrap();
    frame(&mut rt);
    let shown = rt.status_message().to_owned();
    assert!(shown.contains("is from an older version"), "{shown}");

    rt.status_message = "Ready".into();
    frame(&mut rt);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn save_as_close_and_reopen_resets_stale_save_as_status_to_ready() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.handle_shell_action(&oblikovati_gui::GuiShellAction::FinishSketch);
    rt.handle_shell_action(&oblikovati_gui::GuiShellAction::Save);
    assert_eq!(rt.status_message(), "Save As required for unsaved document");

    let path = "/work/saved-doc.opd";
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": path}),
    );
    assert_eq!(rt.status_message(), "Saved document");
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, json!({"force": true}));
    assert_eq!(rt.status_message(), "Ready");
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": path, "visible": true}),
    );
    assert_eq!(rt.status_message(), "Ready");
}
