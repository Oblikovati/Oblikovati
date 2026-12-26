// SPDX-License-Identifier: GPL-2.0-only
//! Trusted native add-in admission; C prototypes come from the standalone API.
use oblikovati_api::Error;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[allow(unsafe_code)]
mod linux;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use linux::{
    AddInState, AddInTransport, HostBufferCounts, HostCallbackBinding, LoadedAddIn,
    NativeAddInRegistry, NativeAddInRuntime, NativeCatalogCaller, NativeCompletion, open_addin,
    probe_library,
};
mod automation_wire;
pub use automation_wire::{automation_payload, encode_automation_reply};
mod compatibility;
pub use compatibility::check_api_version;
/// Copied identity and capability evidence, not an activated library or compatibility promise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddInProbe {
    pub id: String,
    pub manifest: String,
    pub major: i32,
    pub minor: i32,
    pub has_automation: bool,
}

#[cfg(all(target_os = "linux", feature = "test-support"))]
#[doc(hidden)]
#[allow(dead_code)]
pub mod test_workflow_compiler;
