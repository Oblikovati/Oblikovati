// SPDX-License-Identifier: GPL-2.0-only
//! `NativeAddInRuntime` lifecycle & shutdown verification against `WorkspaceHost` (T09 #4272).

use crate::isolation;
use oblikovati_addin_host::{NativeAddInRuntime, NativeCompletion};
use oblikovati_api::client::Caller;
use oblikovati_workspace::{WorkspaceHost, dispatch::DispatchWakeup};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

#[derive(Clone)]
struct NativeWakeCount(Arc<AtomicUsize>);
impl DispatchWakeup for NativeWakeCount {
    fn wake(&self) -> Result<(), String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn native_addin_runtime_starts_queries_and_shuts_down_cleanly_on_workspace_host() {
    if isolation::case(
        "OBK_RUNTIME_CASE",
        "native_runtime::native_addin_runtime_starts_queries_and_shuts_down_cleanly_on_workspace_host",
    ) {
        return;
    }
    let wakes = NativeWakeCount(Arc::new(AtomicUsize::new(0)));
    let mut runtime = NativeAddInRuntime::new(8, Duration::from_secs(5), wakes.clone()).unwrap();
    let host = WorkspaceHost::default();
    let catalog = runtime.catalog_caller(&host);
    assert!(catalog.call("addins.list", b"{}").is_ok());
    unsafe { runtime.start_shutdown() }.unwrap();
    assert_eq!(runtime.wait(&host).unwrap(), NativeCompletion::Shutdown);
    assert_eq!(runtime.last_buffer_counts().outstanding, 0);
}
