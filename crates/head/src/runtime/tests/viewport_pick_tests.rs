// SPDX-License-Identifier: GPL-2.0-only
//! `interaction.beginPick` sessions: exact answers, clipping, cancellation, and TCP delivery.

use super::{call_wire, dummy_capture};
use crate::runtime::{
    DesktopRuntime,
    wire_server::{AutomationTcpServer, dispatch_wire_request, serve_reader_writer},
};
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Cursor, Write},
    net::TcpStream,
    time::{Duration, Instant},
};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const EXTENT: [u32; 2] = [1280, 800];

fn frame(rt: &mut Runtime) {
    rt.step_frame(EXTENT, [1.0, 1.0], 1.0 / 60.0).unwrap();
}

/// Look down on a 2 cm cube at the origin. The view is about 10 cm high.
pub(super) fn runtime_over_cube() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Pick"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let cube = json!({"kind": "block", "min": [-1, -1, -1], "max": [1, 1, 1]});
    let handle = call_wire(&mut rt, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, base);
    frame(&mut rt);
    let view = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

fn begin(rt: &mut Runtime, id: &str, multi: bool) {
    let args = json!({"pickId": id, "prompt": "Select the seed", "multi": multi});
    call_wire(rt, METHOD_INTERACTION_BEGIN_PICK, args);
}

fn click(rt: &mut Runtime, x: i32, y: i32) -> Vec<ViewportPickedEvent> {
    call_wire(
        rt,
        METHOD_VIEWPORT_CLICK,
        json!({"x": x, "y": y, "button": "left"}),
    );
    frame(rt);
    rt.take_viewport_pick_events()
}

fn error_of(rt: &mut Runtime, method: &str, args: &Value) -> String {
    let mut capture = dummy_capture;
    let reply = rt.dispatch_wire(method, args.to_string().as_bytes(), &mut capture);
    reply.unwrap_err().to_string()
}

#[test]
fn a_click_answers_with_the_exact_face_and_ends_the_session() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    begin(&mut rt, "seed", false);
    assert_eq!(rt.status_message(), "Select the seed");
    assert!(
        click(&mut rt, 900, 400).is_empty(),
        "a miss keeps the session"
    );

    let events = click(&mut rt, 680, 400);
    let [event] = events.as_slice() else {
        panic!("expected one event, got {events:?}")
    };
    assert_eq!(
        (event.type_.as_str(), event.pick_id.as_str()),
        (EVENT_VIEWPORT_PICKED, "seed")
    );
    // Pixel centre (680.5, 400.5) is 40.5 pixels right of and 0.5 pixels below the centre.
    let pixel = rt.current_camera().scale / f64::from(EXTENT[1]);
    let expected = [40.5 * pixel, -0.5 * pixel, 1.0];
    let error = event.point.iter().zip(expected).map(|(a, b)| (a - b).abs());
    assert!(error.fold(0.0, f64::max) < 1e-9, "{event:?}");
    assert_eq!(event.normal, [0.0, 0.0, 1.0]);
    let bodies = call_wire(&mut rt, METHOD_BODY_LIST, json!({}));
    assert_eq!(bodies["bodies"][0]["key"], event.body_key);
    let keys = call_wire(&mut rt, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    assert!(keys.to_string().contains(&event.face_key));
    assert!(
        click(&mut rt, 680, 400).is_empty(),
        "the session is complete"
    );
}

#[test]
fn a_pick_sees_only_what_the_clipping_planes_keep() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    begin(&mut rt, "inner", true);
    for (capped, count) in [(false, 1), (true, 0)] {
        let plane = json!({"origin": [0, 0, 0], "normal": [0, 0, 1]});
        let planes = json!({"planes": [plane], "capVisible": capped});
        call_wire(&mut rt, METHOD_VIEW_SET_CLIPPING_PLANES, planes);
        let events = click(&mut rt, 680, 400);
        assert_eq!(events.len(), count, "capVisible {capped}: {events:?}");
        assert!(events.iter().all(|event| event.point[2] == -1.0));
    }
    call_wire(&mut rt, METHOD_VIEW_SET_CLIPPING_PLANES, json!({}));
    assert_eq!(click(&mut rt, 680, 400).len(), 1, "multi keeps the session");
}

#[test]
fn escape_cancel_and_a_new_pick_each_send_one_cancelled_event() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    begin(&mut rt, "first", false);
    begin(&mut rt, "second", false);
    call_wire(
        &mut rt,
        METHOD_INTERACTION_CANCEL_PICK,
        json!({"pickId": "second"}),
    );
    begin(&mut rt, "third", false);
    call_wire(&mut rt, METHOD_VIEWPORT_KEY, json!({"key": "Escape"}));
    frame(&mut rt);
    let events = rt.take_viewport_pick_events();
    let ids: Vec<_> = events.iter().map(|event| event.pick_id.as_str()).collect();
    assert_eq!(ids, ["first", "second", "third"]);
    assert!(events.iter().all(|event| event.cancelled));

    let stale = error_of(
        &mut rt,
        METHOD_INTERACTION_CANCEL_PICK,
        &json!({"pickId": "third"}),
    );
    assert!(stale.contains("third"), "{stale}");
    for (args, needle) in [
        (json!({"pickId": " "}), "nonempty"),
        (
            json!({"pickId": "a", "accepts": ["pointCloud"]}),
            "pointCloud",
        ),
    ] {
        let error = error_of(&mut rt, METHOD_INTERACTION_BEGIN_PICK, &args);
        assert!(error.contains(needle), "{error}");
    }
}

#[test]
fn stdio_without_a_window_refuses_a_pick() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let request =
        json!({"id": 1, "method": METHOD_INTERACTION_BEGIN_PICK, "params": {"pickId": "a"}});
    let (mut out, mut capture) = (Vec::new(), dummy_capture);
    let input = Cursor::new(request.to_string());
    serve_reader_writer(&mut rt, input, &mut out, &mut capture).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("live viewport window"), "{text}");
}

/// Send one request and answer it, as the native loop does.
fn exchange(rt: &mut Runtime, server: &AutomationTcpServer, stream: &mut TcpStream, line: &Value) {
    stream.write_all(format!("{line}\n").as_bytes()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(pending) = server.drain_pending().into_iter().next() {
            let mut capture = dummy_capture;
            let reply = dispatch_wire_request(rt, &pending.request, &mut capture);
            server.finish(pending, reply, &rt.take_viewport_pick_events());
            return;
        }
        assert!(Instant::now() < deadline, "no request arrived for {line}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn read_json(stream: &TcpStream) -> Value {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap()
}

#[test]
fn tcp_event_goes_only_to_the_client_that_started_the_pick() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    let server = AutomationTcpServer::bind("127.0.0.1:0").unwrap();
    let mut picker = TcpStream::connect(server.local_addr()).unwrap();
    let mut other = TcpStream::connect(server.local_addr()).unwrap();
    let pick = json!({"id": 1, "method": METHOD_INTERACTION_BEGIN_PICK, "params": {"pickId": "p"}});
    exchange(&mut rt, &server, &mut picker, &pick);
    assert_eq!(read_json(&picker)["id"], 1);

    let events = click(&mut rt, 640, 400);
    server.publish(&events);
    let event = read_json(&picker);
    assert_eq!(event["event"]["pickId"], "p");
    assert!(
        event.get("id").is_none(),
        "an event is not a reply: {event}"
    );

    let list = json!({"id": 7, "method": METHOD_DOCUMENTS_LIST, "params": {}});
    exchange(&mut rt, &server, &mut other, &list);
    assert_eq!(read_json(&other)["id"], 7, "the other client gets no event");
}
