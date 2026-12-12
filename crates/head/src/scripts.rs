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
    /// Create a wrapped cylindrical sketch on a named face key (returns 0-based `sketchIndex`, plane label) (#4187).
    fn create_wrapped_cylinder_sketch(
        &mut self,
        _face_key: Vec<u8>,
        _seam_angle: f64,
    ) -> Result<Option<(i64, String)>, String> {
        Ok(None)
    }
    /// Execute a certified constraint-preserving 2D sketch drag or preview (#4171).
    fn certified_sketch_drag(
        &mut self,
        _sketch_index: i64,
        _entities: &[u64],
        _delta_user: [f64; 2],
        _commit: bool,
    ) -> Result<Option<()>, String> {
        Ok(None)
    }
    /// Commit a validated first-class M49 surfacing feature on the active part (#4258, #4259).
    fn add_surfacing_operation(
        &mut self,
        _requested_name: Option<String>,
        _def: oblikovati_model::feature::surfacing_feature::SurfacingFeatureDefinition,
    ) -> Result<Option<(u64, String, String)>, String> {
        Ok(None)
    }
}
struct ActiveRuleRun {
    document: u64,
    rule_id: u64,
    name: String,
}
/// Desktop script execution and document dispatch share the same frame owner.
pub struct DesktopScripts<D> {
    owner: D,
    console: ScriptConsoleController,
    active_rule: Option<ActiveRuleRun>,
}
impl<D: ScriptDocumentOwner> DesktopScripts<D> {
    /// Inject the owner and trusted child entry; example: `DesktopScripts::new(owner, engine, ScriptLimits::gui())`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = new(/* ... */);
    /// ```
    pub fn new(owner: D, engine: IsolatedLuaEngine, limits: ScriptLimits) -> Self {
        Self::with_methods(
            owner,
            engine,
            limits,
            oblikovati_automation::file_host_methods(),
        )
    }
    /// Inject the configured host inventory; example: `DesktopScripts::with_methods(owner, engine, limits, methods)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = with_methods(/* ... */);
    /// ```
    pub fn with_methods(
        owner: D,
        engine: IsolatedLuaEngine,
        limits: ScriptLimits,
        methods: Vec<String>,
    ) -> Self {
        Self {
            owner,
            console: ScriptConsoleController::new(engine, limits, methods),
            active_rule: None,
        }
    }
    /// Borrow native console controls; example: `desktop.console_mut().run(source)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.console_mut(/* ... */);
    /// ```
    pub fn console_mut(&mut self) -> &mut ScriptConsoleController {
        &mut self.console
    }
    /// Read immutable console state; example: `desktop.console().snapshot()` for a panel.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.console(/* ... */);
    /// ```
    pub fn console(&self) -> &ScriptConsoleController {
        &self.console
    }
    /// Read document ownership after a script; example: `desktop.document_owner()` for scene publication.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.document_owner(/* ... */);
    /// ```
    pub fn document_owner(&self) -> &D {
        &self.owner
    }
    /// Borrow document ownership for UI commands; example: `desktop.document_owner_mut().script_host()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.document_owner_mut(/* ... */);
    /// ```
    pub fn document_owner_mut(&mut self) -> &mut D {
        &mut self.owner
    }
    /// Retire the child before returning model ownership; example: `desktop.into_document_owner()` after a failed window run.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.into_document_owner(/* ... */);
    /// ```
    pub fn into_document_owner(mut self) -> D {
        self.console.shutdown();
        if self.active_rule.take().is_some() {
            self.owner.set_running_rule(None);
        }
        self.owner
    }
    fn start_rule_run(
        &mut self,
        document: u64,
        rule_id: u64,
        name: &str,
        source: &str,
    ) -> Result<bool, String> {
        let save = oblikovati_gui::GuiRuleAction::Save {
            document,
            rule_id,
            name: name.to_owned(),
            source: source.to_owned(),
        };
        if let Err(error) = self.owner.rule_action_from_gui(&save) {
            self.owner
                .record_rule_run_outcome(crate::owner_rules::failed_entry(
                    document, rule_id, name, error,
                ));
            return Ok(true);
        }
        self.console.clear_output();
        if let Err(error) = self.console.run(source) {
            self.owner
                .record_rule_run_outcome(crate::owner_rules::failed_entry(
                    document, rule_id, name, error,
                ));
            return Ok(true);
        }
        self.active_rule = Some(ActiveRuleRun {
            document,
            rule_id,
            name: name.to_owned(),
        });
        self.owner.set_running_rule(Some(rule_id));
        Ok(true)
    }
    fn complete_active_rule(&mut self) {
        let Some(active) = self.active_rule.take() else {
            return;
        };
        self.owner.set_running_rule(None);
        let snapshot = self.console.snapshot();
        let (status, elapsed_ms, error) = match snapshot.last_run {
            Some(outcome) => {
                let elapsed_ms = u64::try_from(outcome.elapsed.as_millis()).unwrap_or(u64::MAX);
                match outcome.result {
                    Ok(_) => (
                        oblikovati_gui::GuiRuleLogStatus::Succeeded,
                        elapsed_ms,
                        None,
                    ),
                    Err(message) => (
                        oblikovati_gui::GuiRuleLogStatus::Failed,
                        elapsed_ms,
                        Some(message),
                    ),
                }
            }
            None => (
                oblikovati_gui::GuiRuleLogStatus::Failed,
                0,
                Some("rule execution: missing completion outcome".into()),
            ),
        };
        self.owner
            .record_rule_run_outcome(oblikovati_gui::GuiRuleLogEntry {
                sequence: 0,
                timestamp: crate::owner_rules::utc_timestamp_now(),
                document: active.document,
                rule_id: active.rule_id,
                rule_name: active.name,
                status,
                elapsed_ms,
                output: snapshot.output,
                error,
            });
    }
    fn poll_console(&mut self, activity: &mut HeadWorkStatus) {
        let console = {
            let host = self.owner.script_host();
            self.console.poll_activity(&host)
        };
        activity.changed |= console.changed;
        if console.completed == Some(oblikovati_script::console::ConsoleMode::Run) {
            self.complete_active_rule();
            activity.changed = true;
        }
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
    fn rule_action_from_gui(
        &mut self,
        action: &oblikovati_gui::GuiRuleAction,
    ) -> Result<bool, String> {
        let oblikovati_gui::GuiRuleAction::Run {
            document,
            rule_id,
            name,
            source,
        } = action
        else {
            return self.owner.rule_action_from_gui(action);
        };
        self.start_rule_run(*document, *rule_id, name, source)
    }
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
        if self.active_rule.take().is_some() {
            self.owner.set_running_rule(None);
        }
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
    fn create_wrapped_cylinder_sketch(
        &mut self,
        face_key: Vec<u8>,
        seam_angle: f64,
    ) -> Result<Option<(i64, String)>, String> {
        self.owner
            .create_wrapped_cylinder_sketch(face_key, seam_angle)
    }
    fn certified_sketch_drag(
        &mut self,
        sketch_index: i64,
        entities: &[u64],
        delta_user: [f64; 2],
        commit: bool,
    ) -> Result<Option<()>, String> {
        self.owner
            .certified_sketch_drag(sketch_index, entities, delta_user, commit)
    }
    fn add_surfacing_operation(
        &mut self,
        requested_name: Option<String>,
        def: oblikovati_model::feature::surfacing_feature::SurfacingFeatureDefinition,
    ) -> Result<Option<(u64, String, String)>, String> {
        self.owner.add_surfacing_operation(requested_name, def)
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
