// SPDX-License-Identifier: GPL-2.0-only
//! Black-box JSON-line wire automation server for `oblikovati --wire-stdio` and
//! `oblikovati --automation-listen <addr>`, delegating every public wire call to
//! [`super::DesktopRuntime::dispatch_wire`].

use super::DesktopRuntime;
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, NativeDocumentFiles};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

const HEADLESS_CAPTURE_EXTENT: [u32; 2] = [1280, 720];

/// Wire JSON-line request envelope accepted by `--wire-stdio` and `--automation-listen`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WireRequest {
    pub id: u64,
    pub method: String,
    #[serde(default = "default_params")]
    pub params: Value,
}

/// Wire JSON-line reply envelope emitted by `--wire-stdio` and `--automation-listen`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WireResponse {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ok: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl WireResponse {
    fn ok(id: u64, value: Value) -> Self {
        Self {
            id,
            ok: Some(value),
            error: None,
        }
    }

    fn err(id: u64, error: impl Into<String>) -> Self {
        Self {
            id,
            ok: None,
            error: Some(error.into()),
        }
    }
}

fn default_params() -> Value {
    json!({})
}

/// Pending RPC request queued from a background TCP client thread to the main UI frame loop.
pub struct PendingRpc {
    pub request: WireRequest,
    reply: Sender<WireResponse>,
}

impl PendingRpc {
    pub fn respond(self, response: WireResponse) {
        let _ = self.reply.send(response);
    }
}

/// Non-blocking loopback TCP automation listener used by `oblikovati --automation-listen`.
pub struct AutomationTcpServer {
    local_addr: SocketAddr,
    rx: Receiver<PendingRpc>,
}

impl AutomationTcpServer {
    /// Bind a loopback TCP listener on `addr` and spawn a lightweight accept thread.
    pub fn bind(addr: &str) -> Result<Self, String> {
        let listener = TcpListener::bind(addr)
            .map_err(|e| format!("automation listen {addr:?}: bind failed: {e}"))?;
        let local_addr = listener
            .local_addr()
            .map_err(|e| format!("automation listen {addr:?}: local_addr failed: {e}"))?;
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("obk-wire-accept".into())
            .spawn(move || accept_loop(listener, tx))
            .map_err(|e| format!("automation listen: spawn accept thread: {e}"))?;
        Ok(Self { local_addr, rx })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Drain all currently queued RPC requests without blocking the UI frame loop.
    pub fn drain_pending(&self) -> Vec<PendingRpc> {
        let mut batch = Vec::new();
        while let Ok(item) = self.rx.try_recv() {
            batch.push(item);
        }
        batch
    }
}

fn accept_loop(listener: TcpListener, tx: Sender<PendingRpc>) {
    for stream in listener.incoming().flatten() {
        let client_tx = tx.clone();
        let _ = thread::Builder::new()
            .name("obk-wire-client".into())
            .spawn(move || serve_tcp_client(stream, client_tx));
    }
}

fn serve_tcp_client(stream: TcpStream, tx: Sender<PendingRpc>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let Ok(raw) = line else {
            break;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<WireRequest>(trimmed) {
            Ok(request) => forward_to_ui(request, &tx),
            Err(err) => WireResponse::err(0, format!("wire decode: {err}")),
        };
        if write_response_line(&mut writer, &response).is_err() {
            break;
        }
    }
}

fn forward_to_ui(request: WireRequest, tx: &Sender<PendingRpc>) -> WireResponse {
    let id = request.id;
    let (reply_tx, reply_rx) = mpsc::channel();
    if tx
        .send(PendingRpc {
            request,
            reply: reply_tx,
        })
        .is_err()
    {
        return WireResponse::err(id, "desktop runtime closed");
    }
    reply_rx
        .recv()
        .unwrap_or_else(|_| WireResponse::err(id, "desktop runtime dropped reply"))
}

/// Serve headless `oblikovati --wire-stdio` over stdin/stdout JSON lines.
pub fn run_wire_stdio(documents: &[PathBuf]) -> Result<(), String> {
    let version = build_version_string();
    let mut desktop = DesktopRuntime::new(NativeDocumentFiles, version)?;
    desktop.open_initial_paths(documents)?;
    let stdin = io::stdin();
    let stdout = io::stdout();
    serve_reader_writer(
        &mut desktop,
        stdin.lock(),
        stdout.lock(),
        &mut headless_capture,
    )
}

/// Serve JSON-line requests from `reader` into `desktop`, writing responses to `writer`.
pub fn serve_reader_writer<F: DocumentFiles, R: BufRead, W: Write>(
    desktop: &mut DesktopRuntime<F>,
    reader: R,
    mut writer: W,
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> Result<(), String> {
    for line in reader.lines() {
        let raw = line.map_err(|e| format!("wire stdio read: {e}"))?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<WireRequest>(trimmed) {
            Ok(req) => dispatch_wire_request(desktop, &req, capture),
            Err(err) => WireResponse::err(0, format!("wire decode: {err}")),
        };
        write_response_line(&mut writer, &response)?;
        if desktop.exit_requested() {
            break;
        }
    }
    Ok(())
}

/// Dispatch a single [`WireRequest`] against [`DesktopRuntime`] and return its [`WireResponse`].
pub fn dispatch_wire_request<F: DocumentFiles>(
    desktop: &mut DesktopRuntime<F>,
    req: &WireRequest,
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> WireResponse {
    match req.method.as_str() {
        "runtime.status" => runtime_status_reply(desktop, req.id),
        "runtime.stepFrame" => step_frame_reply(desktop, req),
        "runtime.shutdown" => {
            desktop.request_exit();
            WireResponse::ok(req.id, json!({"ok": true}))
        }
        _ => dispatch_public_api(desktop, req, capture),
    }
}

fn dispatch_public_api<F: DocumentFiles>(
    desktop: &mut DesktopRuntime<F>,
    req: &WireRequest,
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> WireResponse {
    let payload = match serde_json::to_vec(&req.params) {
        Ok(bytes) => bytes,
        Err(err) => return WireResponse::err(req.id, format!("wire encode params: {err}")),
    };
    match desktop.dispatch_wire(&req.method, &payload, capture) {
        Ok(reply_bytes) => {
            let _ = desktop.sync_display_from_workspace();
            match serde_json::from_slice::<Value>(&reply_bytes) {
                Ok(val) => WireResponse::ok(req.id, val),
                Err(err) => WireResponse::err(req.id, format!("wire decode reply: {err}")),
            }
        }
        Err(err) => WireResponse::err(req.id, err.to_string()),
    }
}

fn runtime_status_reply<F: DocumentFiles>(desktop: &DesktopRuntime<F>, id: u64) -> WireResponse {
    let rows: Vec<Value> = desktop
        .browser_rows()
        .iter()
        .map(|row| json!({"id": row.id.raw(), "name": row.name, "kind": row.kind, "editable": row.editable}))
        .collect();
    WireResponse::ok(
        id,
        json!({
            "framesRendered": desktop.frames_rendered(),
            "windowTitle": desktop.window_title(),
            "statusMessage": desktop.status_message(),
            "exitRequested": desktop.exit_requested(),
            "propertyPanelOpen": desktop.shell().property_panel().is_open(),
            "commandLine": desktop.shell().command_window().input(),
            "browserRows": rows,
        }),
    )
}

fn step_frame_reply<F: DocumentFiles>(
    desktop: &mut DesktopRuntime<F>,
    req: &WireRequest,
) -> WireResponse {
    let w = req
        .params
        .get("width")
        .and_then(Value::as_u64)
        .unwrap_or(u64::from(HEADLESS_CAPTURE_EXTENT[0])) as u32;
    let h = req
        .params
        .get("height")
        .and_then(Value::as_u64)
        .unwrap_or(u64::from(HEADLESS_CAPTURE_EXTENT[1])) as u32;
    match desktop.step_frame([w.max(1), h.max(1)], [1.0, 1.0], 1.0 / 60.0) {
        Ok(output) => WireResponse::ok(
            req.id,
            json!({
                "framesRendered": desktop.frames_rendered(),
                "batchCount": output.draws.batches.len(),
                "windowTitle": desktop.window_title(),
            }),
        ),
        Err(err) => WireResponse::err(req.id, err),
    }
}

fn headless_capture() -> Result<ViewportCapture, String> {
    let [w, h] = HEADLESS_CAPTURE_EXTENT;
    let mut rgba = vec![240u8; (w as usize) * (h as usize) * 4];
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel[0] = 44;
        pixel[1] = 48;
        pixel[2] = 56;
        pixel[3] = 255;
    }
    Ok(ViewportCapture {
        view_id: 1,
        scene_generation: 1,
        camera_generation: 1,
        surface_generation: 1,
        overlay_generation: 1,
        extent: [w, h],
        rgba,
    })
}

fn write_response_line<W: Write>(writer: &mut W, response: &WireResponse) -> Result<(), String> {
    serde_json::to_writer(&mut *writer, response)
        .map_err(|e| format!("wire write response: {e}"))?;
    writer
        .write_all(b"\n")
        .and_then(|()| writer.flush())
        .map_err(|e| format!("wire flush response: {e}"))
}

fn build_version_string() -> String {
    oblikovati_cli::BuildIdentity::parse(oblikovati_cli::BUILD_MANIFEST)
        .map(|id| id.version)
        .unwrap_or_else(|_| "0.1.0".into())
}
