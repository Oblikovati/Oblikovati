// SPDX-License-Identifier: GPL-2.0-only
//! Command catalog, Command Bar REPL, UI search, and headless camera wire handlers.

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{
    events::DomainEvent,
    workspace::{CameraState, Workspace},
};
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::{CATALOG_WIRE_METHODS, REPL_WIRE_METHOD};
use oblikovati_storage::DocumentFiles;
use serde::Deserialize;

const METHOD_CAMERA_GET: &str = "camera.get";
const METHOD_CAMERA_SET: &str = "camera.set";
const METHOD_CAMERA_VIEW: &str = "camera.view";
const METHOD_CAMERA_ORBIT: &str = "camera.orbit";
const METHOD_CAMERA_ZOOM: &str = "camera.zoom";
const METHOD_CAMERA_FIT: &str = "camera.fit";

pub(super) const METHODS: &[&str] = &[
    METHOD_COMMANDS_LIST,
    METHOD_COMMANDS_EXECUTE,
    METHOD_UI_SEARCH,
    METHOD_COMMAND_LINE_SUBMIT,
    METHOD_VIEW_SET_CAMERA,
    METHOD_CAMERA_GET,
    METHOD_CAMERA_SET,
    METHOD_CAMERA_VIEW,
    METHOD_CAMERA_ORBIT,
    METHOD_CAMERA_ZOOM,
    METHOD_CAMERA_FIT,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == REPL_WIRE_METHOD {
        return Some(command_line_submit(ws, request));
    }
    if method == METHOD_UI_SEARCH {
        return Some(ui_search(ws, request));
    }
    if CATALOG_WIRE_METHODS.contains(&method) {
        return Some(dispatch_catalog(ws, method, request));
    }
    try_camera(ws, method, request)
}

fn dispatch_catalog<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_COMMANDS_LIST => encode_wire_reply(&ws.catalog().list()),
        METHOD_COMMANDS_EXECUTE => execute_command(ws, request),
        _ => Err(Error(format!("unsupported catalog method {method:?}"))),
    }
}

fn execute_command<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ExecuteCommandArgs = decode_wire_arguments(METHOD_COMMANDS_EXECUTE, request)?;
    ws.events_mut().publish(DomainEvent::CommandStarted {
        command_id: args.id.clone(),
    });
    let outcome = ws.catalog().execute(&args);
    ws.events_mut().publish(DomainEvent::CommandEnded {
        command_id: args.id.clone(),
        committed: outcome.is_ok(),
    });
    let exec = outcome.map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&serde_json::json!({
        "ok": true,
        "commandId": exec.command_id,
    }))
}

fn ui_search<F: DocumentFiles>(ws: &Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SearchCommandsArgs = decode_wire_arguments(METHOD_UI_SEARCH, request)?;
    encode_wire_reply(&ws.catalog().search(&args))
}

fn command_line_submit<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SubmitCommandLineArgs = decode_wire_arguments(METHOD_COMMAND_LINE_SUBMIT, request)?;
    encode_wire_reply(&ws.repl_mut().submit(&args))
}

fn try_camera<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_CAMERA_GET => encode_wire_reply(ws.camera()),
        METHOD_CAMERA_SET | METHOD_VIEW_SET_CAMERA => camera_set(ws, request),
        METHOD_CAMERA_VIEW => camera_view(ws, request),
        METHOD_CAMERA_ORBIT => camera_orbit(ws, request),
        METHOD_CAMERA_ZOOM => camera_zoom(ws, request),
        METHOD_CAMERA_FIT => camera_fit(ws),
        _ => return None,
    })
}

fn camera_set<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CameraSetArgs = decode_wire_arguments(METHOD_CAMERA_SET, request)?;
    let cam = ws.camera_mut();
    if let Some(eye) = args.eye {
        cam.eye = eye;
    }
    if let Some(target) = args.target {
        cam.target = target;
    }
    if let Some(up) = args.up {
        cam.up = up;
    }
    if let Some(fov) = args.fov_degrees {
        cam.fov_degrees = fov;
    }
    encode_wire_reply(ws.camera())
}

fn camera_view<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CameraViewArgs = decode_wire_arguments(METHOD_CAMERA_VIEW, request)?;
    let (eye, up) = preset_camera(&args.view);
    let cam = ws.camera_mut();
    cam.eye = eye;
    cam.target = [0.0, 0.0, 0.0];
    cam.up = up;
    encode_wire_reply(ws.camera())
}

fn preset_camera(view: &str) -> ([f64; 3], [f64; 3]) {
    match view.trim().to_ascii_lowercase().as_str() {
        "front" => ([0.0, -20.0, 0.0], [0.0, 0.0, 1.0]),
        "top" => ([0.0, 0.0, 20.0], [0.0, 1.0, 0.0]),
        "right" => ([20.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        _ => ([10.0, 10.0, 10.0], [0.0, 0.0, 1.0]),
    }
}

fn camera_orbit<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CameraOrbitArgs = decode_wire_arguments(METHOD_CAMERA_ORBIT, request)?;
    let cam = ws.camera_mut();
    let dx = cam.eye[0] - cam.target[0];
    let dy = cam.eye[1] - cam.target[1];
    let (s, c) = args.yaw_radians.sin_cos();
    cam.eye[0] = cam.target[0] + dx * c - dy * s;
    cam.eye[1] = cam.target[1] + dx * s + dy * c;
    encode_wire_reply(ws.camera())
}

fn camera_zoom<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CameraZoomArgs = decode_wire_arguments(METHOD_CAMERA_ZOOM, request)?;
    let scale = if args.factor > 0.0 && args.factor.is_finite() {
        args.factor
    } else {
        1.0
    };
    let cam = ws.camera_mut();
    for i in 0..3 {
        cam.eye[i] = cam.target[i] + (cam.eye[i] - cam.target[i]) / scale;
    }
    encode_wire_reply(ws.camera())
}

fn camera_fit<F: DocumentFiles>(ws: &mut Workspace<F>) -> Result<Vec<u8>, Error> {
    *ws.camera_mut() = CameraState::default();
    encode_wire_reply(ws.camera())
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CameraSetArgs {
    eye: Option<[f64; 3]>,
    target: Option<[f64; 3]>,
    up: Option<[f64; 3]>,
    fov_degrees: Option<f64>,
}

#[derive(Default, Deserialize)]
struct CameraViewArgs {
    #[serde(default)]
    view: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CameraOrbitArgs {
    #[serde(default)]
    yaw_radians: f64,
}

#[derive(Default, Deserialize)]
struct CameraZoomArgs {
    #[serde(default)]
    factor: f64,
}
