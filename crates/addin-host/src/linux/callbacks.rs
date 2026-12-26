// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::client::Caller;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
mod buffers;
mod doors;
mod entry;
pub use buffers::HostBufferCounts;
/// The host side of the add-in calls. Each [`Caller`] is one that does not use the add-in ID.
/// Example: `HostCallbackBinding::install(Arc::new(queued_caller))?;`.
pub trait AddInTransport: Send + Sync {
    /// Answer a call. `addin` is the ID of the add-in that made it, on each of its threads.
    fn call_from(
        &self,
        addin: Option<&str>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error>;
}
impl<C: Caller + Send + Sync> AddInTransport for C {
    fn call_from(&self, _: Option<&str>, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        self.call(method, request)
    }
}
struct CallbackEndpoint {
    transport: Arc<dyn AddInTransport>,
    active: AtomicUsize,
}
struct CallbackSlot {
    endpoint: Option<Arc<CallbackEndpoint>>,
    used: bool,
    /// The add-in of each door. A library can keep its door for ever, thus an ID never moves.
    addins: Vec<String>,
}
// The context-free C ABI needs one endpoint. It contains transport only, never model state.
static CALLBACK_SLOT: Mutex<CallbackSlot> = Mutex::new(CallbackSlot {
    endpoint: None,
    used: false,
    addins: Vec::new(),
});
/// One process-lifetime callback identity; retirement can never retarget stale native function pointers.
pub struct HostCallbackBinding {
    endpoint: Arc<CallbackEndpoint>,
}
impl HostCallbackBinding {
    /// Attach the queued transport before activation; its model remains on the drain owner.
    /// Example: `HostCallbackBinding::install(Arc::new(queued_caller))?;`.
    pub fn install(transport: Arc<dyn AddInTransport>) -> Result<Self, Error> {
        let mut slot = CALLBACK_SLOT.lock().map_err(|_| poisoned())?;
        if slot.used {
            return Err(Error(
                "callback identity already used: expected the first host binding in this process"
                    .into(),
            ));
        }
        let endpoint = Arc::new(CallbackEndpoint {
            transport,
            active: AtomicUsize::new(0),
        });
        slot.used = true;
        slot.endpoint = Some(Arc::clone(&endpoint));
        Ok(Self { endpoint })
    }
    /// Obtain exact API function pointers; example: `let (call, free) = binding.callbacks();`.
    /// Native callers must supply valid readable inputs/writable outputs and free each live returned buffer once.
    pub fn callbacks(&self) -> (ffi::ObkHostCall, ffi::ObkHostFree) {
        (entry::host_call, buffers::host_free)
    }
    /// The function pointers of one add-in. The C ABI has no caller argument, thus the pointer
    /// itself tells the host which add-in calls, on each thread of the add-in.
    /// Example: `let (call, free) = binding.callbacks_for("org.example.fea")?;`.
    pub fn callbacks_for(&self, id: &str) -> Result<(ffi::ObkHostCall, ffi::ObkHostFree), Error> {
        let mut slot = CALLBACK_SLOT.lock().map_err(|_| poisoned())?;
        let known = slot.addins.iter().position(|addin| addin == id);
        let door = known.unwrap_or(slot.addins.len());
        let call = doors::DOORS.get(door).copied().ok_or_else(|| {
            Error(format!(
                "add-in {id:?} is number {}: expected at most {} different add-ins in one process",
                door + 1,
                doors::DOORS.len()
            ))
        })?;
        if known.is_none() {
            slot.addins.push(id.to_owned());
        }
        Ok((call, buffers::host_free))
    }
    /// Stop new admission after add-ins deactivate; already leased callbacks may finish.
    /// Example: `binding.close(); owner.close();`.
    pub fn close(&self) {
        retire_endpoint();
    }
    /// Inspect calls still using the retired endpoint; example: `binding.in_flight()` before joining workers.
    pub fn in_flight(&self) -> usize {
        self.endpoint.active.load(Ordering::Acquire)
    }
    /// Inspect owned response allocations and refused frees; example: `binding.buffer_counts()`.
    pub fn buffer_counts(&self) -> HostBufferCounts {
        buffers::counts()
    }
}
impl Drop for HostCallbackBinding {
    fn drop(&mut self) {
        self.close();
    }
}
struct CallbackLease {
    endpoint: Arc<CallbackEndpoint>,
    addin: Option<String>,
}
impl Drop for CallbackLease {
    fn drop(&mut self) {
        self.endpoint.active.fetch_sub(1, Ordering::AcqRel);
    }
}
fn poisoned() -> Error {
    Error("callback registry poisoned: expected a healthy registered transport".into())
}
/// Hold the endpoint for one call through `door`; the shared entry has no door.
fn lease_endpoint(door: Option<usize>) -> Result<CallbackLease, Error> {
    let slot = CALLBACK_SLOT.lock().map_err(|_| poisoned())?;
    let endpoint = slot.endpoint.as_ref().ok_or_else(|| {
        Error("host callbacks retired or not initialized: expected a live dispatch endpoint".into())
    })?;
    endpoint.active.fetch_add(1, Ordering::AcqRel);
    Ok(CallbackLease {
        endpoint: Arc::clone(endpoint),
        addin: door.and_then(|door| slot.addins.get(door).cloned()),
    })
}
fn retire_endpoint() {
    // Retirement is teardown, so it must stop admission even after registry poisoning.
    CALLBACK_SLOT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .endpoint = None;
}
