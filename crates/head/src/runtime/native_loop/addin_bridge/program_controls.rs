// SPDX-License-Identifier: GPL-2.0-only
//! The add-in controls of a client program (#4415).
//!
//! A program keeps the owner thread until its end, thus it cannot wait for a later frame. It drives
//! the native thread itself and answers the calls of the add-ins during the control.

use super::{
    NoModel,
    calls::{AddInCatalog, ProgramControls},
    controls::{AddInControl, encode, refuse_nested},
};
use oblikovati_addin_host::{NativeAddInRuntime, NativeCompletion};
use oblikovati_api::{Error, client::Caller, wire::METHOD_ADD_INS_CALL_AUTOMATION};
use oblikovati_workspace::{DispatchWakeup, GraphicsOwners};
use std::cell::{Cell, RefCell};

/// The outcome of one native control.
pub(super) type Completed = Result<NativeCompletion, Error>;

/// The native thread for the time of one program.
pub(super) struct BorrowedRuntime<'a, W: DispatchWakeup> {
    runtime: RefCell<&'a mut NativeAddInRuntime<W>>,
    /// The end of a control that started before the program; the bridge must still see it.
    earlier: Cell<Option<Completed>>,
}

impl<'a, W: DispatchWakeup> BorrowedRuntime<'a, W> {
    pub(super) fn new(runtime: &'a mut NativeAddInRuntime<W>) -> Self {
        Self {
            runtime: RefCell::new(runtime),
            earlier: Cell::new(None),
        }
    }

    pub(super) fn into_earlier(self) -> Option<Completed> {
        self.earlier.into_inner()
    }
}

/// A sized door to the desktop, as the native runtime expects it.
struct Desktop<'a>(&'a dyn Caller);

impl Caller for Desktop<'_> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        self.0.call(method, request)
    }
}

impl<W: DispatchWakeup + 'static> ProgramControls for BorrowedRuntime<'_, W> {
    fn run(&self, control: &AddInControl, desktop: &dyn Caller) -> Result<Vec<u8>, Error> {
        let desktop = Desktop(desktop);
        // The runtime stays borrowed while an add-in of an outer control calls the desktop.
        let mut runtime = self
            .runtime
            .try_borrow_mut()
            .map_err(|_| refuse_nested(METHOD_ADD_INS_CALL_AUTOMATION))?;
        if runtime.control_pending() {
            self.earlier.set(Some(runtime.wait(&desktop)));
        }
        control.start(&mut runtime)?;
        runtime.wait(&desktop).and_then(encode)
    }

    fn take_left_graphics(&self) -> GraphicsOwners<String> {
        let runtime = self.runtime.try_borrow_mut();
        runtime.map_or_else(
            |_| GraphicsOwners::default(),
            |mut one| one.take_left_graphics(),
        )
    }

    fn catalog(&self) -> Option<AddInCatalog> {
        let runtime = self.runtime.try_borrow().ok()?;
        Some(runtime.catalog_caller(NoModel))
    }
}
