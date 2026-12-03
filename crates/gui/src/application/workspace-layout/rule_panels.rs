// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Rule Automation and Rule Log panels (#4185).
use super::panel_tabs::{DockPanel, DockPanels, RuleAutomationPanelWindow, RuleLogPanelWindow};
use crate::dockable_window::TabbedDockableWindow;
use crate::{
    GuiCommandState, GuiDocumentRule, GuiRuleAction, GuiRuleLogEntry, GuiRuleLogStatus,
    GuiRuleState, GuiShellAction,
};
use imgui::{Ui, WindowFlags};

const DEFAULT_RULE_SOURCE: &str = "print('Rule executed')\n";
const ERROR_COLOR: [f32; 4] = [0.92, 0.35, 0.35, 1.0];

/// Draft state for the dockable Rule Automation panel.
#[derive(Debug, Default)]
pub(crate) struct RuleAutomationPane {
    document: Option<u64>,
    selected_rule_id: Option<u64>,
    name_draft: String,
    source_draft: String,
    select_newest: bool,
    known_rule_count: usize,
}

impl RuleAutomationPane {
    /// Draw the Rule Automation panel contents for the active document.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        rules: &GuiRuleState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync(rules);
        let Some(document) = rules.document else {
            ui.text_disabled("Open a document to create or run rules.");
            return;
        };
        self.draw_toolbar(ui, document, rules, actions);
        ui.separator();
        self.draw_rule_list(ui, &rules.rules);
        if self.selected_rule_id.is_some() {
            ui.separator();
            self.draw_editor(ui);
        }
    }

    pub(crate) fn sync(&mut self, rules: &GuiRuleState) {
        if self.document != rules.document {
            self.document = rules.document;
            self.selected_rule_id = None;
            self.name_draft.clear();
            self.source_draft.clear();
            self.select_newest = false;
            self.known_rule_count = rules.rules.len();
        }
        if self.select_newest && rules.rules.len() > self.known_rule_count {
            if let Some(last) = rules.rules.last() {
                self.load_rule(last);
            }
            self.select_newest = false;
        }
        self.known_rule_count = rules.rules.len();
        let selected_exists = self
            .selected_rule_id
            .is_some_and(|id| rules.rules.iter().any(|rule| rule.id == id));
        if !selected_exists {
            if let Some(first) = rules.rules.first() {
                self.load_rule(first);
            } else {
                self.selected_rule_id = None;
                self.name_draft.clear();
                self.source_draft.clear();
            }
        }
    }

    fn load_rule(&mut self, rule: &GuiDocumentRule) {
        self.selected_rule_id = Some(rule.id);
        self.name_draft = rule.name.clone();
        self.source_draft = rule.source.clone();
    }

    fn draw_toolbar(
        &mut self,
        ui: &Ui,
        document: u64,
        rules: &GuiRuleState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if crate::widget_abi::button(ui, "New Rule", [0., 0.]) {
            self.select_newest = true;
            actions.push(GuiShellAction::Rule(GuiRuleAction::Create {
                document,
                name: next_rule_name(&rules.rules),
                source: DEFAULT_RULE_SOURCE.into(),
            }));
        }
        let selected = self
            .selected_rule_id
            .and_then(|id| rules.rules.iter().find(|rule| rule.id == id));
        let busy = rules.running_rule_id.is_some();
        self.draw_run_button(ui, document, selected, busy, actions);
        self.draw_save_button(ui, document, selected, actions);
        self.draw_delete_button(ui, document, selected, busy, actions);
        if busy {
            ui.text_disabled("Running rule...");
        }
    }

    fn draw_run_button(
        &self,
        ui: &Ui,
        document: u64,
        selected: Option<&GuiDocumentRule>,
        busy: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.same_line();
        let _disabled = ui.begin_disabled(selected.is_none() || busy);
        if crate::widget_abi::button(ui, "Run Rule", [0., 0.])
            && let Some(rule) = selected
        {
            actions.push(GuiShellAction::Rule(GuiRuleAction::Run {
                document,
                rule_id: rule.id,
                name: self.name_draft.clone(),
                source: self.source_draft.clone(),
            }));
        }
    }

    fn draw_save_button(
        &self,
        ui: &Ui,
        document: u64,
        selected: Option<&GuiDocumentRule>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let dirty = selected
            .is_some_and(|rule| rule.name != self.name_draft || rule.source != self.source_draft);
        ui.same_line();
        let _disabled = ui.begin_disabled(!dirty);
        if crate::widget_abi::button(ui, "Save##rule-save", [0., 0.])
            && let Some(rule) = selected
        {
            actions.push(GuiShellAction::Rule(GuiRuleAction::Save {
                document,
                rule_id: rule.id,
                name: self.name_draft.clone(),
                source: self.source_draft.clone(),
            }));
        }
    }

    fn draw_delete_button(
        &self,
        ui: &Ui,
        document: u64,
        selected: Option<&GuiDocumentRule>,
        busy: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.same_line();
        let _disabled = ui.begin_disabled(selected.is_none() || busy);
        if crate::widget_abi::button(ui, "Delete##rule-delete", [0., 0.])
            && let Some(rule) = selected
        {
            actions.push(GuiShellAction::Rule(GuiRuleAction::Delete {
                document,
                rule_id: rule.id,
            }));
        }
    }

    fn draw_rule_list(&mut self, ui: &Ui, rules: &[GuiDocumentRule]) {
        ui.text_disabled("Document rules");
        if rules.is_empty() {
            ui.text_disabled("No rules in this document yet.");
            return;
        }
        for rule in rules {
            let selected = self.selected_rule_id == Some(rule.id);
            let label = format!("{}##rule-row-{}", rule.name, rule.id);
            if crate::widget_abi::selectable(ui, &label, selected, false) {
                self.load_rule(rule);
            }
        }
    }

    fn draw_editor(&mut self, ui: &Ui) {
        ui.text_disabled("Rule Name");
        let _width = ui.push_item_width(-1.0);
        ui.input_text("##rule-name", &mut self.name_draft).build();
        ui.text_disabled("Rule Source (Lua)");
        ui.input_text_multiline("##rule-source", &mut self.source_draft, [-1.0, 140.0])
            .build();
    }
}

/// Draw the Rule Log panel contents, separate from the application Log Panel.
pub(crate) fn draw_rule_log(ui: &Ui, rules: &GuiRuleState, actions: &mut Vec<GuiShellAction>) {
    ui.text_disabled("Rule execution log");
    if !rules.log.is_empty() {
        ui.same_line();
        if crate::widget_abi::button(ui, "Clear##rule-log-clear", [0., 0.]) {
            actions.push(GuiShellAction::Rule(GuiRuleAction::ClearLog));
        }
    }
    ui.separator();
    if rules.log.is_empty() {
        ui.text_disabled("Rule log: no executions yet");
        return;
    }
    for entry in &rules.log {
        draw_log_entry(ui, entry);
    }
}

fn draw_log_entry(ui: &Ui, entry: &GuiRuleLogEntry) {
    let status = match entry.status {
        GuiRuleLogStatus::Succeeded => "OK",
        GuiRuleLogStatus::Failed => "ERROR",
    };
    let header = format!(
        "[{}] {} | {} ({} ms)",
        entry.timestamp, status, entry.rule_name, entry.elapsed_ms
    );
    match entry.status {
        GuiRuleLogStatus::Succeeded => ui.text_wrapped(&header),
        GuiRuleLogStatus::Failed => ui.text_colored(ERROR_COLOR, &header),
    }
    for line in &entry.output {
        ui.text_wrapped(format!("  {line}"));
    }
    if let Some(error) = &entry.error {
        ui.text_colored(ERROR_COLOR, format!("  Error: {error}"));
    }
    ui.separator();
}

/// Draw the dockable Rule Automation and Rule Log windows when open.
pub(crate) fn draw_rule_panels(
    ui: &Ui,
    panels: &mut DockPanels,
    state: &GuiCommandState,
    focus: Option<DockPanel>,
    actions: &mut Vec<GuiShellAction>,
) {
    if panels.rule_automation_open {
        let mut open = true;
        RuleAutomationPanelWindow::tabbed_dockable_window(
            ui,
            "Rule Automation",
            "Model",
            &mut open,
        )
        .flags(WindowFlags::NO_FOCUS_ON_APPEARING)
        .focused(focus == Some(DockPanel::RuleAutomation))
        .build(|| panels.rule_automation.draw(ui, &state.rules, actions));
        panels.set_open(DockPanel::RuleAutomation, open);
    }
    if panels.rule_log_open {
        let mut open = true;
        RuleLogPanelWindow::tabbed_dockable_window(ui, "Rule Log", "Model", &mut open)
            .flags(WindowFlags::NO_FOCUS_ON_APPEARING)
            .focused(focus == Some(DockPanel::RuleLog))
            .build(|| draw_rule_log(ui, &state.rules, actions));
        panels.set_open(DockPanel::RuleLog, open);
    }
}

/// Draw the View -> User Interface checkboxes for Rule Log and Rule Automation.
pub(crate) fn draw_rule_panel_checkboxes(ui: &Ui, panels: &mut DockPanels) {
    let mut rule_log_open = panels.rule_log_open;
    if ui.checkbox("Rule Log", &mut rule_log_open) {
        panels.set_open(DockPanel::RuleLog, rule_log_open);
    }
    let mut rule_automation_open = panels.rule_automation_open;
    if ui.checkbox("Rule Automation", &mut rule_automation_open) {
        panels.set_open(DockPanel::RuleAutomation, rule_automation_open);
    }
}

pub(crate) fn next_rule_name(rules: &[GuiDocumentRule]) -> String {
    let mut index = rules.len() + 1;
    loop {
        let candidate = format!("Rule {index}");
        if rules.iter().all(|rule| rule.name != candidate) {
            return candidate;
        }
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_rule_name_skips_existing_names() {
        let rules = vec![
            GuiDocumentRule {
                id: 1,
                name: "Rule 1".into(),
                source: String::new(),
            },
            GuiDocumentRule {
                id: 2,
                name: "Rule 3".into(),
                source: String::new(),
            },
        ];
        assert_eq!(next_rule_name(&rules), "Rule 4");
    }

    #[test]
    fn pane_sync_tracks_active_document_and_selects_new_rule() {
        let mut pane = RuleAutomationPane::default();
        let initial = GuiRuleState {
            document: Some(1),
            rules: vec![GuiDocumentRule {
                id: 1,
                name: "Rule 1".into(),
                source: "print('a')".into(),
            }],
            running_rule_id: None,
            log: Vec::new(),
        };
        pane.sync(&initial);
        assert_eq!(pane.selected_rule_id, Some(1));
        assert_eq!(pane.name_draft, "Rule 1");

        pane.select_newest = true;
        let updated = GuiRuleState {
            document: Some(1),
            rules: vec![
                initial.rules[0].clone(),
                GuiDocumentRule {
                    id: 2,
                    name: "Rule 2".into(),
                    source: "print('b')".into(),
                },
            ],
            running_rule_id: None,
            log: Vec::new(),
        };
        pane.sync(&updated);
        assert_eq!(pane.selected_rule_id, Some(2));
        assert_eq!(pane.source_draft, "print('b')");

        pane.sync(&GuiRuleState {
            document: Some(2),
            ..Default::default()
        });
        assert_eq!(pane.selected_rule_id, None);
        assert!(pane.name_draft.is_empty());
    }
}
