// SPDX-License-Identifier: GPL-2.0-only
//! Docked `"Command"` bottom panel backed directly by `oblikovati_command_core::CommandLine`
//! (replacing legacy sketch-only `CommandAliasBox`) (T10 #4273).

use oblikovati_api::wire::SubmitCommandLineArgs;
use oblikovati_command_core::{CommandCatalog, CommandLine, LogSeverity};
use serde::{Deserialize, Serialize};

/// One severity-colored scrollback line rendered in the Docked Command Window.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandWindowLine {
    pub severity: LogSeverity,
    pub text: String,
    pub color_rgb: [u8; 3],
}

/// Stateful docked `"Command"` panel with scrollback, prompt, autocomplete, history recall,
/// seeded typing from `KeyboardRouter::BeginCommandTyping`, and `Escape` focus return.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandWindowState {
    pub input_buffer: String,
    pub focused: bool,
    pub autocomplete_items: Vec<String>,
    pub active_prompt: Option<String>,
    pub scrollback: Vec<CommandWindowLine>,
    history_cursor: Option<usize>,
}

impl CommandWindowState {
    /// Synchronize visible scrollback, prompt, and autocomplete with headless `CommandLine`.
    pub fn sync_from_cmdline(&mut self, cmdline: &CommandLine, catalog: &CommandCatalog) {
        self.active_prompt = cmdline.active_prompt().map(str::to_owned);
        self.scrollback = cmdline
            .scrollback()
            .map(|entry| CommandWindowLine {
                severity: entry.severity,
                text: entry.text.clone(),
                color_rgb: severity_color(entry.severity),
            })
            .collect();
        self.autocomplete_items = if self.input_buffer.trim().is_empty() {
            Vec::new()
        } else {
            cmdline.autocomplete(self.input_buffer.trim(), catalog)
        };
    }

    /// Seed the Command Window from `KeyRouteDecision::BeginCommandTyping(ch)`.
    pub fn seed_typing(&mut self, ch: char, cmdline: &CommandLine, catalog: &CommandCatalog) {
        self.focused = true;
        self.input_buffer.push(ch);
        self.history_cursor = None;
        self.sync_from_cmdline(cmdline, catalog);
    }

    /// Submit the current `input_buffer` through `CommandLine::submit`.
    pub fn submit(
        &mut self,
        cmdline: &mut CommandLine,
        catalog: &CommandCatalog,
    ) -> oblikovati_api::wire::CommandLineResult {
        let line = std::mem::take(&mut self.input_buffer);
        self.history_cursor = None;
        let res = cmdline.submit(&SubmitCommandLineArgs { line }, catalog);
        self.sync_from_cmdline(cmdline, catalog);
        res
    }

    /// Recall previous command via Up-Arrow.
    pub fn history_up(&mut self, cmdline: &CommandLine, catalog: &CommandCatalog) {
        let history = cmdline.history();
        if history.is_empty() {
            return;
        }
        let next = match self.history_cursor {
            None => history.len() - 1,
            Some(idx) => idx.saturating_sub(1),
        };
        self.history_cursor = Some(next);
        self.input_buffer = history[next].clone();
        self.sync_from_cmdline(cmdline, catalog);
    }

    /// Recall newer command via Down-Arrow.
    pub fn history_down(&mut self, cmdline: &CommandLine, catalog: &CommandCatalog) {
        let history = cmdline.history();
        let Some(cur) = self.history_cursor else {
            return;
        };
        if cur + 1 < history.len() {
            let next = cur + 1;
            self.history_cursor = Some(next);
            self.input_buffer = history[next].clone();
        } else {
            self.history_cursor = None;
            self.input_buffer.clear();
        }
        self.sync_from_cmdline(cmdline, catalog);
    }

    /// Handle `Escape`: clear buffer, cancel active tool if any, and return focus to viewport.
    pub fn handle_escape(&mut self, cmdline: &mut CommandLine, catalog: &CommandCatalog) {
        self.input_buffer.clear();
        self.history_cursor = None;
        let _ = cmdline.cancel_active();
        self.focused = false;
        self.sync_from_cmdline(cmdline, catalog);
    }
}

fn severity_color(severity: LogSeverity) -> [u8; 3] {
    match severity {
        LogSeverity::Echo => [180, 195, 215],
        LogSeverity::Prompt => [110, 200, 255],
        LogSeverity::Info => [220, 225, 232],
        LogSeverity::Warning => [245, 196, 81],
        LogSeverity::Error => [240, 96, 96],
    }
}
