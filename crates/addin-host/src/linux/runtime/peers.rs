// SPDX-License-Identifier: GPL-2.0-only
//! `addins.callAutomation` of one add-in to another (#4415).
//!
//! All add-in exports run on one native thread. A call that comes from this thread is a call from
//! inside an export, so the thread cannot take a queued control: the target runs directly. A call
//! from another thread of an add-in waits for its turn on the native thread.

use super::{surfaces::OwnedSurfaces, worker::*, *};
use crate::{automation_payload, encode_automation_reply, linux::lifecycle::AutomationExport};
use oblikovati_workspace::decode_wire_arguments;
use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError, Weak},
    thread::ThreadId,
};

#[derive(Default)]
struct RouteTable {
    worker: Option<ThreadId>,
    exports: BTreeMap<String, AutomationExport>,
    /// The add-ins that run an export now, with the outer one first.
    running: Vec<String>,
}

/// The add-ins that can answer now. The lock is never held during a foreign call.
#[derive(Default)]
pub(super) struct PeerRoutes {
    table: Mutex<RouteTable>,
    pub(super) surfaces: OwnedSurfaces,
}

/// One add-in runs an export until this value drops.
pub(super) struct Running<'a>(&'a PeerRoutes);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.table().running.pop();
    }
}

impl PeerRoutes {
    fn table(&self) -> MutexGuard<'_, RouteTable> {
        self.table.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The add-in that runs on this thread, or `None` on a different thread of an add-in.
    fn current(&self) -> Option<String> {
        let table = self.table();
        let here = table.worker == Some(thread::current().id());
        table.running.last().filter(|_| here).cloned()
    }

    /// The calling thread is the native thread from now on.
    pub(super) fn adopt_worker(&self) {
        self.table().worker = Some(thread::current().id());
    }

    pub(super) fn publish(&self, exports: BTreeMap<String, AutomationExport>) {
        self.table().exports = exports;
    }

    /// Refuse new calls to `id` before its cleanup starts.
    pub(super) fn withdraw(&self, id: &str) {
        self.table().exports.remove(id);
    }

    pub(super) fn withdraw_all(&self) {
        self.table().exports.clear();
    }

    pub(super) fn run(&self, id: &str) -> Running<'_> {
        self.table().running.push(id.to_owned());
        Running(self)
    }

    fn on_worker(&self) -> bool {
        self.table().worker == Some(thread::current().id())
    }

    fn export(&self, id: &str) -> Result<AutomationExport, Error> {
        let table = self.table();
        table.exports.get(id).copied().ok_or_else(|| {
            let known: Vec<&String> = table.exports.keys().collect();
            Error(format!(
                "{METHOD_ADD_INS_CALL_AUTOMATION}: add-in {id:?}: expected an active add-in with automation, one of {known:?}"
            ))
        })
    }

    /// An add-in that waits in an export can hold its own locks, thus a circular call can stop the
    /// native thread for ever.
    fn refuse_circle(&self, id: &str) -> Result<(), Error> {
        let table = self.table();
        if !table.running.iter().any(|running| running == id) {
            return Ok(());
        }
        Err(Error(format!(
            "{METHOD_ADD_INS_CALL_AUTOMATION}: add-in {id:?} already runs in the call {:?}: expected no circular call",
            table.running
        )))
    }

    fn call_nested(&self, args: &CallAddInAutomationArgs) -> Result<Vec<u8>, Error> {
        self.refuse_circle(&args.id)?;
        let export = self.export(&args.id)?;
        let _running = self.run(&args.id);
        // SAFETY: the table has only active libraries, and this is their native thread.
        unsafe { export.call(&args.method, &automation_payload(args)) }
    }
}

/// The callback transport of the add-ins: calls to other add-ins stay here, and the owner thread of
/// the model answers all others.
pub(super) struct PeerCaller<W: DispatchWakeup> {
    pub(super) queued: QueuedCaller<RuntimeSignal<W>>,
    pub(super) routes: Arc<PeerRoutes>,
    /// Weak, because the runtime alone decides how long the native thread lives.
    pub(super) requests: Weak<Sender<NativeRequest>>,
    pub(super) turn_limit: Duration,
}

impl<W: DispatchWakeup> Caller for PeerCaller<W> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        if method != METHOD_ADD_INS_CALL_AUTOMATION {
            let reply = self.queued.call(method, request)?;
            if let Some(owner) = self.routes.current() {
                self.routes.surfaces.note(&owner, method, request);
            }
            return Ok(reply);
        }
        let args: CallAddInAutomationArgs = decode_wire_arguments(method, request)?;
        let reply = match self.routes.on_worker() {
            true => self.routes.call_nested(&args)?,
            false => self.call_queued(&args)?,
        };
        encode_automation_reply(&reply)
    }
}

impl<W: DispatchWakeup> PeerCaller<W> {
    fn call_queued(&self, args: &CallAddInAutomationArgs) -> Result<Vec<u8>, Error> {
        self.routes.export(&args.id)?;
        let action = NativeAction::Automation(
            args.id.clone(),
            args.method.clone(),
            automation_payload(args),
        );
        let (request, reply) = NativeRequest::new(action);
        let turn = Arc::clone(&request.turn);
        let requests = self.requests.upgrade().ok_or_else(stopped)?;
        requests.send(request).map_err(|_| stopped())?;
        match self.wait_turn(&reply, &turn, args)?.outcome? {
            NativeCompletion::Automation(bytes) => Ok(bytes),
            other => Err(Error(format!(
                "add-in {:?} completed {other:?}: expected an automation reply",
                args.id
            ))),
        }
    }

    /// The limit is only for the start: a solver that already runs can need much time.
    fn wait_turn(
        &self,
        reply: &Receiver<NativeReply>,
        turn: &Turn,
        args: &CallAddInAutomationArgs,
    ) -> Result<NativeReply, Error> {
        match reply.recv_timeout(self.turn_limit) {
            Ok(reply) => Ok(reply),
            Err(mpsc::RecvTimeoutError::Timeout) if turn.abandon() => Err(Error(format!(
                "{METHOD_ADD_INS_CALL_AUTOMATION}: add-in {:?} method {:?} did not start: expected an idle native thread within {:?}",
                args.id, args.method, self.turn_limit
            ))),
            Err(mpsc::RecvTimeoutError::Timeout) => reply.recv().map_err(|_| stopped()),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(stopped()),
        }
    }
}

fn stopped() -> Error {
    Error(format!(
        "{METHOD_ADD_INS_CALL_AUTOMATION}: native thread stopped: expected a running add-in host"
    ))
}
