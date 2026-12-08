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

#[test]
fn native_automation_covers_updater_events_sync_capture_ui_search_and_builtin_commands() {
    use crate::runtime::native_automation::NativeAutomation;
    use oblikovati_api::wire::{
        METHOD_APPLICATION_APPLY_UPDATE, METHOD_APPLICATION_CHECK_UPDATES,
        METHOD_APPLICATION_DOWNLOAD_UPDATE, METHOD_APPLICATION_SET_UPDATE_CHANNEL,
        METHOD_APPLICATION_UPDATE_STATUS, METHOD_COMMANDS_EXECUTE, METHOD_VIEWPORT_CAPTURE_WINDOW,
    };
    use oblikovati_gui::DeclarativeGuiEvent;
    use oblikovati_viewport::ViewportWake;
    use std::sync::{Arc, Mutex};

    struct StubWindow {
        opened_modal: bool,
        snapshots: usize,
    }
    impl crate::HeadWindow for StubWindow {
        fn events(&mut self, _: usize) -> Result<Vec<oblikovati_viewport::ViewportEvent>, String> {
            Ok(Vec::new())
        }
        fn present(&mut self) -> Result<crate::HeadPresentation, String> {
            Ok(crate::HeadPresentation::Completed)
        }
        fn wait(&mut self, _: Option<std::time::Duration>) -> Result<bool, String> {
            Ok(false)
        }
        fn finish(&mut self) -> Result<(), String> {
            Ok(())
        }
        fn set_software_update_snapshot(&mut self, _: oblikovati_gui::SoftwareUpdateSnapshot) {
            self.snapshots += 1;
        }
        fn open_software_update_modal(&mut self) {
            self.opened_modal = true;
        }
    }

    struct StubCaller;
    impl oblikovati_api::client::Caller for StubCaller {
        fn call(&self, method: &str, _: &[u8]) -> Result<Vec<u8>, oblikovati_api::Error> {
            if method == METHOD_UI_SEARCH {
                return Ok(
                    br#"{"commands":[{"id":"Addin.Extra","displayName":"Extra"}]}"#.to_vec(),
                );
            }
            Ok(br#"{"ok":true}"#.to_vec())
        }
    }

    struct StubOwner;
    impl crate::HeadSketchWork for StubOwner {}
    impl crate::HeadWork for StubOwner {
        fn poll(&mut self, _: usize) -> Result<crate::HeadWorkStatus, String> {
            Ok(Default::default())
        }
        fn close_allowed(&mut self) -> Result<bool, String> {
            Ok(true)
        }
        fn finish(&mut self) -> Result<(), String> {
            Ok(())
        }
    }
    impl crate::ScriptDocumentOwner for StubOwner {
        type Host<'a> = StubCaller;
        fn script_host(&mut self) -> Self::Host<'_> {
            StubCaller
        }
    }

    let wake = ViewportWake::new().unwrap();
    let mut auto = NativeAutomation::new(Some("127.0.0.1:0"), wake).unwrap();
    let calls = Arc::new(Mutex::new(Vec::new()));
    auto.set_updater_for_test(crate::runtime::updater_test_fakes::build_test_updater(
        false, calls,
    ));
    let _ = auto.snapshot(false);
    let _ = auto.start_background_update_check();
    let _ = auto.poll_background_update(false);

    for ev in [
        DeclarativeGuiEvent::OpenSoftwareUpdate,
        DeclarativeGuiEvent::CheckForUpdates,
        DeclarativeGuiEvent::DownloadUpdate,
        DeclarativeGuiEvent::ApplyUpdateAndRestart,
        DeclarativeGuiEvent::EscapeCommandLine,
    ] {
        let eff = auto.handle_declarative_event(&ev, false);
        if matches!(ev, DeclarativeGuiEvent::OpenSoftwareUpdate) {
            assert!(eff.open_modal);
        }
    }
    let pkg_calls = Arc::new(Mutex::new(Vec::new()));
    auto.set_updater_for_test(crate::runtime::updater_test_fakes::build_test_updater(
        true, pkg_calls,
    ));
    let _ = auto.handle_declarative_event(&DeclarativeGuiEvent::UpgradeViaPackageManager, false);
    let calls2 = Arc::new(Mutex::new(Vec::new()));
    auto.set_updater_for_test(crate::runtime::updater_test_fakes::build_test_updater(
        false, calls2,
    ));

    let addr = auto.local_addr().unwrap();
    let requests = vec![
        WireRequest {
            id: 1,
            method: METHOD_APPLICATION_UPDATE_STATUS.into(),
            params: json!({}),
        },
        WireRequest {
            id: 2,
            method: METHOD_APPLICATION_CHECK_UPDATES.into(),
            params: json!({}),
        },
        WireRequest {
            id: 3,
            method: METHOD_APPLICATION_DOWNLOAD_UPDATE.into(),
            params: json!({}),
        },
        WireRequest {
            id: 4,
            method: METHOD_APPLICATION_SET_UPDATE_CHANNEL.into(),
            params: json!({"channel": "nightly"}),
        },
        WireRequest {
            id: 5,
            method: METHOD_APPLICATION_APPLY_UPDATE.into(),
            params: json!({"privilegedPkg": false}),
        },
        WireRequest {
            id: 6,
            method: METHOD_VIEWPORT_CAPTURE.into(),
            params: json!({"path": "/tmp/stub-vp.png"}),
        },
        WireRequest {
            id: 7,
            method: METHOD_VIEWPORT_CAPTURE_WINDOW.into(),
            params: json!({"path": ""}),
        },
        WireRequest {
            id: 8,
            method: METHOD_VIEWPORT_CAPTURE.into(),
            params: json!({"path": "bad.jpg"}),
        },
        WireRequest {
            id: 9,
            method: METHOD_UI_SEARCH.into(),
            params: json!({"query": "Extrude"}),
        },
        WireRequest {
            id: 10,
            method: METHOD_COMMANDS_EXECUTE.into(),
            params: json!({"id": "Help.CheckForUpdates"}),
        },
        WireRequest {
            id: 11,
            method: METHOD_APPLICATION_API_VERSION.into(),
            params: json!({}),
        },
    ];
    let total = requests.len();
    let client = std::thread::spawn(move || {
        let mut stream = TcpStream::connect(addr).unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut replies = Vec::new();
        for req in requests {
            let line = format!("{}\n", serde_json::to_string(&req).unwrap());
            stream.write_all(line.as_bytes()).unwrap();
            stream.flush().unwrap();
            let mut raw = String::new();
            reader.read_line(&mut raw).unwrap();
            replies.push(raw.trim().to_owned());
        }
        replies
    });

    let mut win = StubWindow {
        opened_modal: false,
        snapshots: 0,
    };
    let mut owner = StubOwner;
    let mut sync_cap =
        |_: &mut dyn crate::HeadWindow, _: &mut StubOwner, _: &std::path::Path| Ok([800, 600]);
    let mut serviced = 0usize;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while serviced < total {
        let out = auto.drain_rpc(&mut win, &mut owner, &mut sync_cap).unwrap();
        if out.changed {
            serviced += 1;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "timed out servicing RPCs"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let replies = client.join().unwrap();
    assert_eq!(replies.len(), total);
    assert!(replies[0].contains("\"ok\":"), "{}", replies[0]);
    assert!(replies[5].contains("\"ok\":"), "{}", replies[5]);
    assert!(replies[6].contains("\"ok\":"), "{}", replies[6]);
    assert!(replies[7].contains("\"error\":"), "{}", replies[7]);
    assert!(replies[8].contains("\"ok\":"), "{}", replies[8]);
    assert!(replies[9].contains("\"ok\":"), "{}", replies[9]);
    assert!(win.opened_modal);
    assert!(win.snapshots >= 1);
}
