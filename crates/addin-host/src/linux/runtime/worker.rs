// SPDX-License-Identifier: GPL-2.0-only
use super::{peers::PeerRoutes, *};
use oblikovati_api::{contract::AddInRegistry, types::AddInLoadBehavior};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU8, Ordering},
};
#[derive(Debug)]
pub(super) enum NativeAction {
    Load(PathBuf),
    Activate(String),
    Deactivate(String),
    Policy(String, AddInLoadBehavior),
    Notify(String, Vec<u8>),
    Automation(String, String, Vec<u8>),
    Shutdown,
}
impl NativeAction {
    /// The add-in whose export this control runs.
    fn target(&self) -> Option<&str> {
        match self {
            Self::Activate(id) | Self::Deactivate(id) => Some(id),
            Self::Notify(id, _) | Self::Automation(id, _, _) => Some(id),
            Self::Load(_) | Self::Policy(_, _) | Self::Shutdown => None,
        }
    }
}
const WAITING: u8 = 0;
const STARTED: u8 = 1;
const ABANDONED: u8 = 2;
/// Decides one time if a request starts or if its caller stops to wait for it.
#[derive(Default)]
pub(super) struct Turn(AtomicU8);
impl Turn {
    fn leave_waiting(&self, next: u8) -> bool {
        self.0
            .compare_exchange(WAITING, next, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
    fn start(&self) -> bool {
        self.leave_waiting(STARTED)
    }
    pub(super) fn abandon(&self) -> bool {
        self.leave_waiting(ABANDONED)
    }
}
pub(super) struct NativeRequest {
    pub action: NativeAction,
    pub completed: Sender<NativeReply>,
    pub turn: Arc<Turn>,
}
impl NativeRequest {
    pub(super) fn new(action: NativeAction) -> (Self, Receiver<NativeReply>) {
        let (completed, reply) = mpsc::channel();
        let turn = Arc::default();
        let request = Self {
            action,
            completed,
            turn,
        };
        (request, reply)
    }
}
pub(super) struct NativeReply {
    pub outcome: Result<NativeCompletion, Error>,
    pub catalog: Vec<AddInInfo>,
    pub states: Vec<(String, AddInState)>,
    pub counts: HostBufferCounts,
    /// The graphics of the add-in that this control stopped.
    pub left: AddInLeavings,
}
pub(super) fn run<W: DispatchWakeup>(
    incoming: Receiver<NativeRequest>,
    wakeup: RuntimeSignal<W>,
    binding: HostCallbackBinding,
    (routes, desktop): (&PeerRoutes, &impl Caller),
) {
    routes.adopt_worker();
    let mut registry = NativeAddInRegistry::new(binding);
    for request in incoming {
        if request.turn.start() && handle_request(&mut registry, routes, desktop, &wakeup, request)
        {
            break;
        }
    }
}

fn handle_request<W: DispatchWakeup>(
    registry: &mut NativeAddInRegistry,
    routes: &PeerRoutes,
    desktop: &impl Caller,
    wakeup: &RuntimeSignal<W>,
    request: NativeRequest,
) -> bool {
    let stopped = match &request.action {
        NativeAction::Deactivate(id) => Some(id.clone()),
        _ => None,
    };
    let outcome = apply_routed(registry, routes, request.action);
    let left = stopped.map(|id| routes.surfaces.remove(&id, desktop));
    let finished = outcome == Ok(NativeCompletion::Shutdown);
    let _ = request
        .completed
        .send(checkpoint(registry, outcome, left.unwrap_or_default()));
    let _ = wakeup.wake();
    finished
}
fn checkpoint(
    registry: &NativeAddInRegistry,
    outcome: Result<NativeCompletion, Error>,
    left: AddInLeavings,
) -> NativeReply {
    let (catalog, states) = snapshot_registry(registry);
    NativeReply {
        outcome,
        catalog,
        states,
        counts: registry.buffer_counts(),
        left,
    }
}

fn snapshot_registry(
    registry: &NativeAddInRegistry,
) -> (Vec<AddInInfo>, Vec<(String, AddInState)>) {
    let ids = registry.registered().unwrap_or_default();
    let catalog = ids
        .iter()
        .map(|id| registry.describe(id).expect("registered identity"))
        .collect();
    let states = ids
        .into_iter()
        .map(|id| {
            let state = registry.lifecycle_state(&id).expect("registered lifecycle");
            (id, state)
        })
        .collect();
    (catalog, states)
}
/// Keep the routes equal to the state of the registry around one control.
fn apply_routed(
    registry: &mut NativeAddInRegistry,
    routes: &PeerRoutes,
    action: NativeAction,
) -> Result<NativeCompletion, Error> {
    match &action {
        NativeAction::Deactivate(id) => routes.withdraw(id),
        NativeAction::Shutdown => routes.withdraw_all(),
        _ => {}
    }
    let running = action.target().map(|id| routes.run(id));
    let outcome = apply(registry, action);
    drop(running);
    routes.publish(registry.automation_exports());
    outcome
}
fn apply(
    registry: &mut NativeAddInRegistry,
    action: NativeAction,
) -> Result<NativeCompletion, Error> {
    use NativeAction::*;
    // SAFETY: runtime admission trusts each library's ABI and fixed worker affinity; callbacks stay owned.
    unsafe {
        match action {
            Load(path) => registry.load(&path).map(NativeCompletion::Loaded),
            Activate(id) => registry.activate(&id).map(finished),
            Deactivate(id) => registry.deactivate(&id).map(finished),
            Policy(id, policy) => registry.set_load_behavior(&id, policy).map(finished),
            Notify(id, bytes) => registry.notify(&id, &bytes).map(finished),
            Automation(id, method, bytes) => registry
                .call_automation(&id, &method, &bytes)
                .map(NativeCompletion::Automation),
            Shutdown => stop(registry),
        }
    }
}
fn finished(_: ()) -> NativeCompletion {
    NativeCompletion::Finished
}
unsafe fn stop(registry: &mut NativeAddInRegistry) -> Result<NativeCompletion, Error> {
    // SAFETY: same worker, joined add-in contract, and caller's owner loop still drains callbacks.
    unsafe { registry.shutdown() }
        .map(|()| NativeCompletion::Shutdown)
        .map_err(|failures| {
            Error(format!(
                "native shutdown: expected all cleanups to succeed; {}",
                failures
                    .into_iter()
                    .map(|error| error.0)
                    .collect::<Vec<_>>()
                    .join("; ")
            ))
        })
}
