// SPDX-License-Identifier: GPL-2.0-only
//! Load and activate one library at a time. A library that fails does not stop the others.

use oblikovati_addin_host::{NativeAddInRuntime, NativeCompletion};
use oblikovati_api::{Error, contract::AddInRegistry, types::LOAD_ON_STARTUP};
use oblikovati_workspace::DispatchWakeup;
use std::{collections::VecDeque, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Loading,
    Activating,
    Ready,
}

pub(super) struct StartupQueue {
    remaining: VecDeque<PathBuf>,
    current: PathBuf,
    phase: Phase,
    problems: Vec<String>,
}

impl StartupQueue {
    pub(super) fn new(libraries: Vec<PathBuf>) -> Self {
        let phase = match libraries.is_empty() {
            true => Phase::Ready,
            false => Phase::Waiting,
        };
        Self {
            remaining: libraries.into(),
            current: PathBuf::new(),
            phase,
            problems: Vec::new(),
        }
    }

    pub(super) fn ready(&self) -> bool {
        self.phase == Phase::Ready
    }

    pub(super) fn report(&mut self, problem: String) {
        self.problems.push(problem);
    }

    /// All problems in one text after the startup, so that a later one does not hide the first.
    pub(super) fn take_problems(&mut self) -> Option<String> {
        if !self.ready() || self.problems.is_empty() {
            return None;
        }
        Some(std::mem::take(&mut self.problems).join("; "))
    }

    pub(super) fn load_next<W: DispatchWakeup + 'static>(
        &mut self,
        runtime: &mut NativeAddInRuntime<W>,
    ) -> Result<(), String> {
        let Some(path) = self.remaining.pop_front() else {
            self.phase = Phase::Ready;
            return Ok(());
        };
        self.current = path;
        self.phase = Phase::Loading;
        // SAFETY: the user selected this add-in directory, so its libraries are trusted.
        unsafe { runtime.start_load(&self.current) }.map_err(|cause| cause.to_string())
    }

    /// Record one completed control; a loaded startup add-in is activated immediately.
    pub(super) fn complete<W: DispatchWakeup + 'static>(
        &mut self,
        runtime: &mut NativeAddInRuntime<W>,
        completed: Result<NativeCompletion, Error>,
    ) -> Result<(), String> {
        match (self.phase, completed) {
            (_, Err(cause)) => self.refuse(&cause),
            (Phase::Loading, Ok(NativeCompletion::Loaded(id))) => {
                return self.on_addin_loaded(runtime, id);
            }
            (Phase::Activating, Ok(NativeCompletion::Finished)) => self.phase = Phase::Waiting,
            // The only control after the startup is the delivery of an event.
            (Phase::Ready, Ok(NativeCompletion::Finished)) => {}
            (phase, Ok(completion)) => {
                return Err(format!(
                    "add-in startup {phase:?}, {completion:?}: expected load, activation, or event"
                ));
            }
        }
        Ok(())
    }

    fn on_addin_loaded<W: DispatchWakeup + 'static>(
        &mut self,
        runtime: &mut NativeAddInRuntime<W>,
        id: String,
    ) -> Result<(), String> {
        if runtime.load_behavior(id.clone()) == LOAD_ON_STARTUP {
            self.phase = Phase::Activating;
            // SAFETY: the library passed the ABI checks of the load.
            return unsafe { runtime.start_activate(&id) }.map_err(|cause| cause.to_string());
        }
        self.phase = Phase::Waiting;
        Ok(())
    }

    fn refuse(&mut self, cause: &Error) {
        if self.ready() {
            return self.report(format!("Add-in event: {cause}"));
        }
        self.report(format!("Add-in {:?}: {cause}", self.current));
        self.phase = Phase::Waiting;
    }
}
