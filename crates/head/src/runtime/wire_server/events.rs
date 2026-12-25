// SPDX-License-Identifier: GPL-2.0-only
//! Push events on the JSON-line wire. A reply line has an `id`; an event line has only `event`:
//! `{"event":{"type":"viewport.picked","pickId":"seed","faceKey":"..."}}`.

use super::WireRequest;
use oblikovati_api::wire::{BeginPickArgs, METHOD_INTERACTION_BEGIN_PICK, ViewportPickedEvent};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    io::Write,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, Sender},
    },
    thread,
};

#[derive(Serialize)]
struct EventLine<'a, E> {
    event: &'a E,
}

/// The ordered output lines of one TCP client. A thread writes them, thus a client that does not
/// read cannot stop the UI frame loop.
#[derive(Clone)]
pub(super) struct ClientOutbox(Sender<String>);

impl ClientOutbox {
    pub(super) fn spawn(mut writer: impl Write + Send + 'static) -> Result<Self, String> {
        let (tx, lines) = mpsc::channel::<String>();
        thread::Builder::new()
            .name("obk-wire-writer".into())
            .spawn(move || {
                for line in lines {
                    let sent = writer
                        .write_all(line.as_bytes())
                        .and_then(|()| writer.flush());
                    if sent.is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| format!("automation client: spawn writer thread: {e}"))?;
        Ok(Self(tx))
    }

    /// Queue one JSON line; an error means that the client has closed its connection.
    pub(super) fn send<T: Serialize>(&self, value: &T) -> Result<(), String> {
        self.0
            .send(json_line(value)?)
            .map_err(|_| "automation client: expected an open connection".into())
    }
}

/// All clients with an open connection.
#[derive(Clone, Default)]
pub(super) struct OpenClients(Arc<Mutex<BTreeMap<u64, ClientOutbox>>>);

impl OpenClients {
    /// Keep `client` until the result is dropped. A client that stays here after its connection
    /// would keep its socket open.
    pub(super) fn join(&self, client: ClientOutbox) -> OpenClient {
        let mut clients = self.lock();
        let number = clients.last_key_value().map_or(0, |(last, _)| last + 1);
        clients.insert(number, client);
        OpenClient {
            number,
            clients: self.clone(),
        }
    }

    pub(super) fn publish<E: Serialize>(&self, events: &[E]) {
        let clients = self.lock();
        for event in events {
            for client in clients.values() {
                // A closed connection leaves the list when its thread ends.
                let _ = client.send(&EventLine { event });
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<u64, ClientOutbox>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The place of one client in the list.
pub(super) struct OpenClient {
    number: u64,
    clients: OpenClients,
}

impl Drop for OpenClient {
    fn drop(&mut self) {
        self.clients.lock().remove(&self.number);
    }
}

/// The client that waits for each pick, by pick ID.
#[derive(Default)]
pub(super) struct PickClients(BTreeMap<String, ClientOutbox>);

impl PickClients {
    /// Remember the sender of an accepted `interaction.beginPick`.
    pub(super) fn note_request(&mut self, request: &WireRequest, client: &ClientOutbox) {
        if request.method != METHOD_INTERACTION_BEGIN_PICK {
            return;
        }
        if let Ok(args) = serde_json::from_value::<BeginPickArgs>(request.params.clone()) {
            self.0.insert(args.pick_id, client.clone());
        }
    }

    /// Send each event only to the client that started the pick.
    pub(super) fn publish(&mut self, events: &[ViewportPickedEvent]) {
        for event in events {
            let Some(client) = self.0.get(&event.pick_id) else {
                continue;
            };
            if client.send(&EventLine { event }).is_err() || event.cancelled {
                self.0.remove(&event.pick_id);
            }
        }
    }
}

/// Write each event as one line; example: `write_event_lines(&mut stdout, &events)?`.
pub(super) fn write_event_lines(
    writer: &mut impl Write,
    events: &[ViewportPickedEvent],
) -> Result<(), String> {
    for event in events {
        let line = json_line(&EventLine { event })?;
        writer
            .write_all(line.as_bytes())
            .and_then(|()| writer.flush())
            .map_err(|e| format!("wire write event: {e}"))?;
    }
    Ok(())
}

fn json_line<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value)
        .map(|line| line + "\n")
        .map_err(|e| format!("wire encode line: {e}"))
}
