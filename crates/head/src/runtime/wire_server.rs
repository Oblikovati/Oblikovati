// SPDX-License-Identifier: GPL-2.0-only
//! Black-box JSON-line wire automation server for `oblikovati --wire-stdio` and
//! `oblikovati --automation-listen <addr>`, delegating every request strictly to
//! [`super::DesktopRuntime::dispatch_wire`] (`oblikovati-api` public wire contract).

mod events;

use self::events::{ClientOutbox, OpenClients, PickClients, write_event_lines};
use super::DesktopRuntime;
use oblikovati_api::wire::ViewportPickedEvent;
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, GraphicsOwners, NativeDocumentFiles};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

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
    pub(super) fn ok(id: u64, value: Value) -> Self {
        Self {
            id,
            ok: Some(value),
            error: None,
        }
    }

    pub(super) fn err(id: u64, error: impl Into<String>) -> Self {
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
    client: ClientOutbox,
    /// The number of the connection.
    connection: u64,
}

impl PendingRpc {
    /// Send the completed wire response back to the waiting client thread.
    pub fn respond(self, response: WireResponse) {
        let _ = self.reply.send(response);
    }
}

/// Non-blocking loopback TCP automation listener used by `oblikovati --automation-listen`.
pub struct AutomationTcpServer {
    local_addr: SocketAddr,
    rx: Receiver<PendingRpc>,
    pick_clients: RefCell<PickClients>,
    open_clients: OpenClients,
    /// The connection that made each group of client graphics.
    graphics: RefCell<GraphicsOwners<u64>>,
}

/// What the thread of a client needs to reach the UI frame loop.
#[derive(Clone)]
struct ClientDoor {
    requests: Sender<PendingRpc>,
    wake: Option<oblikovati_viewport::ViewportWake>,
    open: OpenClients,
}

impl AutomationTcpServer {
    /// Bind a loopback-only TCP listener on `addr` and spawn a lightweight accept thread.
    pub fn bind(addr: &str) -> Result<Self, String> {
        Self::bind_with_wake(addr, None)
    }

    /// Bind a loopback-only TCP listener that wakes `wake` whenever a client submits an RPC.
    pub fn bind_with_wake(
        addr: &str,
        wake: Option<oblikovati_viewport::ViewportWake>,
    ) -> Result<Self, String> {
        let (listener, local_addr) = bind_loopback_listener(addr)?;
        let (requests, rx) = mpsc::channel();
        let open_clients = OpenClients::default();
        let door = ClientDoor {
            requests,
            wake,
            open: open_clients.clone(),
        };
        spawn_accept_thread(listener, door)?;
        Ok(Self::from_parts(local_addr, rx, open_clients))
    }

    fn from_parts(
        local_addr: SocketAddr,
        rx: Receiver<PendingRpc>,
        open_clients: OpenClients,
    ) -> Self {
        Self {
            local_addr,
            rx,
            pick_clients: RefCell::default(),
            graphics: RefCell::default(),
            open_clients,
        }
    }

    /// Return the bound local loopback socket address of this automation listener.
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Send `events` to the clients that started the picks. Example: `server.publish(&events)`.
    pub fn publish(&self, events: &[ViewportPickedEvent]) {
        self.pick_clients.borrow_mut().publish(events);
    }

    /// Send `events` to each client with an open connection.
    /// Example: `server.publish_to_all(&runtime.take_changes())`.
    pub fn publish_to_all<E: Serialize>(&self, events: &[E]) {
        self.open_clients.publish(events);
    }

    /// The client graphics of the connections that closed since the last call (#4389).
    /// Example: `workspace.forget_client_graphics(&server.take_left_graphics())`.
    pub fn take_left_graphics(&self) -> GraphicsOwners<u64> {
        let closed = self.open_clients.take_closed();
        self.graphics.borrow_mut().take(&closed)
    }

    /// Answer `pending` after the events that its request caused, and remember the pick or the
    /// graphics that it made. Example: `server.finish(pending, reply, &desktop.take_viewport_pick_events())`.
    pub fn finish(&self, pending: PendingRpc, reply: WireResponse, events: &[ViewportPickedEvent]) {
        self.publish(events);
        if reply.error.is_none() {
            let mut clients = self.pick_clients.borrow_mut();
            clients.note_request(&pending.request, &pending.client);
            let WireRequest { method, params, .. } = &pending.request;
            let mut graphics = self.graphics.borrow_mut();
            graphics.note(pending.connection, method, params);
        }
        pending.respond(reply);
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

fn bind_loopback_listener(addr: &str) -> Result<(TcpListener, SocketAddr), String> {
    let listener = TcpListener::bind(addr)
        .map_err(|e| format!("automation listen {addr:?}: bind failed: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("automation listen {addr:?}: local_addr failed: {e}"))?;
    if !local_addr.ip().is_loopback() {
        return Err(format!(
            "automation listen {addr:?}: expected loopback address, got {local_addr}"
        ));
    }
    Ok((listener, local_addr))
}

fn spawn_accept_thread(listener: TcpListener, door: ClientDoor) -> Result<(), String> {
    thread::Builder::new()
        .name("obk-wire-accept".into())
        .spawn(move || accept_loop(listener, door))
        .map_err(|e| format!("automation listen: spawn accept thread: {e}"))?;
    Ok(())
}

fn accept_loop(listener: TcpListener, door: ClientDoor) {
    for stream in listener.incoming().flatten() {
        let door = door.clone();
        let _ = thread::Builder::new()
            .name("obk-wire-client".into())
            .spawn(move || serve_tcp_client(stream, &door));
    }
}

fn serve_tcp_client(stream: TcpStream, door: &ClientDoor) {
    let Ok(client) = stream
        .try_clone()
        .map_err(|e| e.to_string())
        .and_then(ClientOutbox::spawn)
    else {
        return;
    };
    let open = door.open.join(client.clone());
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = decode_and_forward(trimmed, door, (&client, open.number));
        if client.send(&response).is_err() {
            break;
        }
    }
}

/// The output lines and the number of one client.
type Connection<'a> = (&'a ClientOutbox, u64);

fn decode_and_forward(trimmed: &str, door: &ClientDoor, client: Connection<'_>) -> WireResponse {
    match serde_json::from_str::<WireRequest>(trimmed) {
        Ok(request) => forward_to_ui(request, door, client),
        Err(err) => WireResponse::err(0, format!("wire decode: {err}")),
    }
}

fn forward_to_ui(request: WireRequest, door: &ClientDoor, client: Connection<'_>) -> WireResponse {
    let id = request.id;
    let (reply_tx, reply_rx) = mpsc::channel();
    let pending = PendingRpc {
        request,
        reply: reply_tx,
        client: client.0.clone(),
        connection: client.1,
    };
    if door.requests.send(pending).is_err() {
        return WireResponse::err(id, "desktop runtime closed");
    }
    if let Some(signal) = &door.wake {
        let _ = signal.wake();
    }
    reply_rx
        .recv()
        .unwrap_or_else(|_| WireResponse::err(id, "desktop runtime dropped reply"))
}

/// Serve headless `oblikovati --wire-stdio` over stdin/stdout JSON lines.
///
/// # Example
/// ```no_run
/// # use std::path::PathBuf;
/// oblikovati_head::runtime::run_wire_stdio(&[PathBuf::from("bracket.opd")]).unwrap();
/// ```
pub fn run_wire_stdio(documents: &[PathBuf]) -> Result<(), String> {
    let mut desktop = DesktopRuntime::new(NativeDocumentFiles, build_version_string())?
        .with_prompt_prefs_path(super::prompt_preferences::resolve_native_persist_path())?;
    desktop.open_initial_paths(documents)?;
    let stdin = io::stdin();
    let stdout = io::stdout();
    serve_reader_writer(
        &mut desktop,
        stdin.lock(),
        stdout.lock(),
        &mut reject_headless_capture,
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
        if !trimmed.is_empty() {
            serve_wire_line(desktop, &mut writer, trimmed, capture)?;
        }
        if desktop.exit_requested() {
            break;
        }
    }
    Ok(())
}

fn serve_wire_line<F: DocumentFiles, W: Write>(
    desktop: &mut DesktopRuntime<F>,
    writer: &mut W,
    trimmed: &str,
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> Result<(), String> {
    let response = dispatch_json_line(desktop, trimmed, capture);
    desktop.save_changed_options();
    write_response_line(writer, &response)?;
    write_event_lines(writer, &desktop.take_viewport_pick_events())
}

fn dispatch_json_line<F: DocumentFiles>(
    desktop: &mut DesktopRuntime<F>,
    trimmed: &str,
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> WireResponse {
    match serde_json::from_str::<WireRequest>(trimmed) {
        Ok(req) => dispatch_wire_request(desktop, &req, capture),
        Err(err) => WireResponse::err(0, format!("wire decode: {err}")),
    }
}

/// Dispatch a public `oblikovati-api` [`WireRequest`] against [`DesktopRuntime`].
pub fn dispatch_wire_request<F: DocumentFiles>(
    desktop: &mut DesktopRuntime<F>,
    req: &WireRequest,
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> WireResponse {
    let payload = match serde_json::to_vec(&req.params) {
        Ok(bytes) => bytes,
        Err(err) => return WireResponse::err(req.id, format!("wire encode params: {err}")),
    };
    decode_wire_reply(
        req.id,
        dispatch_and_sync(desktop, &req.method, &payload, capture),
    )
}

/// Run one method and show its result, for clients of the wire and for native add-ins.
pub(super) fn dispatch_and_sync<F: DocumentFiles>(
    desktop: &mut DesktopRuntime<F>,
    method: &str,
    payload: &[u8],
    capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
) -> Result<Vec<u8>, oblikovati_api::Error> {
    let reply = desktop.dispatch_wire(method, payload, capture)?;
    let _ = desktop.sync_display_from_workspace();
    Ok(reply)
}

pub(super) fn decode_wire_reply(
    id: u64,
    reply: Result<Vec<u8>, oblikovati_api::Error>,
) -> WireResponse {
    let reply_bytes = match reply {
        Ok(bytes) => bytes,
        Err(err) => return WireResponse::err(id, err.to_string()),
    };
    match serde_json::from_slice::<Value>(&reply_bytes) {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire decode reply: {err}")),
    }
}

/// Headless `--wire-stdio` has no Vulkan/OS framebuffer; never fabricate synthetic solid pixels.
pub(crate) fn reject_headless_capture() -> Result<ViewportCapture, String> {
    Err("viewport.capture requires a live native Vulkan window (--automation-listen)".into())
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
