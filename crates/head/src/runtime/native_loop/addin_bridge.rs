// SPDX-License-Identifier: GPL-2.0-only
//! Native C ABI add-ins on [`DesktopRuntime`]: startup, call draining, events, and shutdown (#4378).
//!
//! The window loop always owns one bridge. An add-in thus gets the same methods as a client of
//! `--automation-listen`, and its state stays in the one live workspace.

mod calls;
mod controls;
mod program_controls;
mod startup;
#[cfg(test)]
mod tests;

pub(super) use calls::{WindowSurface, with_settled_capture};

use self::{
    calls::{AddInCatalog, PickParts, SurfaceCaller},
    controls::{AddInControl, ClientControls, ControlAnswer},
    program_controls::{BorrowedRuntime, Completed},
    startup::StartupQueue,
};
use crate::addin_discovery::{NativeAddInDirectoryReader, addin_directory, discover_addins};
use crate::runtime::DesktopRuntime;
use oblikovati_addin_host::NativeAddInRuntime;
use oblikovati_api::{
    Error,
    client::Caller,
    contract::AddInRegistry,
    wire::{AddInsChangedEvent, BeginPickArgs, ViewportPickedEvent},
    wire::{
        METHOD_ADD_INS_GET, METHOD_ADD_INS_LIST, METHOD_INTERACTION_BEGIN_PICK, METHOD_SCRIPT_RUN,
    },
};
use oblikovati_viewport::ViewportWake;
use oblikovati_workspace::{DispatchWakeup, DocumentFiles};
use serde::Serialize;
use std::{collections::VecDeque, fmt::Debug, path::PathBuf, time::Duration};

const QUEUE_CAPACITY: usize = 64;
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
const CALLS_PER_FRAME: usize = 32;

/// Wake the native window when an add-in queues a call.
pub(in crate::runtime) struct WindowWake(pub ViewportWake);

impl DispatchWakeup for WindowWake {
    fn wake(&self) -> Result<(), String> {
        self.0.wake()
    }
}

/// The add-ins of one desktop window.
pub(in crate::runtime) struct NativeAddInBridge<W: DispatchWakeup + 'static> {
    runtime: NativeAddInRuntime<W>,
    startup: StartupQueue,
    /// The pick that an add-in started. The user answers one pick at a time.
    pick: Option<String>,
    /// Events that wait for the add-in thread: the add-in ID and the JSON payload.
    events: VecDeque<(String, Vec<u8>)>,
    /// The add-ins that started or stopped; the other clients must hear it too (#4440).
    changes: Vec<AddInsChangedEvent>,
    controls: ClientControls,
    /// The end of a control that a program of a client had to wait for.
    earlier: Option<Completed>,
}

impl<W: DispatchWakeup + 'static> NativeAddInBridge<W> {
    /// Start the add-ins of `OBK_ADDINS_DIR`, or of `addins/` beside the executable.
    pub(in crate::runtime) fn start_from_environment(wake: W) -> Result<Self, String> {
        let selected = std::env::var_os("OBK_ADDINS_DIR");
        let directory = addin_directory(selected.as_deref(), std::env::current_exe());
        let found = discover_addins(&NativeAddInDirectoryReader, &directory);
        let mut bridge = Self::new(found.as_ref().cloned().unwrap_or_default(), wake)?;
        if let Err(cause) = found {
            bridge.startup.report(cause);
        }
        Ok(bridge)
    }

    /// Queue `libraries` for startup in their order.
    pub(in crate::runtime) fn new(libraries: Vec<PathBuf>, wake: W) -> Result<Self, String> {
        let runtime = NativeAddInRuntime::new(QUEUE_CAPACITY, CALL_TIMEOUT, wake)
            .map_err(|cause| cause.to_string())?;
        Ok(Self {
            runtime,
            startup: StartupQueue::new(libraries),
            pick: None,
            events: VecDeque::new(),
            changes: Vec::new(),
            controls: ClientControls::default(),
            earlier: None,
        })
    }

    /// True until each library is active or refused.
    pub(in crate::runtime) fn starting(&self) -> bool {
        !self.startup.ready()
    }

    /// Serve the queued add-in calls of one frame and continue the startup.
    /// The result is the pick events that belong to other clients.
    pub(in crate::runtime) fn poll<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
        surface: &mut dyn WindowSurface<F>,
    ) -> Result<Vec<ViewportPickedEvent>, String> {
        let caller = SurfaceCaller::new(desktop, surface, self.pick.take(), self.catalog());
        let outcome = self.runtime.poll(CALLS_PER_FRAME, &caller);
        let others = self.keep_own_events(caller.into_parts());
        self.sync_workspace_events(desktop);
        let completed = outcome.map_err(|cause| cause.to_string())?;
        for item in self.earlier.take().into_iter().chain(completed) {
            self.accept(item)?;
        }
        self.tell_changes();
        self.start_next_control()?;
        if let Some(problems) = self.startup.take_problems() {
            desktop.report_addin_problems(&problems);
        }
        Ok(others)
    }

    fn sync_workspace_events<F: DocumentFiles>(&mut self, desktop: &mut DesktopRuntime<F>) {
        for event in desktop.workspace_mut().take_addin_events() {
            self.queue_event(&event);
        }
        let left = self.runtime.take_leavings();
        desktop.workspace_mut().forget_addin_leavings(&left);
    }

    /// Queue the events of an add-in pick for the add-ins and return all other events.
    pub(in crate::runtime) fn route(
        &mut self,
        events: Vec<ViewportPickedEvent>,
    ) -> Vec<ViewportPickedEvent> {
        let (own, others) = split_by_pick(&mut self.pick, events);
        own.iter().for_each(|event| self.queue_event(event));
        others
    }

    /// Forget the add-in pick, because a different client started a pick with success.
    pub(in crate::runtime) fn note_other_client_call(&mut self, method: &str) {
        if method == METHOD_INTERACTION_BEGIN_PICK {
            self.pick = None;
        }
    }

    /// Answer `addIns.list` and `addIns.get` for a client that is not an add-in.
    pub(in crate::runtime) fn catalog_reply(
        &self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        matches!(method, METHOD_ADD_INS_LIST | METHOD_ADD_INS_GET)
            .then(|| self.catalog().call(method, request))
    }

    /// Queue an add-in control of a client that is not an add-in. The result is the number of the
    /// answer, or `None` when `method` does not control an add-in.
    pub(in crate::runtime) fn queue_control(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<u64, Error>> {
        let control = AddInControl::decode(method, request)?;
        Some(control.map(|control| self.controls.queue(control)))
    }

    /// The answers of the controls that are complete.
    pub(in crate::runtime) fn take_control_answers(&mut self) -> Vec<ControlAnswer> {
        self.controls.take_answers()
    }

    fn catalog(&self) -> AddInCatalog {
        self.runtime.catalog_caller(NoModel)
    }

    /// Run the program of a client that is not an add-in, with captures that show each change.
    /// The result has the pick events that belong to other clients.
    pub(in crate::runtime) fn run_client_program<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
        surface: &mut dyn WindowSurface<F>,
        request: &[u8],
    ) -> (Result<Vec<u8>, Error>, Vec<ViewportPickedEvent>) {
        let catalog = self.catalog();
        let pick = self.pick.take();
        let runtime = BorrowedRuntime::new(&mut self.runtime);
        let caller = SurfaceCaller::new(desktop, surface, pick, catalog).with_controls(&runtime);
        let reply = caller.call(METHOD_SCRIPT_RUN, request);
        let parts = caller.into_parts();
        self.earlier = runtime.into_earlier().or(self.earlier.take());
        (reply, self.keep_own_events(parts))
    }

    /// Queue the events of the add-ins and return the events of the other clients.
    fn keep_own_events(&mut self, (pick, own, others): PickParts) -> Vec<ViewportPickedEvent> {
        self.pick = pick;
        own.iter().for_each(|event| self.queue_event(event));
        others
    }

    /// Stop all add-ins while the desktop still answers their last calls.
    pub(in crate::runtime) fn finish<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
        surface: &mut dyn WindowSurface<F>,
    ) -> Result<(), String> {
        let caller = SurfaceCaller::new(desktop, surface, None, self.catalog());
        if self.runtime.control_pending()
            && let Err(cause) = self.runtime.wait(&caller)
        {
            // The library that failed here must not prevent the shutdown of the others.
            eprintln!("oblikovati: add-in control before shutdown: {cause}");
        }
        // SAFETY: the wait below serves the add-in calls until each cleanup is complete.
        unsafe { self.runtime.start_shutdown() }.map_err(|cause| cause.to_string())?;
        self.runtime
            .wait(&caller)
            .map_err(|cause| cause.to_string())?;
        self.ensure_buffers_drained()
    }

    fn ensure_buffers_drained(&self) -> Result<(), String> {
        match self.runtime.last_buffer_counts().outstanding {
            0 => Ok(()),
            count => Err(format!(
                "native host buffers {count}: expected zero outstanding replies after shutdown"
            )),
        }
    }

    fn accept(&mut self, completed: Completed) -> Result<(), String> {
        match self.controls.complete(completed) {
            Some(completed) => self.startup.complete(&mut self.runtime, completed),
            None => Ok(()),
        }
    }

    /// Tell each active add-in which add-ins started or stopped.
    fn tell_changes(&mut self) {
        for change in self.runtime.take_changes() {
            if !change.activated {
                // A library that stopped cannot take the events that still wait for it.
                self.events.retain(|(id, _)| *id != change.id);
            }
            self.queue_event(&change);
            self.changes.push(change);
        }
    }

    /// The add-ins that started or stopped since the last call, for the clients that are not
    /// add-ins.
    pub(in crate::runtime) fn take_changes(&mut self) -> Vec<AddInsChangedEvent> {
        std::mem::take(&mut self.changes)
    }

    fn start_next_control(&mut self) -> Result<(), String> {
        if self.runtime.control_pending() {
            return Ok(());
        }
        if !self.startup.ready() {
            return self.startup.load_next(&mut self.runtime);
        }
        let Some((id, payload)) = self.events.pop_front() else {
            // An event is older than a control that waits, thus the events are first.
            self.controls.start_next(&mut self.runtime);
            return Ok(());
        };
        // SAFETY: startup admitted this active library, and one worker keeps the event order.
        unsafe { self.runtime.start_notify(&id, &payload) }.map_err(|cause| cause.to_string())
    }

    /// The ABI does not name the add-in that made a call, thus each active add-in gets the event.
    /// The pick ID, the command ID, or the window ID tells an add-in if the event is its own.
    fn queue_event(&mut self, event: &(impl Serialize + Debug)) {
        let payload = match serde_json::to_vec(event) {
            Ok(payload) => payload,
            Err(cause) => return self.startup.report(format!("event {event:?}: {cause}")),
        };
        for id in self.runtime.registered().unwrap_or_default() {
            if self.runtime.is_active(id.clone()) {
                self.events.push_back((id, payload.clone()));
            }
        }
    }
}

/// Separate the events of `pick` from all others; a cancelled event ends `pick`.
fn split_by_pick(
    pick: &mut Option<String>,
    events: Vec<ViewportPickedEvent>,
) -> (Vec<ViewportPickedEvent>, Vec<ViewportPickedEvent>) {
    let mine = |event: &ViewportPickedEvent| pick.as_ref() == Some(&event.pick_id);
    let (own, others): (Vec<_>, Vec<_>) = events.into_iter().partition(mine);
    if own.iter().any(|event| event.cancelled) {
        *pick = None;
    }
    (own, others)
}

/// The pick ID of an accepted `interaction.beginPick` request.
fn started_pick(method: &str, request: &[u8]) -> Option<String> {
    if method != METHOD_INTERACTION_BEGIN_PICK {
        return None;
    }
    let args: BeginPickArgs = serde_json::from_slice(request).ok()?;
    Some(args.pick_id)
}

/// The catalog answers before the model, so this caller only guards against a wrong method.
#[derive(Default)]
pub(super) struct NoModel;

impl Caller for NoModel {
    fn call(&self, method: &str, _: &[u8]) -> Result<Vec<u8>, Error> {
        Err(Error(format!(
            "add-in catalog {method:?}: expected {METHOD_ADD_INS_LIST} or {METHOD_ADD_INS_GET}"
        )))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show add-in problems in the status bar. The error stream keeps them after the next status.
    fn report_addin_problems(&mut self, problems: &str) {
        eprintln!("oblikovati: {problems}");
        self.status_message = problems.to_owned();
        self.workspace.set_status_text(problems);
    }
}
