// SPDX-License-Identifier: GPL-2.0-only
use super::{
    AddInState, AddInTransport, HostBufferCounts, HostCallbackBinding, NativeAddInRegistry,
};
use oblikovati_api::{Error, client::Caller, wire::*};
use oblikovati_workspace::{
    AddInLeavings, DispatchWakeup, OwnerDispatch, QueuedCaller, owner_dispatch,
};
use std::{
    path::Path,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
mod changes;
mod controls;
mod peers;
mod queries;
mod surfaces;
mod worker;
use peers::{PeerCaller, PeerRoutes};
use queries::CatalogCaller;
pub use queries::NativeCatalogCaller;
use worker::{NativeAction, NativeReply, NativeRequest};
/// One completed native control; these are host implementation results, not new wire DTOs.
#[derive(Debug, PartialEq)]
pub enum NativeCompletion {
    Loaded(String),
    Finished,
    Automation(Vec<u8>),
    Shutdown,
}
struct RuntimeSignal<W> {
    signal: Sender<()>,
    external: Arc<W>,
}
impl<W> Clone for RuntimeSignal<W> {
    fn clone(&self) -> Self {
        Self {
            signal: self.signal.clone(),
            external: Arc::clone(&self.external),
        }
    }
}
impl<W: DispatchWakeup> DispatchWakeup for RuntimeSignal<W> {
    fn wake(&self) -> Result<(), String> {
        self.signal.send(()).map_err(|error| error.to_string())?;
        self.external.wake()
    }
}
struct RuntimeParts<W: DispatchWakeup> {
    owner: OwnerDispatch<RuntimeSignal<W>>,
    caller: QueuedCaller<RuntimeSignal<W>>,
    awake: Receiver<()>,
    requests: Arc<Sender<NativeRequest>>,
    worker: JoinHandle<()>,
}

/// Persistent foreign-call thread plus a bounded owner queue; it owns no document or UI state.
/// Poll it from native frames or wait on the CLI owner. Drop closes admission, not foreign resources.
pub struct NativeAddInRuntime<W: DispatchWakeup> {
    owner: OwnerDispatch<RuntimeSignal<W>>,
    caller: QueuedCaller<RuntimeSignal<W>>,
    awake: Receiver<()>,
    requests: Arc<Sender<NativeRequest>>,
    worker: Option<JoinHandle<()>>,
    pending: Option<Receiver<NativeReply>>,
    catalog: Vec<AddInInfo>,
    changes: Vec<AddInsChangedEvent>,
    left: AddInLeavings,
    states: Vec<(String, AddInState)>,
    counts: HostBufferCounts,
}
impl<W: DispatchWakeup + 'static> NativeAddInRuntime<W> {
    /// Bind once and start the native thread; example: `NativeAddInRuntime::new(16, timeout, wake)?;`.
    pub fn new(capacity: usize, timeout: Duration, external: W) -> Result<Self, Error> {
        let (wakeup, awake) = runtime_signal(external);
        let (owner, queued) = owner_dispatch(capacity, timeout, wakeup.clone());
        let (requests, incoming) = mpsc::channel();
        let requests = Arc::new(requests);
        let routes = Arc::new(PeerRoutes::default());
        let binding = install_peer_binding(&queued, &routes, &requests, timeout)?;
        let desktop = queued.clone();
        let worker =
            thread::spawn(move || worker::run(incoming, wakeup, binding, (&routes, &desktop)));
        Ok(Self::from_parts(RuntimeParts {
            owner,
            caller: queued,
            awake,
            requests,
            worker,
        }))
    }

    fn from_parts(parts: RuntimeParts<W>) -> Self {
        Self {
            owner: parts.owner,
            caller: parts.caller,
            awake: parts.awake,
            requests: parts.requests,
            worker: Some(parts.worker),
            pending: None,
            catalog: Vec::new(),
            changes: Vec::new(),
            left: AddInLeavings::default(),
            states: Vec::new(),
            counts: HostBufferCounts::default(),
        }
    }
    /// Clone a model-free worker transport; example: `Client::new(runtime.caller())` on a worker.
    /// It must still use the owner drain loop; owner-thread synchronous calls are refused.
    pub fn caller(&self) -> impl Caller + Clone + Send + Sync + 'static + use<W> {
        self.caller.clone()
    }
    /// Drain one frame and inspect native completion; example: `runtime.poll(32, &host)?;`.
    /// Model ownership stays with the borrowed host; accepted requests retain queue timeout semantics.
    pub fn poll<C: Caller>(
        &mut self,
        budget: usize,
        host: &C,
    ) -> Result<Option<Result<NativeCompletion, Error>>, Error> {
        let catalog = CatalogCaller {
            catalog: &self.catalog,
            model: host,
        };
        self.owner.drain(budget, &catalog)?;
        let Some(pending) = &self.pending else {
            return Ok(None);
        };
        match pending.try_recv() {
            Ok(reply) => self.complete(reply).map(Some),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => self.worker_lost(),
        }
    }
    /// Wait while draining owner calls; example: `runtime.wait(&host)?;` after start_activate.
    /// There is no foreign timeout/cancellation claim; a hung in-process library cannot be killed safely.
    pub fn wait<C: Caller>(&mut self, host: &C) -> Result<NativeCompletion, Error> {
        if self.pending.is_none() {
            return Err(Error(
                "native control absent: expected a pending operation".into(),
            ));
        }
        loop {
            if let Some(outcome) = self.poll(32, host)? {
                return outcome;
            }
            let _ = self.awake.recv_timeout(Duration::from_millis(20));
        }
    }
    /// The add-ins that started or stopped since the last call, in the order of the controls.
    /// Example: `for change in runtime.take_changes() { publish(&change); }`.
    pub fn take_changes(&mut self) -> Vec<AddInsChangedEvent> {
        std::mem::take(&mut self.changes)
    }
    /// The graphics and the questions that stopped add-ins left. The owner of the documents removes
    /// them, because the contract has no method that does it.
    /// Example: `workspace.forget_addin_leavings(&runtime.take_leavings());`.
    pub fn take_leavings(&mut self) -> AddInLeavings {
        std::mem::take(&mut self.left)
    }
    fn begin(&mut self, action: NativeAction) -> Result<(), Error> {
        if self.pending.is_some() || self.worker.is_none() {
            return Err(Error(format!(
                "native control {action:?}: expected an idle live worker"
            )));
        }
        let (request, reply) = NativeRequest::new(action);
        self.requests.send(request).map_err(|error| {
            Error(format!(
                "native control admission: expected a live worker queue: {error}"
            ))
        })?;
        self.pending = Some(reply);
        Ok(())
    }
    fn complete(&mut self, reply: NativeReply) -> Result<Result<NativeCompletion, Error>, Error> {
        self.pending = None;
        self.changes
            .extend(changes::changes(&self.catalog, &reply.catalog));
        self.catalog = reply.catalog;
        self.left.extend(reply.left);
        self.states = reply.states;
        self.counts = reply.counts;
        if reply.outcome == Ok(NativeCompletion::Shutdown) {
            self.join_worker()?;
        }
        Ok(reply.outcome)
    }
    fn join_worker(&mut self) -> Result<(), Error> {
        self.owner.close();
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| Error("native worker panicked: expected joined shutdown".into()))?;
        }
        Ok(())
    }
    fn worker_lost(&mut self) -> Result<Option<Result<NativeCompletion, Error>>, Error> {
        self.pending = None;
        self.owner.close();
        self.worker.take();
        Err(Error(
            "native control worker disconnected: expected a completion; owner admission stopped"
                .into(),
        ))
    }
}

fn install_peer_binding<W: DispatchWakeup + 'static>(
    queued: &QueuedCaller<RuntimeSignal<W>>,
    routes: &Arc<PeerRoutes>,
    requests: &Arc<Sender<NativeRequest>>,
    turn_limit: Duration,
) -> Result<HostCallbackBinding, Error> {
    HostCallbackBinding::install(Arc::new(PeerCaller {
        queued: queued.clone(),
        routes: Arc::clone(routes),
        requests: Arc::downgrade(requests),
        turn_limit,
    }))
}

fn runtime_signal<W>(external: W) -> (RuntimeSignal<W>, Receiver<()>) {
    let (signal, awake) = mpsc::channel();
    (
        RuntimeSignal {
            signal,
            external: Arc::new(external),
        },
        awake,
    )
}
