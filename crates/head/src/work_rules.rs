// SPDX-License-Identifier: GPL-2.0-only
//! HeadWork trait methods for the desktop Rule Automation and Rule Log panels (#4185).

macro_rules! rule_work_methods {
    () => {
        /// Apply a Rule Automation or Rule Log panel action; example: `work.rule_action_from_gui(action)?`.
        fn rule_action_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiRuleAction,
        ) -> Result<bool, String> {
            Err(format!("rule action {action:?}: expected a rule owner"))
        }
        /// Record a structured Rule Log entry from the shared script worker.
        fn record_rule_run_outcome(&mut self, _entry: oblikovati_gui::GuiRuleLogEntry) {}
        /// Publish which rule id is currently executing, or `None` when idle.
        fn set_running_rule(&mut self, _rule_id: Option<u64>) {}
        /// Active viewport diagnostic shader, if any; example: `work.diagnostic_shader()`.
        fn diagnostic_shader(&self) -> Option<oblikovati_viewport::ViewportDiagnosticShader> {
            None
        }
    };
}
pub(crate) use rule_work_methods;

macro_rules! rule_owner_methods {
    () => {
        fn rule_action_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiRuleAction,
        ) -> Result<bool, String> {
            self.rules.apply_action(action)
        }
        fn record_rule_run_outcome(&mut self, entry: oblikovati_gui::GuiRuleLogEntry) {
            self.rules.record_outcome(entry);
        }
        fn set_running_rule(&mut self, rule_id: Option<u64>) {
            self.rules.set_running_rule(rule_id);
        }
        fn diagnostic_shader(&self) -> Option<oblikovati_viewport::ViewportDiagnosticShader> {
            self.active_diagnostic_shader()
        }
    };
}
pub(crate) use rule_owner_methods;
