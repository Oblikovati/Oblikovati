// SPDX-License-Identifier: GPL-2.0-only
//! Canonical C-ABI native add-in startup & frame-polling bridge backed directly by
//! `oblikovati_addin_host::NativeAddInRuntime` and `oblikovati_workspace::WorkspaceHost` (`#4308`).

use crate::{
    addin_discovery::{NativeAddInDirectoryReader, addin_directory, discover_addins},
    runtime::DesktopRuntime,
};
use oblikovati_addin_host::{NativeAddInRuntime, NativeCompletion};
use oblikovati_api::{contract::AddInRegistry, types::LOAD_ON_STARTUP};
use oblikovati_viewport::ViewportWake;
use oblikovati_workspace::{DispatchWakeup, DocumentFiles};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

const ADDIN_QUEUE_CAPACITY: usize = 32;
const ADDIN_CALL_TIMEOUT: Duration = Duration::from_secs(10);
const ADDIN_POLL_BUDGET: usize = 32;

#[derive(Clone)]
struct ViewportDispatchWake(ViewportWake);

impl DispatchWakeup for ViewportDispatchWake {
    fn wake(&self) -> Result<(), String> {
        self.0.wake()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StartupPhase {
    Loading,
    Activating,
    Ready,
}

/// Manages C-ABI add-in discovery, startup activation, per-frame callback draining, and shutdown.
pub(super) struct NativeAddInBridge {
    runtime: NativeAddInRuntime<ViewportDispatchWake>,
    remaining: VecDeque<PathBuf>,
    current: PathBuf,
    phase: StartupPhase,
    stopped: bool,
}

impl NativeAddInBridge {
    /// Discover startup libraries from `OBK_ADDINS_DIR` (or sibling `addins/`) and begin loading.
    pub(super) fn start_from_env(wake: ViewportWake) -> Result<Option<Self>, String> {
        let dir = addin_directory(
            std::env::var_os("OBK_ADDINS_DIR").as_deref(),
            std::env::current_exe(),
        );
        let paths = discover_addins(&NativeAddInDirectoryReader, &dir)?;
        if paths.is_empty() {
            return Ok(None);
        }
        Self::start_paths(paths, wake).map(Some)
    }

    pub(super) fn start_paths(paths: Vec<PathBuf>, wake: ViewportWake) -> Result<Self, String> {
        let runtime = NativeAddInRuntime::new(
            ADDIN_QUEUE_CAPACITY,
            ADDIN_CALL_TIMEOUT,
            ViewportDispatchWake(wake),
        )
        .map_err(|cause| cause.to_string())?;
        let mut bridge = Self {
            runtime,
            remaining: paths.into(),
            current: PathBuf::new(),
            phase: StartupPhase::Ready,
            stopped: false,
        };
        bridge.start_next()?;
        Ok(bridge)
    }

    /// Drain queued C-ABI add-in callbacks into `desktop` and advance startup load/activation.
    pub(super) fn poll<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
    ) -> Result<(), String> {
        if self.stopped {
            return Ok(());
        }
        let outcome = {
            let host = desktop.workspace_host();
            self.runtime.poll(ADDIN_POLL_BUDGET, &host)
        }
        .map_err(|cause| cause.to_string())?;
        let Some(completed) = outcome else {
            return Ok(());
        };
        self.on_completion(completed.map_err(|cause| cause.to_string()), desktop)
    }

    /// Finish any pending startup loads/activations and cleanly shut down all native add-ins.
    pub(super) fn finish<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
    ) -> Result<(), String> {
        if self.stopped {
            return Ok(());
        }
        while self.phase != StartupPhase::Ready {
            let completed = {
                let host = desktop.workspace_host();
                self.runtime.wait(&host)
            }
            .map_err(|cause| cause.to_string());
            self.on_completion(completed, desktop)?;
        }
        // SAFETY: all startup activations finished and we wait synchronously for shutdown drain.
        unsafe { self.runtime.start_shutdown() }.map_err(|cause| cause.to_string())?;
        let shutdown = {
            let host = desktop.workspace_host();
            self.runtime.wait(&host)
        };
        self.stopped = true;
        shutdown.map(|_| ()).map_err(|cause| cause.to_string())
    }

    fn start_next(&mut self) -> Result<(), String> {
        let Some(path) = self.remaining.pop_front() else {
            self.phase = StartupPhase::Ready;
            return Ok(());
        };
        self.current = path;
        self.phase = StartupPhase::Loading;
        // SAFETY: user-selected add-in directory is trusted per Oblikovati startup contract.
        unsafe { self.runtime.start_load(&self.current) }.map_err(|cause| cause.to_string())
    }

    fn on_completion<F: DocumentFiles>(
        &mut self,
        outcome: Result<NativeCompletion, String>,
        desktop: &mut DesktopRuntime<F>,
    ) -> Result<(), String> {
        let completion = match outcome {
            Ok(c) => c,
            Err(cause) => {
                desktop.set_status_message(format!("Add-in {:?} skipped: {cause}", self.current));
                return self.start_next();
            }
        };
        match (self.phase, completion) {
            (StartupPhase::Loading, NativeCompletion::Loaded(id)) => {
                if self.runtime.load_behavior(id.clone()) != LOAD_ON_STARTUP {
                    return self.start_next();
                }
                self.phase = StartupPhase::Activating;
                // SAFETY: loaded library passed ABI handshake and requests startup activation.
                unsafe { self.runtime.start_activate(&id) }.map_err(|cause| cause.to_string())
            }
            (StartupPhase::Activating, NativeCompletion::Finished) => self.start_next(),
            (_, NativeCompletion::Shutdown) => {
                self.stopped = true;
                Ok(())
            }
            (phase, other) => Err(format!(
                "native add-in startup {phase:?}, {other:?}: expected load then activation"
            )),
        }
    }
}
