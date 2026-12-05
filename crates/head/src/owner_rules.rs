// SPDX-License-Identifier: GPL-2.0-only
//! Document-scoped rule storage and structured Rule Log history for the desktop owner (#4185).
use oblikovati_gui::{
    GuiDocumentRule, GuiRuleAction, GuiRuleLogEntry, GuiRuleLogStatus, GuiRuleState,
};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

const RULE_LOG_CAPACITY: usize = 200;

/// Owns per-document rule definitions and structured execution logs.
#[derive(Debug, Default)]
pub(crate) struct DesktopRuleStore {
    next_rule_id: u64,
    next_log_sequence: u64,
    rules_by_document: BTreeMap<u64, Vec<GuiDocumentRule>>,
    running_rule_id: Option<u64>,
    log: Vec<GuiRuleLogEntry>,
}

impl DesktopRuleStore {
    /// Build a GUI frame snapshot for the active document.
    pub(crate) fn snapshot(&self, document: Option<u64>) -> GuiRuleState {
        let rules = document
            .and_then(|id| self.rules_by_document.get(&id))
            .cloned()
            .unwrap_or_default();
        GuiRuleState {
            document,
            rules,
            running_rule_id: self.running_rule_id,
            log: self.log.clone(),
        }
    }

    /// Track which rule is currently executing in the isolated script worker.
    pub(crate) fn set_running_rule(&mut self, rule_id: Option<u64>) {
        self.running_rule_id = rule_id;
    }

    /// Append a structured execution outcome to the Rule Log.
    pub(crate) fn record_outcome(&mut self, mut entry: GuiRuleLogEntry) {
        self.next_log_sequence = self.next_log_sequence.saturating_add(1);
        entry.sequence = self.next_log_sequence;
        if entry.timestamp.is_empty() {
            entry.timestamp = utc_timestamp_now();
        }
        if self.log.len() >= RULE_LOG_CAPACITY {
            self.log.remove(0);
        }
        self.log.push(entry);
    }

    /// Apply a non-execution rule management action (or log an unavailable-worker error for Run).
    pub(crate) fn apply_action(&mut self, action: &GuiRuleAction) -> Result<bool, String> {
        match action {
            GuiRuleAction::Create {
                document,
                name,
                source,
            } => Ok(self.create_rule(*document, name, source)),
            GuiRuleAction::Save {
                document,
                rule_id,
                name,
                source,
            } => self.save_rule(*document, *rule_id, name, source),
            GuiRuleAction::Delete { document, rule_id } => self.delete_rule(*document, *rule_id),
            GuiRuleAction::Run {
                document,
                rule_id,
                name,
                ..
            } => {
                self.record_outcome(failed_entry(
                    *document,
                    *rule_id,
                    name,
                    "rule execution: script engine is unavailable in this host".into(),
                ));
                Ok(true)
            }
            GuiRuleAction::ClearLog => {
                let changed = !self.log.is_empty();
                self.log.clear();
                Ok(changed)
            }
        }
    }

    fn create_rule(&mut self, document: u64, name: &str, source: &str) -> bool {
        self.next_rule_id = self.next_rule_id.saturating_add(1);
        let id = self.next_rule_id;
        let trimmed = name.trim();
        let resolved_name = if trimmed.is_empty() {
            format!("Rule {id}")
        } else {
            trimmed.to_owned()
        };
        self.rules_by_document
            .entry(document)
            .or_default()
            .push(GuiDocumentRule {
                id,
                name: resolved_name,
                source: source.to_owned(),
            });
        true
    }

    fn save_rule(
        &mut self,
        document: u64,
        rule_id: u64,
        name: &str,
        source: &str,
    ) -> Result<bool, String> {
        let Some(rules) = self.rules_by_document.get_mut(&document) else {
            return Err(format!(
                "rule {rule_id} in document {document}: expected an existing document rule"
            ));
        };
        let Some(rule) = rules.iter_mut().find(|rule| rule.id == rule_id) else {
            return Err(format!(
                "rule {rule_id} in document {document}: expected an existing rule id"
            ));
        };
        let trimmed = name.trim();
        let next_name = if trimmed.is_empty() {
            rule.name.clone()
        } else {
            trimmed.to_owned()
        };
        let changed = rule.name != next_name || rule.source != source;
        rule.name = next_name;
        rule.source = source.to_owned();
        Ok(changed)
    }

    fn delete_rule(&mut self, document: u64, rule_id: u64) -> Result<bool, String> {
        let Some(rules) = self.rules_by_document.get_mut(&document) else {
            return Ok(false);
        };
        let before = rules.len();
        rules.retain(|rule| rule.id != rule_id);
        Ok(rules.len() != before)
    }
}

/// Build a failed Rule Log entry stamped with the current UTC time.
pub(crate) fn failed_entry(
    document: u64,
    rule_id: u64,
    rule_name: &str,
    error: String,
) -> GuiRuleLogEntry {
    GuiRuleLogEntry {
        sequence: 0,
        timestamp: utc_timestamp_now(),
        document,
        rule_id,
        rule_name: rule_name.to_owned(),
        status: GuiRuleLogStatus::Failed,
        elapsed_ms: 0,
        output: Vec::new(),
        error: Some(error),
    }
}

/// Format wall-clock UTC time as `HH:MM:SS.mmm` for structured Rule Log rows.
pub(crate) fn utc_timestamp_now() -> String {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = duration.as_secs();
    let hours = (total_secs / 3600) % 24;
    let minutes = (total_secs / 60) % 60;
    let seconds = total_secs % 60;
    let millis = duration.subsec_millis();
    format!("{hours:02}:{minutes:02}:{seconds:02}.{millis:03}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_creates_edits_deletes_rules_per_document_and_caps_log() {
        let mut store = DesktopRuleStore::default();
        assert!(
            store
                .apply_action(&GuiRuleAction::Create {
                    document: 1,
                    name: "Width Rule".into(),
                    source: "print('ok')".into(),
                })
                .unwrap()
        );
        let snap = store.snapshot(Some(1));
        assert_eq!(snap.rules.len(), 1);
        let id = snap.rules[0].id;
        assert!(store.snapshot(Some(2)).rules.is_empty());

        assert!(
            store
                .apply_action(&GuiRuleAction::Save {
                    document: 1,
                    rule_id: id,
                    name: "Updated Rule".into(),
                    source: "print('v2')".into(),
                })
                .unwrap()
        );
        assert_eq!(store.snapshot(Some(1)).rules[0].name, "Updated Rule");

        for i in 0..=RULE_LOG_CAPACITY {
            store.record_outcome(failed_entry(1, id, "Updated Rule", format!("err {i}")));
        }
        let log = store.snapshot(Some(1)).log;
        assert_eq!(log.len(), RULE_LOG_CAPACITY);
        assert_eq!(log[0].error.as_deref(), Some("err 1"));
        assert!(!log[0].timestamp.is_empty());

        assert!(store.apply_action(&GuiRuleAction::ClearLog).unwrap());
        assert!(store.snapshot(Some(1)).log.is_empty());
        assert!(
            store
                .apply_action(&GuiRuleAction::Delete {
                    document: 1,
                    rule_id: id,
                })
                .unwrap()
        );
        assert!(store.snapshot(Some(1)).rules.is_empty());
    }
}
