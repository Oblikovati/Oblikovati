// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and actions for the dockable Command Bar (ADR-0037).
use crate::GuiShellAction;
use oblikovati_model::cmdline::{CommandLineEntry, CommandSeverity};

/// One severity-tagged transcript line displayed by the Command Bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCommandBarLine {
    pub text: String,
    pub severity: CommandSeverity,
}

impl From<&CommandLineEntry> for GuiCommandBarLine {
    fn from(entry: &CommandLineEntry) -> Self {
        Self {
            text: entry.text.clone(),
            severity: entry.severity,
        }
    }
}

/// Owner-published snapshot rendered by the GUI Command Bar widget.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiCommandBarState {
    pub lines: Vec<GuiCommandBarLine>,
    pub history: Vec<String>,
    pub prompt: String,
    pub options: Vec<String>,
    pub active_chord_prefix: String,
    pub focus_request_seq: u64,
    pub type_seed: Option<(u64, String)>,
    pub toggle_request_seq: u64,
    /// GUI-owned dialog/shell action triggered from the Command Bar or a shortcut.
    pub pending_action: Option<(u64, Box<GuiShellAction>)>,
}

/// Interactive actions emitted by the Command Bar widget toward the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCommandBarAction {
    Submit(String),
    Cancel,
    Clear,
    SelectOption(String),
    Toggle,
}
