// SPDX-License-Identifier: GPL-2.0-only
//! Add-in calls through the complete runtime dispatch, with captures of the live window.

use super::{split_by_pick, started_pick};
use crate::runtime::{DesktopRuntime, wire_server::dispatch_and_sync};
use oblikovati_api::{
    Error,
    client::Caller,
    wire::{METHOD_VIEWPORT_CAPTURE, METHOD_VIEWPORT_CAPTURE_WINDOW, ViewportPickedEvent},
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::DocumentFiles;
use std::cell::RefCell;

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

/// The borrowed desktop for the add-in calls of one frame.
pub(super) struct SurfaceCaller<'a, F: DocumentFiles>(RefCell<CallState<'a, F>>);

impl<'a, F: DocumentFiles> SurfaceCaller<'a, F> {
    pub(super) fn new(
        desktop: &'a mut DesktopRuntime<F>,
        surface: &'a mut dyn WindowSurface<F>,
        pick: Option<String>,
    ) -> Self {
        Self(RefCell::new(CallState {
            desktop,
            surface,
            pick,
            own: Vec::new(),
            others: Vec::new(),
        }))
    }

    /// The active add-in pick, the events for the add-ins, and the events for other clients.
    pub(super) fn into_parts(
        self,
    ) -> (
        Option<String>,
        Vec<ViewportPickedEvent>,
        Vec<ViewportPickedEvent>,
    ) {
        let state = self.0.into_inner();
        (state.pick, state.own, state.others)
    }
}

impl<F: DocumentFiles> Caller for SurfaceCaller<'_, F> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut state = self.0.borrow_mut();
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
