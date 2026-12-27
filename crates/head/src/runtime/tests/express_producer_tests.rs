// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` Express producer-digest wiring and `documents.loadFull` (#3964, #3966).

use super::*;
#[cfg(target_os = "linux")]
use crate::assembly_producer::current_executable_digest;
use oblikovati_api::wire::{
    DocumentInfo, LoadFullDocumentArgs, METHOD_DOCUMENTS_LOAD_FULL, METHOD_DOCUMENTS_OPEN,
    OpenDocumentArgs,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_workspace::MemoryDocumentFiles;

fn stage_express_assembly_in_runtime(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    producer_digest: String,
) -> String {
    let mut guids = DesktopGuidSource::default();
    let part_id = rt
        .workspace_mut()
        .create_document(DocumentKind::Part, "Pin", "0.170.0", &mut guids)
        .unwrap();
    rt.workspace_mut()
        .save_document_as(part_id, Path::new("/rt/pin.opd"), "0.170.0", &mut guids)
        .unwrap();

    let asm_id = rt
        .workspace_mut()
        .create_document(DocumentKind::Assembly, "SubAsm", "0.170.0", &mut guids)
        .unwrap();
    let identity = vec![
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    rt.workspace_mut()
        .edit_assembly(asm_id, "Place Pin", |asm| {
            asm.place_occurrence("Pin:1", "pin.opd", identity)
        })
        .unwrap();
    rt.workspace_mut()
        .stage_express_view(
            asm_id,
            producer_digest,
            "d".repeat(64),
            vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]],
        )
        .unwrap();
    rt.workspace_mut()
        .save_document_as(asm_id, Path::new("/rt/sub.oad"), "0.170.0", &mut guids)
        .unwrap();
    rt.workspace_mut().close_document(asm_id, true).unwrap();
    rt.workspace_mut().close_document(part_id, true).unwrap();
    "/rt/sub.oad".into()
}

#[test]
fn desktop_runtime_wires_producer_digest_into_express_open_and_load_full() {
    let _guard = lock_gui_runtime();
    let digest = "e".repeat(64);
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.set_test_producer_digest(Ok(digest.clone()));
    let path = stage_express_assembly_in_runtime(&mut rt, digest.clone());

    rt.set_test_producer_digest(Err("producer unavailable".into()));
    let req = serde_json::to_vec(&OpenDocumentArgs {
        full_document_name: path.clone(),
        visible: true,
        express: true,
        ..Default::default()
    })
    .unwrap();
    let mut no_cap = || Err("no capture".to_owned());
    let err = rt
        .dispatch_wire(METHOD_DOCUMENTS_OPEN, &req, &mut no_cap)
        .unwrap_err();
    assert!(err.0.contains("producer unavailable"), "{err:?}");
    assert!(rt.workspace().documents().is_empty());

    rt.set_test_producer_digest(Ok(digest.clone()));
    assert_eq!(rt.producer_digest().unwrap(), digest);
    let opened_bytes = rt
        .dispatch_wire(METHOD_DOCUMENTS_OPEN, &req, &mut no_cap)
        .unwrap();
    let opened: DocumentInfo = serde_json::from_slice(&opened_bytes).unwrap();
    assert!(opened.express);

    let full_req = serde_json::to_vec(&LoadFullDocumentArgs { id: opened.id }).unwrap();
    let full_bytes = rt
        .dispatch_wire(METHOD_DOCUMENTS_LOAD_FULL, &full_req, &mut no_cap)
        .unwrap();
    let full: DocumentInfo = serde_json::from_slice(&full_bytes).unwrap();
    assert!(!full.express);
    assert_eq!(rt.workspace().documents().len(), 2);
}

#[cfg(target_os = "linux")]
#[test]
fn desktop_runtime_producer_digest_matches_linux_running_executable() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let expected = current_executable_digest().unwrap();
    assert_eq!(rt.producer_digest().unwrap(), expected);
    let path = stage_express_assembly_in_runtime(&mut rt, expected);
    let req = serde_json::to_vec(&OpenDocumentArgs {
        full_document_name: path,
        visible: true,
        express: true,
        ..Default::default()
    })
    .unwrap();
    let mut no_cap = || Err("no capture".to_owned());
    let opened_bytes = rt
        .dispatch_wire(METHOD_DOCUMENTS_OPEN, &req, &mut no_cap)
        .unwrap();
    let opened: DocumentInfo = serde_json::from_slice(&opened_bytes).unwrap();
    assert!(opened.express);
}

#[test]
fn window_start_hashes_the_executable_before_the_first_express_open() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let (release, wait) = std::sync::mpsc::channel::<()>();
    rt.producer_digest.lock().unwrap().set_test_loader(move || {
        wait.recv().map_err(|error| error.to_string())?;
        Ok("a".repeat(64))
    });
    assert!(!rt.producer_digest.lock().unwrap().is_started());
    // The loader waits, thus a start on this thread would block here.
    rt.start_producer_digest();
    assert!(rt.producer_digest.lock().unwrap().is_started());
    release.send(()).unwrap();
    assert_eq!(rt.producer_digest(), Ok("a".repeat(64)));
}
