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
use oblikovati_api::wire::{METHOD_SCRIPT_RUN, ViewportPickedEvent};
use oblikovati_viewport::ViewportWake;
use oblikovati_workspace::NativeDocumentFiles;
use std::io::Write;

type Desktop = DesktopRuntime<NativeDocumentFiles>;

/// The automation server of one window, or nothing when the user did not start it.
pub(super) struct AutomationClients(Option<AutomationTcpServer>);

impl AutomationClients {
    /// Listen on `address` and tell the caller the port that the system selected.
    pub(super) fn listen(address: Option<&str>, wake: ViewportWake) -> Result<Self, String> {
        let Some(address) = address else {
            return Ok(Self(None));
        };
        let server = AutomationTcpServer::bind_with_wake(address, Some(wake))?;
        let mut stdout = std::io::stdout().lock();
        let _ = writeln!(stdout, "OBK_AUTOMATION_ADDR={}", server.local_addr());
        let _ = stdout.flush();
        Ok(Self(Some(server)))
    }

    pub(super) fn publish(&self, events: &[ViewportPickedEvent]) {
        if let Some(server) = &self.0 {
            server.publish(events);
        }
    }

    /// Answer the queued requests of one frame.
    pub(super) fn answer(
        &mut self,
        window: &mut NativeLoopContext,
        desktop: &mut Desktop,
        addins: &mut AddIns,
    ) {
        let Some(server) = &self.0 else {
            return;
        };
        for pending in server.drain_pending() {
            let (reply, events) = answer_client(window, desktop, addins, &pending.request);
            finish(server, addins, pending, reply, &events);
        }
    }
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
