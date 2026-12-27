// SPDX-License-Identifier: GPL-2.0-only
//! The clients of `--automation-listen`: their requests, the events of their picks, and the
//! programs that they send.

use super::{AddIns, NativeLoopContext, addin_bridge::with_settled_capture};
use crate::runtime::{
    DesktopRuntime,
    wire_server::{
        AutomationTcpServer, PendingRpc, WireRequest, WireResponse, decode_wire_reply,
        dispatch_wire_request,
    },
};
use oblikovati_api::wire::{AddInsChangedEvent, METHOD_SCRIPT_RUN, ViewportPickedEvent};
use oblikovati_viewport::ViewportWake;
use oblikovati_workspace::NativeDocumentFiles;
use std::{collections::BTreeMap, io::Write};

type Desktop = DesktopRuntime<NativeDocumentFiles>;

/// The clients of one window. Without a server there are no clients.
pub(super) struct AutomationClients {
    server: Option<AutomationTcpServer>,
    /// The requests that wait for an add-in, by the number of the answer.
    waiting: BTreeMap<u64, PendingRpc>,
}

impl AutomationClients {
    /// Listen on `address` and tell the caller the port that the system selected.
    pub(super) fn listen(address: Option<&str>, wake: ViewportWake) -> Result<Self, String> {
        let server = address
            .map(|address| AutomationTcpServer::bind_with_wake(address, Some(wake)))
            .transpose()?;
        if let Some(server) = &server {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "OBK_AUTOMATION_ADDR={}", server.local_addr());
            let _ = stdout.flush();
        }
        Ok(Self {
            server,
            waiting: BTreeMap::new(),
        })
    }

    pub(super) fn publish(&self, events: &[ViewportPickedEvent]) {
        if let Some(server) = &self.server {
            server.publish(events);
        }
    }

    /// Tell each client which add-ins started or stopped (#4440).
    pub(super) fn tell_all(&self, changes: &[AddInsChangedEvent]) {
        if let Some(server) = &self.server {
            server.publish_to_all(changes);
        }
    }

    /// Answer the queued requests of one frame.
    pub(super) fn answer(
        &mut self,
        window: &mut NativeLoopContext,
        desktop: &mut Desktop,
        addins: &mut AddIns,
    ) {
        let Some(server) = &self.server else {
            return;
        };
        let left = server.take_left_graphics();
        desktop.workspace_mut().forget_client_graphics(&left);
        answer_control_replies(server, &mut self.waiting, addins);
        for pending in server.drain_pending() {
            let Some(pending) = wait_for_addin(&mut self.waiting, addins, pending) else {
                continue;
            };
            let (reply, events) = answer_client(window, desktop, addins, &pending.request);
            finish(server, addins, pending, reply, &events);
        }
    }
}

fn answer_control_replies(
    server: &AutomationTcpServer,
    waiting: &mut BTreeMap<u64, PendingRpc>,
    addins: &mut AddIns,
) {
    for (number, answer) in addins.take_control_answers() {
        if let Some(pending) = waiting.remove(&number) {
            let reply = decode_wire_reply(pending.request.id, answer);
            finish(server, addins, pending, reply, &[]);
        }
    }
}

/// Keep `pending` until its add-in control is complete, or return a request without a control.
fn wait_for_addin(
    waiting: &mut BTreeMap<u64, PendingRpc>,
    addins: &mut AddIns,
    pending: PendingRpc,
) -> Option<PendingRpc> {
    let params = pending.request.params.to_string();
    match addins.queue_control(&pending.request.method, params.as_bytes()) {
        None => return Some(pending),
        Some(Ok(number)) => drop(waiting.insert(number, pending)),
        Some(Err(cause)) => {
            let reply = WireResponse::err(pending.request.id, cause.to_string());
            pending.respond(reply);
        }
    }
    None
}

fn finish(
    server: &AutomationTcpServer,
    addins: &mut AddIns,
    pending: PendingRpc,
    reply: WireResponse,
    events: &[ViewportPickedEvent],
) {
    if reply.error.is_none() {
        addins.note_other_client_call(&pending.request.method);
    }
    server.finish(pending, reply, events);
}

fn answer_client(
    window: &mut NativeLoopContext,
    desktop: &mut Desktop,
    addins: &mut AddIns,
    request: &WireRequest,
) -> (WireResponse, Vec<ViewportPickedEvent>) {
    let params = request.params.to_string();
    if let Some(reply) = addins.catalog_reply(&request.method, params.as_bytes()) {
        return (decode_wire_reply(request.id, reply), Vec::new());
    }
    if request.method == METHOD_SCRIPT_RUN {
        let (reply, events) = addins.run_client_program(desktop, window, params.as_bytes());
        return (decode_wire_reply(request.id, reply), events);
    }
    let reply = with_settled_capture(desktop, window, &request.method, |desktop, capture| {
        dispatch_wire_request(desktop, request, capture)
    });
    (reply, addins.route(desktop.take_viewport_pick_events()))
}
