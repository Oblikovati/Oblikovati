// SPDX-License-Identifier: GPL-2.0-only
//! Bounded rolling command transcript and recallable command history (ADR-0037).

/// Severity classification for a single Command Bar transcript line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandSeverity {
    #[default]
    Info,
    Echo,
    Prompt,
    Warning,
    Error,
}

/// One entry in the rolling Command Bar transcript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLineEntry {
    pub text: String,
    pub severity: CommandSeverity,
}

const DEFAULT_MAX_LINES: usize = 1000;
const DEFAULT_MAX_HISTORY: usize = 500;

/// Bounded output ring plus recallable command history for Up/Down navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandScrollback {
    lines: Vec<CommandLineEntry>,
    max_lines: usize,
    history: Vec<String>,
    max_history: usize,
}

impl Default for CommandScrollback {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_LINES)
    }
}

impl CommandScrollback {
    /// Create a scrollback holding at most `max_lines` entries; example: `CommandScrollback::new(500)`.
    pub fn new(max_lines: usize) -> Self {
        let cap = if max_lines == 0 {
            DEFAULT_MAX_LINES
        } else {
            max_lines
        };
        Self {
            lines: Vec::new(),
            max_lines: cap,
            history: Vec::new(),
            max_history: DEFAULT_MAX_HISTORY,
        }
    }

    /// Append one transcript line, dropping the oldest entry when full; example: `sb.append("Ready", CommandSeverity::Info)`.
    pub fn append(&mut self, text: impl Into<String>, severity: CommandSeverity) {
        let text = text.into();
        if text.is_empty() {
            return;
        }
        self.lines.push(CommandLineEntry { text, severity });
        if self.lines.len() > self.max_lines {
            let excess = self.lines.len() - self.max_lines;
            self.lines.drain(0..excess);
        }
    }

    /// Read all retained transcript lines, oldest first; example: `sb.lines()`.
    pub fn lines(&self) -> &[CommandLineEntry] {
        &self.lines
    }

    /// Return the number of transcript lines currently stored; example: `sb.len()`.
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Report whether no transcript lines are stored; example: `sb.is_empty()`.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Discard transcript lines while retaining recall history; example: `sb.clear()`.
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    /// Record a submitted command word/line for recall, collapsing immediate repeats.
    /// Example: `sb.record_command("LINE")`.
    pub fn record_command(&mut self, cmd: &str) {
        let trimmed = cmd.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.history.last().is_some_and(|last| last == trimmed) {
            return;
        }
        self.history.push(trimmed.to_owned());
        if self.history.len() > self.max_history {
            let excess = self.history.len() - self.max_history;
            self.history.drain(0..excess);
        }
    }

    /// Read recall history, oldest first; example: `sb.history()`.
    pub fn history(&self) -> &[String] {
        &self.history
    }

    /// Return the most recently recorded command for empty-submit repeat; example: `sb.last_command()`.
    pub fn last_command(&self) -> Option<&str> {
        self.history.last().map(String::as_str)
    }

    /// Return transcript texts added starting at `since_index`; example: `sb.texts_since(before)`.
    pub fn texts_since(&self, since_index: usize) -> Vec<String> {
        if since_index >= self.lines.len() {
            return Vec::new();
        }
        self.lines[since_index..]
            .iter()
            .map(|entry| entry.text.clone())
            .collect()
    }
}
