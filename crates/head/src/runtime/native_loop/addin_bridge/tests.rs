// SPDX-License-Identifier: GPL-2.0-only
//! The bridge without a window: call dispatch, capture order, pick ownership, and startup problems.

use super::*;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

struct SilentWake;
impl DispatchWakeup for SilentWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

/// A window that records the order of its calls and never gives pixels.
#[derive(Default)]
struct FakeWindow {
    log: Vec<&'static str>,
    settle_error: Option<String>,
}

impl WindowSurface<MemoryDocumentFiles> for FakeWindow {
    fn settle(&mut self, _: &mut Runtime) -> Result<(), String> {
        self.log.push("settle");
        self.settle_error.clone().map_or(Ok(()), Err)
    }
    fn capture(&mut self) -> Result<ViewportCapture, String> {
        self.log.push("capture");
        Err("fake window: no pixels".into())
    }
}

fn desktop() -> Runtime {
    let mut desktop = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    // A pick needs the extent of a drawn window.
    desktop.step_frame([1280, 800], [1.0, 1.0], 0.1).unwrap();
    desktop
}

fn bridge(libraries: Vec<PathBuf>) -> NativeAddInBridge<SilentWake> {
    NativeAddInBridge::new(libraries, SilentWake).unwrap()
}

fn no_addins() -> AddInCatalog {
    AddInCatalog::default()
}

fn call(caller: &impl Caller, method: &str, args: &Value) -> Result<Value, String> {
    let reply = caller.call(method, args.to_string().as_bytes());
    reply
        .map(|bytes| serde_json::from_slice(&bytes).unwrap())
        .map_err(|cause| cause.to_string())
}

fn picked(id: &str, cancelled: bool) -> ViewportPickedEvent {
    ViewportPickedEvent {
        pick_id: id.into(),
        cancelled,
        ..ViewportPickedEvent::default()
    }
}

#[test]
fn addin_calls_reach_the_methods_of_the_new_host() {
    let (mut desktop, mut window) = (desktop(), FakeWindow::default());
    let caller = SurfaceCaller::new(&mut desktop, &mut window, None, no_addins());
    let part = json!({"type": "part", "name": "Bridge"});
    call(&caller, METHOD_DOCUMENTS_CREATE, &part).unwrap();
    let block = json!({"kind": "block", "min": [0, 0, 0], "max": [1, 1, 1]});
    call(&caller, METHOD_BREP_CREATE_PRIMITIVE, &block).unwrap();
    let plane = json!({"planes": [{"origin": [0, 0, 0], "normal": [0, 0, 1]}]});
    call(&caller, METHOD_VIEW_SET_CLIPPING_PLANES, &plane).unwrap();
    let view = call(&caller, METHOD_VIEW_GET_CLIPPING_PLANES, &json!({})).unwrap();
    assert_eq!(view["planes"].as_array().unwrap().len(), 1, "{view}");
    let camera = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call(&caller, METHOD_VIEW_SET_CAMERA, &camera).unwrap();
    drop(caller);
    assert!(desktop.workspace().active_document_id().is_some());
}

#[test]
fn a_capture_draws_the_current_state_first() {
    let (mut desktop, mut window) = (desktop(), FakeWindow::default());
    let path = json!({"path": "/unused/capture.png"});
    let error = call(
        &SurfaceCaller::new(&mut desktop, &mut window, None, no_addins()),
        METHOD_VIEWPORT_CAPTURE_WINDOW,
        &path,
    )
    .unwrap_err();
    assert!(error.contains("no pixels"), "{error}");
    assert_eq!(window.log, ["settle", "capture"]);
    window.settle_error = Some("surface lost".into());
    let error = call(
        &SurfaceCaller::new(&mut desktop, &mut window, None, no_addins()),
        METHOD_VIEWPORT_CAPTURE_WINDOW,
        &path,
    )
    .unwrap_err();
    assert!(error.contains("surface lost"), "{error}");
    assert_eq!(window.log, ["settle", "capture", "settle"]);
}

#[test]
fn a_new_addin_pick_cancels_the_pick_of_another_client() {
    let (mut desktop, mut window) = (desktop(), FakeWindow::default());
    let begin = |id: &str| json!({"pickId": id});
    // This caller stands for a client that is not an add-in: its pick is not an add-in pick.
    let other = SurfaceCaller::new(&mut desktop, &mut window, None, no_addins());
    call(&other, METHOD_INTERACTION_BEGIN_PICK, &begin("tcp")).unwrap();
    drop(other);
    let caller = SurfaceCaller::new(&mut desktop, &mut window, None, no_addins());
    call(&caller, METHOD_INTERACTION_BEGIN_PICK, &begin("mine")).unwrap();
    let refused = call(&caller, METHOD_INTERACTION_BEGIN_PICK, &begin(" "));
    assert!(refused.is_err(), "{refused:?}");
    let (pick, own, others) = caller.into_parts();
    assert_eq!(
        pick.as_deref(),
        Some("mine"),
        "a refused pick changes nothing"
    );
    assert!(own.is_empty(), "{own:?}");
    assert_eq!(others.len(), 1, "{others:?}");
    assert!(others[0].cancelled && others[0].pick_id == "tcp");
    let caller = SurfaceCaller::new(&mut desktop, &mut window, pick, no_addins());
    call(&caller, METHOD_INTERACTION_CANCEL_PICK, &begin("mine")).unwrap();
    let (pick, own, others) = caller.into_parts();
    assert!(pick.is_none() && others.is_empty(), "{pick:?} {others:?}");
    assert!(own[0].cancelled && own[0].pick_id == "mine");
}

#[test]
fn events_go_only_to_the_client_that_owns_the_pick() {
    let mut bridge = bridge(Vec::new());
    bridge.pick = Some("mine".into());
    let others = bridge.route(vec![picked("mine", false), picked("tcp", false)]);
    assert_eq!(others.len(), 1);
    assert_eq!(others[0].pick_id, "tcp");
    bridge.note_other_client_call(METHOD_DOCUMENTS_LIST);
    assert!(bridge.pick.is_some());
    bridge.route(vec![picked("mine", true)]);
    assert!(bridge.pick.is_none());
    bridge.pick = Some("mine".into());
    bridge.note_other_client_call(METHOD_INTERACTION_BEGIN_PICK);
    assert_eq!(bridge.route(vec![picked("mine", false)]).len(), 1);
    bridge
        .finish(&mut desktop(), &mut FakeWindow::default())
        .unwrap();
}

#[test]
fn the_catalog_answers_other_clients() {
    let mut bridge = bridge(Vec::new());
    let list = bridge.catalog_reply(METHOD_ADD_INS_LIST, b"{}").unwrap();
    let list: ListAddInsResult = serde_json::from_slice(&list.unwrap()).unwrap();
    assert!(list.add_ins.unwrap_or_default().is_empty());
    let missing = bridge.catalog_reply(METHOD_ADD_INS_GET, br#"{"id":"absent"}"#);
    assert!(missing.unwrap().unwrap_err().to_string().contains("absent"));
    assert!(bridge.catalog_reply(METHOD_DOCUMENTS_LIST, b"{}").is_none());
    assert!(
        NoModel
            .call("x.y", b"")
            .unwrap_err()
            .to_string()
            .contains("x.y")
    );
    bridge
        .finish(&mut desktop(), &mut FakeWindow::default())
        .unwrap();
}

#[test]
fn each_broken_library_is_reported_and_the_startup_completes() {
    let folder = tempfile::tempdir().unwrap();
    let paths = ["a.so", "b.so"].map(|name| folder.path().join(name));
    for path in &paths {
        std::fs::write(path, b"not a shared library").unwrap();
    }
    let (mut desktop, mut window) = (desktop(), FakeWindow::default());
    let mut bridge = bridge(paths.to_vec());
    let limit = std::time::Instant::now() + Duration::from_secs(20);
    while bridge.starting() {
        assert!(
            std::time::Instant::now() < limit,
            "startup did not complete"
        );
        bridge.poll(&mut desktop, &mut window).unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    let status = desktop.status_message().to_owned();
    assert!(
        status.contains("a.so") && status.contains("b.so"),
        "{status}"
    );
    bridge.finish(&mut desktop, &mut window).unwrap();
}
