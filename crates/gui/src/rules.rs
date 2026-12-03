// SPDX-License-Identifier: GPL-2.0-only
//! Typed state and shell actions for the desktop Rule Automation and Rule Log panels (#4185).

/// One automation rule owned by a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDocumentRule {
    pub id: u64,
    pub name: String,
    pub source: String,
}

/// Terminal outcome of one rule execution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiRuleLogStatus {
    Succeeded,
    Failed,
}

/// Structured, timestamped record emitted to the Rule Log panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRuleLogEntry {
    pub sequence: u64,
    pub timestamp: String,
    pub document: u64,
    pub rule_id: u64,
    pub rule_name: String,
    pub status: GuiRuleLogStatus,
    pub elapsed_ms: u64,
    pub output: Vec<String>,
    pub error: Option<String>,
}

/// Active-document rule list and structured execution log snapshot for GUI frames.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRuleState {
    pub document: Option<u64>,
    pub rules: Vec<GuiDocumentRule>,
    pub running_rule_id: Option<u64>,
    pub log: Vec<GuiRuleLogEntry>,
}

/// User interactions emitted by the Rule Automation and Rule Log panels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiRuleAction {
    Create {
        document: u64,
        name: String,
        source: String,
    },
    Save {
        document: u64,
        rule_id: u64,
        name: String,
        source: String,
    },
    Delete {
        document: u64,
        rule_id: u64,
    },
    Run {
        document: u64,
        rule_id: u64,
        name: String,
        source: String,
    },
    ClearLog,
}
