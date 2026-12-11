// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `wire_server` JSON-line stdio/TCP wire dispatch and CLI parsing.

use super::{DesktopRuntime, dummy_capture};
use crate::{
    HeadCommand, HeadOptions, parse_arguments,
    runtime::wire_server::{
        AutomationTcpServer, WireRequest, WireResponse, dispatch_wire_request,
        reject_headless_capture, serve_reader_writer,
    },
};
use oblikovati_api::wire::{
    METHOD_APPLICATION_API_VERSION, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_LIST,
    METHOD_UI_SEARCH, METHOD_VIEWPORT_CAPTURE,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::{
    ffi::OsString,
    io::{BufRead, BufReader, Cursor, Write},
    net::TcpStream,
    path::PathBuf,
};

#[test]
fn parses_wire_stdio_and_automation_listen_arguments() {
    let stdio = parse_arguments(&[OsString::from("--wire-stdio"), OsString::from("part.opd")])
        .expect("parse --wire-stdio");
    assert_eq!(
        stdio,
        HeadCommand::WireStdio {
            documents: vec![PathBuf::from("part.opd")]
        }
    );

    let tcp = parse_arguments(&[
        OsString::from("--automation-listen=127.0.0.1:0"),
        OsString::from("--frames"),
        OsString::from("5"),
    ])
    .expect("parse --automation-listen");
    assert_eq!(
        tcp,
        HeadCommand::AutomationWindow {
            options: HeadOptions { frames: Some(5) },
            listen: "127.0.0.1:0".into(),
            documents: Vec::new(),
        }
    );

    assert!(
        parse_arguments(&[
            OsString::from("--wire-stdio"),
            OsString::from("--automation-listen"),
            OsString::from("127.0.0.1:0"),
        ])
        .is_err()
    );
    assert!(parse_arguments(&[OsString::from("--automation-listen")]).is_err());
}

#[test]
fn serve_reader_writer_dispatches_only_public_api_methods() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let png = tmp.path().join("shot.png");

    let input = [
        json!({"id": 1, "method": METHOD_DOCUMENTS_CREATE, "params": {"type": "part", "name": "WirePart"}}),
        json!({"id": 2, "method": METHOD_DOCUMENTS_LIST, "params": {}}),
        json!({"id": 3, "method": METHOD_UI_SEARCH, "params": {"query": "extrude"}}),
        json!({"id": 4, "method": METHOD_VIEWPORT_CAPTURE, "params": {"path": png.to_string_lossy()}}),
        json!({"id": 5, "method": METHOD_APPLICATION_API_VERSION, "params": {}}),
    ]
    .into_iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n");

    let mut out = Vec::new();
    let mut cap = dummy_capture;
    serve_reader_writer(&mut rt, Cursor::new(input.as_bytes()), &mut out, &mut cap).unwrap();
    assert!(png.exists());

    let replies: Vec<WireResponse> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies.len(), 5);
    assert!(replies.iter().all(|r| r.error.is_none() && r.ok.is_some()));
    let docs = replies[1].ok.as_ref().unwrap()["documents"]
        .as_array()
        .unwrap();
    assert_eq!(docs.len(), 1);
}

#[test]
fn rejects_non_loopback_bind_and_headless_synthetic_capture() {
    let err = AutomationTcpServer::bind("0.0.0.0:0")
        .err()
        .expect("0.0.0.0 must be rejected");
    assert!(err.contains("loopback"), "{err}");
    let cap_err = reject_headless_capture().unwrap_err();
    assert!(cap_err.contains("live native Vulkan window"), "{cap_err}");
}

#[test]
fn automation_tcp_server_round_trips_public_wire_request_via_ui_drain() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();
    let server = AutomationTcpServer::bind("127.0.0.1:0").unwrap();
    let addr = server.local_addr();

    let client = std::thread::spawn(move || {
        let mut stream = TcpStream::connect(addr).unwrap();
        let req = WireRequest {
            id: 42,
            method: METHOD_APPLICATION_API_VERSION.into(),
            params: json!({}),
        };
        let line = format!("{}\n", serde_json::to_string(&req).unwrap());
        stream.write_all(line.as_bytes()).unwrap();
        stream.flush().unwrap();
        let mut reader = BufReader::new(stream);
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply.trim().to_owned()
    });

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let expected = loop {
        let batch = server.drain_pending();
        if !batch.is_empty() {
            let mut last_expected = None;
            for pending in batch {
                let mut cap = dummy_capture;
                let res = dispatch_wire_request(&mut rt, &pending.request, &mut cap);
                assert_eq!(res.id, 42);
                assert!(res.error.is_none());
                assert!(res.ok.is_some());
                last_expected = Some(serde_json::to_string(&res).unwrap());
                pending.respond(res);
            }
            break last_expected.expect("expected dispatched reply");
        }
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for TCP RPC"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    };

    let reply = client.join().unwrap();
    assert_eq!(reply, expected);
}
