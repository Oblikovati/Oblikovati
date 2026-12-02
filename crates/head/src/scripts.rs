// SPDX-License-Identifier: GPL-2.0-only
use crate::{HeadWork, HeadWorkStatus};
use oblikovati_api::client::Caller;
use oblikovati_script::{IsolatedLuaEngine, ScriptLimits, console::ScriptConsoleController};
use std::time::Duration;
/// Borrow the canonical model caller only on its document owner.
pub trait ScriptDocumentOwner: HeadWork {
    type Host<'a>: Caller
    where
        Self: 'a;
    /// Borrow a caller for one script poll; example: `let host = owner.script_host();`.
    fn script_host(&mut self) -> Self::Host<'_>;
}
/// Desktop script execution and document dispatch share the same frame owner.
pub struct DesktopScripts<D> {
    owner: D,
    console: ScriptConsoleController,
}
impl<D: ScriptDocumentOwner> DesktopScripts<D> {
    /// Inject the owner and trusted child entry; example: `DesktopScripts::new(owner, engine, ScriptLimits::gui())`.
    pub fn new(owner: D, engine: IsolatedLuaEngine, limits: ScriptLimits) -> Self {
        Self::with_methods(
            owner,
            engine,
            limits,
            oblikovati_automation::file_host_methods(),
        )
    }
    /// Inject the configured host inventory; example: `DesktopScripts::with_methods(owner, engine, limits, methods)`.
    pub fn with_methods(
        owner: D,
        engine: IsolatedLuaEngine,
        limits: ScriptLimits,
        methods: Vec<String>,
    ) -> Self {
        Self {
            owner,
            console: ScriptConsoleController::new(engine, limits, methods),
        }
    }
    /// Borrow native console controls; example: `desktop.console_mut().run(source)?`.
    pub fn console_mut(&mut self) -> &mut ScriptConsoleController {
        &mut self.console
    }
    /// Read immutable console state; example: `desktop.console().snapshot()` for a panel.
    pub fn console(&self) -> &ScriptConsoleController {
        &self.console
    }
    /// Read document ownership after a script; example: `desktop.document_owner()` for scene publication.
    pub fn document_owner(&self) -> &D {
        &self.owner
    }
    /// Borrow document ownership for UI commands; example: `desktop.document_owner_mut().script_host()`.
    pub fn document_owner_mut(&mut self) -> &mut D {
        &mut self.owner
    }
    /// Retire the child before returning model ownership; example: `desktop.into_document_owner()` after a failed window run.
    pub fn into_document_owner(mut self) -> D {
        self.console.shutdown();
        self.owner
    }
    fn poll_console(&mut self, activity: &mut HeadWorkStatus) {
        let host = self.owner.script_host();
        let console = self.console.poll_activity(&host);
        activity.changed |= console.changed;
        if console.active {
            let interval = Duration::from_secs(1) / 60;
            activity.wake_after = Some(
                activity
                    .wake_after
                    .map_or(interval, |owner_wait| owner_wait.min(interval)),
            );
        }
    }
}
impl<D: ScriptDocumentOwner> HeadWork for DesktopScripts<D> {
    fn startup_ready(&self) -> bool {
        self.owner.startup_ready()
    }
    crate::work_forwarding_core::forward_owner_core_work!(owner);
    crate::work_forwarding::forward_owner_view_work!(owner);
    fn take_command_notice(&mut self) -> Option<crate::DesktopCommandNotice> {
        self.owner.take_command_notice()
    }

    fn poll(&mut self, budget: usize) -> Result<HeadWorkStatus, String> {
        let native_budget = owner_batch_budget(budget, self.console.is_active())?;
        let mut activity = self.owner.poll(native_budget)?;
        self.poll_console(&mut activity);
        Ok(activity)
    }

    fn poll_window(
        &mut self,
        budget: usize,
        window: &mut dyn crate::HeadWindow,
    ) -> Result<HeadWorkStatus, String> {
        let native_budget = owner_batch_budget(budget, self.console.is_active())?;
        let mut activity = self.owner.poll_window(native_budget, window)?;
        self.poll_console(&mut activity);
        Ok(activity)
    }

    fn close_allowed(&mut self) -> Result<bool, String> {
        if self.console.is_active() {
            return Ok(false);
        }
        self.owner.close_allowed()
    }
    fn finish(&mut self) -> Result<(), String> {
        self.console.shutdown();
        self.owner.finish()
    }
}

impl<D: ScriptDocumentOwner> ScriptDocumentOwner for DesktopScripts<D> {
    type Host<'a>
        = D::Host<'a>
    where
        Self: 'a;
    fn script_host(&mut self) -> Self::Host<'_> {
        self.owner.script_host()
    }
}
fn owner_batch_budget(budget: usize, active: bool) -> Result<usize, String> {
    let reserved = usize::from(active);
    budget.checked_sub(reserved).filter(|remaining| *remaining > 0)
        .ok_or_else(|| format!("desktop frame budget {budget}, script active={active}: expected capacity for owner work and one active script event"))
}
impl<D: ScriptDocumentOwner> crate::HeadSketchWork for DesktopScripts<D> {
    crate::work_sketch_forwarding::forward_owner_sketch_work!(owner);
}
#[cfg(test)]
mod tests;
