// SPDX-License-Identifier: GPL-2.0-only
//! Add-in calls through the complete runtime dispatch, with captures of the live window.

use super::{
    NoModel,
    controls::{AddInControl, refuse_nested},
    split_by_pick, started_pick,
};
use crate::runtime::{DesktopRuntime, script_run, wire_server::dispatch_and_sync};
use oblikovati_addin_host::NativeCatalogCaller;
use oblikovati_api::{
    Error,
    client::Caller,
    wire::{
        METHOD_ADD_INS_GET, METHOD_ADD_INS_LIST, METHOD_SCRIPT_RUN, METHOD_VIEWPORT_CAPTURE,
        METHOD_VIEWPORT_CAPTURE_WINDOW, ViewportPickedEvent,
    },
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::{DocumentFiles, GraphicsOwners};
use std::cell::RefCell;

/// The active add-in pick, the events for the add-ins, and the events for other clients.
pub(super) type PickParts = (
    Option<String>,
    Vec<ViewportPickedEvent>,
    Vec<ViewportPickedEvent>,
);

/// The registered add-ins at the start of the calls.
pub(super) type AddInCatalog = NativeCatalogCaller<NoModel>;

/// The window that shows the desktop.
pub(in crate::runtime) trait WindowSurface<F: DocumentFiles> {
    /// Draw the current state, so that a capture does not show an older frame.
    fn settle(&mut self, desktop: &mut DesktopRuntime<F>) -> Result<(), String>;
    fn capture(&mut self) -> Result<ViewportCapture, String>;
}

/// Run one dispatch with a capture function that shows the current state.
pub(in crate::runtime) fn with_settled_capture<F: DocumentFiles, R>(
    desktop: &mut DesktopRuntime<F>,
    surface: &mut dyn WindowSurface<F>,
    method: &str,
    dispatch: impl FnOnce(
        &mut DesktopRuntime<F>,
        &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> R,
) -> R {
    let settled = match method {
        METHOD_VIEWPORT_CAPTURE | METHOD_VIEWPORT_CAPTURE_WINDOW => surface.settle(desktop),
        _ => Ok(()),
    };
    dispatch(desktop, &mut || {
        settled.clone().and_then(|()| surface.capture())
    })
}

struct CallState<'a, F: DocumentFiles> {
    desktop: &'a mut DesktopRuntime<F>,
    surface: &'a mut dyn WindowSurface<F>,
    pick: Option<String>,
    own: Vec<ViewportPickedEvent>,
    others: Vec<ViewportPickedEvent>,
}

/// The add-in controls of a program. Only the program of a client has them: while an add-in calls,
/// its own export can keep the native thread busy, and a control would wait for ever.
pub(super) trait ProgramControls {
    /// Run `control` to its end; `desktop` answers the calls of the add-ins during this time.
    fn run(&self, control: &AddInControl, desktop: &dyn Caller) -> Result<Vec<u8>, Error>;
    /// The graphics of the add-ins that stopped in the last control. A nested control leaves them
    /// to the outer one.
    fn take_left_graphics(&self) -> GraphicsOwners<String>;
    /// The registered add-ins after the last control.
    fn catalog(&self) -> Option<AddInCatalog>;
}

/// The borrowed desktop for the add-in calls of one frame, or for one program of a client.
pub(super) struct SurfaceCaller<'a, F: DocumentFiles> {
    state: RefCell<CallState<'a, F>>,
    catalog: AddInCatalog,
    controls: Option<&'a dyn ProgramControls>,
}

impl<'a, F: DocumentFiles> SurfaceCaller<'a, F> {
    pub(super) fn new(
        desktop: &'a mut DesktopRuntime<F>,
        surface: &'a mut dyn WindowSurface<F>,
        pick: Option<String>,
        catalog: AddInCatalog,
    ) -> Self {
        let state = RefCell::new(CallState {
            desktop,
            surface,
            pick,
            own: Vec::new(),
            others: Vec::new(),
        });
        Self {
            state,
            catalog,
            controls: None,
        }
    }

    /// Let a program control the add-ins.
    pub(super) fn with_controls(mut self, controls: &'a dyn ProgramControls) -> Self {
        self.controls = Some(controls);
        self
    }

    /// The active add-in pick, the events for the add-ins, and the events for other clients.
    pub(super) fn into_parts(self) -> PickParts {
        let state = self.state.into_inner();
        (state.pick, state.own, state.others)
    }
}

impl<F: DocumentFiles> Caller for SurfaceCaller<'_, F> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        match method {
            METHOD_SCRIPT_RUN => return self.run_program(request),
            METHOD_ADD_INS_LIST | METHOD_ADD_INS_GET => return self.describe(method, request),
            _ => {}
        }
        match (AddInControl::decode(method, request), self.controls) {
            (None, _) => self.call_desktop(method, request),
            (Some(control), Some(controls)) => self.control(controls, &control?),
            (Some(_), None) => Err(refuse_nested(method)),
        }
    }
}

impl<F: DocumentFiles> SurfaceCaller<'_, F> {
    /// The next call of the program must not find the graphics of an add-in that stopped.
    fn control(
        &self,
        controls: &dyn ProgramControls,
        control: &AddInControl,
    ) -> Result<Vec<u8>, Error> {
        let reply = controls.run(control, self);
        let left = controls.take_left_graphics();
        let mut state = self.state.borrow_mut();
        state.desktop.workspace_mut().forget_client_graphics(&left);
        reply
    }

    fn describe(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        match self.controls.and_then(ProgramControls::catalog) {
            Some(current) => current.call(method, request),
            None => self.catalog.call(method, request),
        }
    }

    /// The program calls this caller again, thus nothing stays borrowed while it runs.
    fn run_program(&self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let engine = self.state.borrow().desktop.script_engine.clone();
        script_run::run::<F>(&engine, request, self)
    }

    fn call_desktop(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut state = self.state.borrow_mut();
        let state = &mut *state;
        let reply =
            with_settled_capture(state.desktop, state.surface, method, |desktop, capture| {
                dispatch_and_sync(desktop, method, request, capture)
            });
        state.sort_events();
        if reply.is_ok()
            && let Some(pick) = started_pick(method, request)
        {
            state.pick = Some(pick);
        }
        reply
    }
}

impl<F: DocumentFiles> CallState<'_, F> {
    /// A call can end the active pick, thus sort its events before a new pick starts.
    fn sort_events(&mut self) {
        let events = self.desktop.take_viewport_pick_events();
        let (own, others) = split_by_pick(&mut self.pick, events);
        self.own.extend(own);
        self.others.extend(others);
    }
}
