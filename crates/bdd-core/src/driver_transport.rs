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

/// The connection, and the start of a line that was not complete at the time limit.
struct Wire {
    io: TransportIo,
    started_line: Vec<u8>,
}

impl Wire {
    fn round_trip(&mut self, request: &WireEnvelope<'_>) -> Result<WireReply, String> {
        let line = serde_json::to_string(request).map_err(|e| format!("wire encode: {e}"))?;
        let (writer, reader): (&mut dyn Write, &mut dyn BufRead) = match &mut self.io {
            TransportIo::Stdio { writer, reader } => (writer, reader),
            TransportIo::Tcp { writer, reader } => (writer, reader),
        };
        write_line(request.method, writer, &line)?;
        loop {
            let line = read_line(request.method, reader, &mut self.started_line)?;
            // The host can push an event at each time; it is not the answer of this call.
            if line.starts_with(EVENT_START) {
                continue;
            }
            let reply: WireReply =
                serde_json::from_str(&line).map_err(|e| format!("wire decode reply: {e}"))?;
            if !is_late(&reply, request.id) {
                return Ok(reply);
            }
        }
    }
}

/// True for the answer of a request that was given up at its time limit. Without this check, the
/// next request took that answer as its own (#4405).
fn is_late(reply: &WireReply, request: u64) -> bool {
    (1..request).contains(&reply.id)
}

fn write_line(method: &str, writer: &mut dyn Write, line: &str) -> Result<(), String> {
    writer
        .write_all(line.as_bytes())
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|e| format!("wire write for {method:?}: {e}"))
}

/// The next complete line. At the time limit, the bytes of a part of a line stay in `started`.
fn read_line(
    method: &str,
    reader: &mut dyn BufRead,
    started: &mut Vec<u8>,
) -> Result<String, String> {
    let fail = |cause: &dyn std::fmt::Display| format!("wire read for {method:?}: {cause}");
    let n = reader.read_until(b'\n', started).map_err(|e| fail(&e))?;
    if n == 0 {
        return Err(format!(
            "wire EOF for {method:?}: oblikovati process closed connection"
        ));
    }
    String::from_utf8(std::mem::take(started)).map_err(|e| fail(&e))
}

/// [`Caller`] implementation talking to the spawned `oblikovati` process via public wire JSON lines.
pub struct WireCaller {
    next_id: AtomicU64,
    wire: RefCell<Wire>,
}

impl WireCaller {
    pub fn new(io: TransportIo) -> Self {
        Self {
            next_id: AtomicU64::new(1),
            wire: RefCell::new(Wire {
                io,
                started_line: Vec::new(),
            }),
        }
    }

    fn call_public(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let request = WireEnvelope { id, method, params };
        let reply = self.wire.borrow_mut().round_trip(&request)?;
        answer_of(method, reply)
    }
}

fn answer_of(method: &str, reply: WireReply) -> Result<Value, String> {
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

#[cfg(test)]
mod late_answer_tests {
    use super::{TransportIo, WireCaller};
    use serde_json::json;
    use std::{
        io::{BufRead, BufReader, Write},
        net::{TcpListener, TcpStream},
        sync::mpsc::{Receiver, channel},
        thread::spawn,
        time::Duration,
    };

    const TIME_LIMIT: Duration = Duration::from_millis(50);

    /// Sends the first half of the first answer, and the rest only with the second request.
    fn slow_host(mut stream: TcpStream, given_up: &Receiver<()>) {
        let mut requests = BufReader::new(stream.try_clone().unwrap()).lines();
        let first = requests.next();
        assert!(first.is_some());
        stream.write_all(br#"{"id":1,"ok""#).unwrap();
        given_up.recv().unwrap();
        stream.write_all(b":\"first\"}\n").unwrap();
        let second = requests.next();
        assert!(second.is_some());
        stream.write_all(b"{\"id\":2,\"ok\":\"second\"}\n").unwrap();
    }

    /// The answer of a request at its time limit was the answer of the next request (#4405).
    #[test]
    fn a_late_answer_is_not_the_answer_of_the_next_request() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let writer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        let (give_up, given_up) = channel();
        let host = spawn(move || slow_host(stream, &given_up));
        writer.set_read_timeout(Some(TIME_LIMIT)).unwrap();
        let reader = BufReader::new(writer.try_clone().unwrap());
        let caller = WireCaller::new(TransportIo::Tcp { writer, reader });

        let error = caller.call_public("slow", json!({})).unwrap_err();
        assert!(error.contains("wire read for \"slow\""), "{error}");
        let limit = Some(Duration::from_secs(10));
        let wire = caller.wire.borrow();
        if let TransportIo::Tcp { writer, .. } = &wire.io {
            writer.set_read_timeout(limit).unwrap();
        }
        drop(wire);
        give_up.send(()).unwrap();
        assert_eq!(caller.call_public("quick", json!({})).unwrap(), "second");
        host.join().unwrap();
    }
}
