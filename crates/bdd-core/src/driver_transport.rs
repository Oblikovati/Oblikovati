// SPDX-License-Identifier: GPL-2.0-only
//! JSON-line wire transport (`--automation-listen` TCP or `--wire-stdio`) for [`crate::AppProcess`].

use oblikovati_api::{Error as ApiError, client::Caller};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    process::{ChildStdin, ChildStdout},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

const WIRE_RPC_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Serialize)]
struct WireEnvelope<'a> {
    id: u64,
    method: &'a str,
    params: Value,
}

#[derive(Deserialize)]
struct WireReply {
    #[allow(dead_code)]
    id: u64,
    ok: Option<Value>,
    error: Option<String>,
}

/// An event line has no `id`: `{"event":{"type":"addins.changed","id":"cam","activated":true}}`.
const EVENT_START: &str = "{\"event\":";

pub enum TransportIo {
    Stdio {
        writer: ChildStdin,
        reader: BufReader<ChildStdout>,
    },
    Tcp {
        writer: TcpStream,
        reader: BufReader<TcpStream>,
    },
}

impl TransportIo {
    fn round_trip(&mut self, method: &str, request_line: &str) -> Result<String, String> {
        let (writer, reader): (&mut dyn Write, &mut dyn BufRead) = match self {
            Self::Stdio { writer, reader } => (writer, reader),
            Self::Tcp { writer, reader } => (writer, reader),
        };
        write_line(method, writer, request_line)?;
        loop {
            // The host can push an event at each time; it is not the answer of this call.
            let line = read_line(method, reader)?;
            if !line.starts_with(EVENT_START) {
                return Ok(line);
            }
        }
    }
}

fn write_line(method: &str, writer: &mut dyn Write, line: &str) -> Result<(), String> {
    writer
        .write_all(line.as_bytes())
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|e| format!("wire write for {method:?}: {e}"))
}

fn read_line(method: &str, reader: &mut dyn BufRead) -> Result<String, String> {
    let mut line = String::new();
    let n = reader
        .read_line(&mut line)
        .map_err(|e| format!("wire read for {method:?}: {e}"))?;
    if n == 0 {
        return Err(format!(
            "wire EOF for {method:?}: oblikovati process closed connection"
        ));
    }
    Ok(line)
}

/// [`Caller`] implementation talking to the spawned `oblikovati` process via public wire JSON lines.
pub struct WireCaller {
    next_id: AtomicU64,
    io: RefCell<TransportIo>,
}

impl WireCaller {
    pub fn new(io: TransportIo) -> Self {
        Self {
            next_id: AtomicU64::new(1),
            io: RefCell::new(io),
        }
    }

    fn call_public(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let line = serde_json::to_string(&WireEnvelope { id, method, params })
            .map_err(|e| format!("wire encode: {e}"))?;
        let raw_reply = self.io.borrow_mut().round_trip(method, &line)?;
        decode_reply(method, &raw_reply)
    }
}

fn decode_reply(method: &str, raw_reply: &str) -> Result<Value, String> {
    let reply: WireReply =
        serde_json::from_str(raw_reply).map_err(|e| format!("wire decode reply: {e}"))?;
    if let Some(err) = reply.error {
        return Err(err);
    }
    reply
        .ok
        .ok_or_else(|| format!("wire reply for {method:?}: missing `ok` payload"))
}

impl Caller for &WireCaller {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, ApiError> {
        let params = if request.is_empty() {
            json!({})
        } else {
            serde_json::from_slice(request)
                .map_err(|e| ApiError(format!("wire request JSON for {method:?}: {e}")))?
        };
        let value = self.call_public(method, params).map_err(ApiError)?;
        serde_json::to_vec(&value)
            .map_err(|e| ApiError(format!("wire encode reply for {method:?}: {e}")))
    }
}

pub fn connect_tcp_io(addr: &str) -> Result<TransportIo, String> {
    let sock_addr: SocketAddr = addr
        .parse()
        .map_err(|e| format!("parse automation TCP {addr:?}: {e}"))?;
    let stream = TcpStream::connect_timeout(&sock_addr, WIRE_RPC_TIMEOUT)
        .map_err(|e| format!("connect automation TCP {addr:?}: {e}"))?;
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(WIRE_RPC_TIMEOUT));
    let _ = stream.set_write_timeout(Some(WIRE_RPC_TIMEOUT));
    let writer = stream
        .try_clone()
        .map_err(|e| format!("clone automation TCP stream: {e}"))?;
    Ok(TransportIo::Tcp {
        writer,
        reader: BufReader::new(stream),
    })
}

const CLEAN_EXIT_POLL: Duration = Duration::from_millis(25);

pub fn poll_child_exit(
    child: &mut std::process::Child,
    timeout: Duration,
) -> std::io::Result<Option<std::process::ExitStatus>> {
    let mut patience = crate::wait::Patience::new(timeout);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if patience.is_over() {
            return child.try_wait();
        }
        std::thread::sleep(CLEAN_EXIT_POLL);
    }
}

/// Ask a running application to end; Windows has no such signal.
pub(crate) fn terminate_running_child(child: &mut std::process::Child) {
    if child.try_wait().ok().flatten().is_some() {
        return;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let _ = std::process::Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status();
    #[cfg(target_os = "windows")]
    let _ = child.kill();
}
