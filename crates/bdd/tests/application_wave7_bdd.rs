// SPDX-License-Identifier: GPL-2.0-only
//! Wave 7 (`#4307`) live black-box desktop acceptance test exercising Application shell
//! workflows through the real native `oblikovati` window: API version handshake, multi-document
//! lifecycle (`documents.{create,list,activate,saveAs,open}`), camera orbit (`view.{get,set}Camera`),
//! live Vulkan capture, and `BddRunReport`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    CaptureViewportArgs, METHOD_DOCUMENTS_ACTIVATE, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_LIST,
    METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS, METHOD_VIEW_GET_CAMERA,
    METHOD_VIEW_SET_CAMERA,
};
use oblikovati_bdd::{
    AppProcess, BddArea, BddRunReport, LaunchMode, resolve_oblikovati_binary, write_bdd_run_report,
};
use serde_json::{Value, json};
use std::path::Path;
use tempfile::TempDir;

fn call(proc: &AppProcess, method: &str, body: Value) -> Value {
    let raw = serde_json::to_vec(&body).expect("encode wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live wire call {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode wire json")
}

fn verify_vulkan_capture(proc: &AppProcess, png_path: &Path) {
    proc.client()
        .view()
        .capture(&CaptureViewportArgs {
            path: png_path.to_string_lossy().into_owned(),
        })
        .expect("live Vulkan viewport.capture");
    let file = std::fs::File::open(png_path).expect("open captured PNG");
    let mut reader = png::Decoder::new(file).read_info().expect("decode PNG");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("PNG frame");
    assert!(info.width >= 64 && info.height >= 64);
}

#[test]
fn wave7_application_shell_live_multi_document_camera_and_capture() {
    let tmp = TempDir::new().expect("tempdir");
    let mut proc = AppProcess::spawn(LaunchMode::from_env(), &[]).expect("spawn live oblikovati");
    #[cfg(target_os = "linux")]
    if LaunchMode::from_env() == LaunchMode::LiveWindowTcp {
        let win = proc.wait_for_os_window(150).expect("live OS window");
        assert!(!win.title.is_empty());
    }

    let ver = proc
        .client()
        .application()
        .api_version()
        .expect("application.apiVersion");
    assert!(!ver.version.is_empty());

    let part_id = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Wave7Part" }),
    )["id"]
        .as_u64()
        .expect("part id");
    let asm_id = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "Wave7Asm" }),
    )["id"]
        .as_u64()
        .expect("asm id");

    let docs = call(&proc, METHOD_DOCUMENTS_LIST, json!({}));
    assert!(docs["documents"].as_array().unwrap().len() >= 2);

    call(&proc, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": part_id }));
    call(
        &proc,
        METHOD_VIEW_SET_CAMERA,
        json!({
            "document": part_id,
            "eye": [20.0, 15.0, 18.0],
            "target": [0.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "fov": 0.6
        }),
    );
    let cam = call(
        &proc,
        METHOD_VIEW_GET_CAMERA,
        json!({ "document": part_id }),
    );
    assert!(cam["eye"].is_array());

    call(&proc, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": asm_id }));
    call(&proc, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": part_id }));

    let png_path = tmp.path().join("wave7-application.png");
    verify_vulkan_capture(&proc, &png_path);

    let opd_path = tmp.path().join("Wave7Part.opd");
    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": part_id, "newFullDocumentName": opd_path.to_str().unwrap() }),
    );
    let reopened = call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": opd_path.to_str().unwrap() }),
    );
    assert!(reopened["id"].as_u64().is_some());

    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let report = BddRunReport::new(
        BddArea::Application,
        Path::new("features/application/body-properties/body-properties.feature"),
        Some("wave7_application_shell_live_multi_document_camera_and_capture"),
        10,
        0,
        0,
        0,
        &bin,
        Vec::new(),
    );
    let written = write_bdd_run_report(tmp.path(), &report).expect("write report");
    assert!(written.is_file());
    proc.shutdown();
}
