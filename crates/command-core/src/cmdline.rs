// SPDX-License-Identifier: GPL-2.0-only
//! Headless Command Bar REPL (`METHOD_COMMAND_LINE_SUBMIT`) with bounded severity-tagged
//! scrollback, autocomplete, Enter-to-repeat, Escape step-back, and inline token parsing.

use crate::{
    catalog::CommandCatalog,
    panel::{CommandToken, InteractiveTool, ToolInput, ToolStepOutcome},
};
use oblikovati_api::wire::{CommandLineResult, SubmitCommandLineArgs};
use oblikovati_foundation::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Severity tag for docked Command Window scrollback entries.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LogSeverity {
    Info,
    Echo,
    Prompt,
    Warning,
    Error,
}

/// One scrollback line stored inside `CommandLine`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScrollbackEntry {
    pub severity: LogSeverity,
    pub text: String,
}

/// Headless Command Bar REPL driving commands and active `InteractiveTool` instances.
pub struct CommandLine {
    scrollback: VecDeque<ScrollbackEntry>,
    max_scrollback: usize,
    history: Vec<String>,
    last_command: Option<String>,
    active_tool: Option<Box<dyn InteractiveTool>>,
    focus_requested: bool,
}

impl Default for CommandLine {
    fn default() -> Self {
        Self::new(256)
    }
}

impl CommandLine {
    pub fn new(max_scrollback: usize) -> Self {
        Self {
            scrollback: VecDeque::new(),
            max_scrollback: max_scrollback.max(16),
            history: Vec::new(),
            last_command: None,
            active_tool: None,
            focus_requested: false,
        }
    }

    pub fn scrollback(&self) -> impl Iterator<Item = &ScrollbackEntry> {
        self.scrollback.iter()
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    pub fn active_prompt(&self) -> Option<&str> {
        self.active_tool.as_deref().map(InteractiveTool::prompt)
    }

    pub fn is_dimension_input_focused(&self) -> bool {
        self.active_tool
            .as_deref()
            .is_some_and(InteractiveTool::is_dimension_input_focused)
    }

    pub fn take_focus_request(&mut self) -> bool {
        std::mem::take(&mut self.focus_requested)
    }

    pub fn set_active_tool(&mut self, tool: Box<dyn InteractiveTool>) {
        let prompt = tool.prompt().to_owned();
        self.push_log(LogSeverity::Prompt, prompt);
        self.active_tool = Some(tool);
    }

    /// Cancel the active tool (Escape) and return keyboard focus to the Command Bar.
    pub fn cancel_active(&mut self) -> CommandLineResult {
        self.focus_requested = true;
        if let Some(mut tool) = self.active_tool.take() {
            let _ = tool.apply_input(ToolInput::Cancel);
            let msg = format!("Cancelled {}", tool.command_id());
            self.push_log(LogSeverity::Warning, msg.clone());
            return CommandLineResult {
                output: Some(vec![msg]),
                prompt: String::new(),
                awaiting: false,
                error: String::new(),
            };
        }
        CommandLineResult {
            output: None,
            prompt: String::new(),
            awaiting: false,
            error: String::new(),
        }
    }

    /// Return ranked autocomplete suggestions matching `prefix` from `CommandCatalog`.
    pub fn autocomplete(&self, prefix: &str, catalog: &CommandCatalog) -> Vec<String> {
        let needle = prefix.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        catalog
            .search(&needle)
            .into_iter()
            .map(|desc| {
                if !desc.alias.is_empty() {
                    format!("{} ({})", desc.id, desc.alias)
                } else {
                    desc.id.clone()
                }
            })
            .take(12)
            .collect()
    }

    /// Submit one line of input (backing `METHOD_COMMAND_LINE_SUBMIT`).
    pub fn submit(
        &mut self,
        args: &SubmitCommandLineArgs,
        catalog: &CommandCatalog,
    ) -> CommandLineResult {
        let trimmed = args.line.trim();
        if trimmed.is_empty() {
            return self.handle_empty_enter(catalog);
        }
        self.history.push(trimmed.to_owned());
        self.push_log(LogSeverity::Echo, format!("> {trimmed}"));

        let tokens = tokenize_line(trimmed);
        if self.active_tool.is_some() {
            return self.feed_active_tool(&tokens);
        }
        let Some(first) = tokens.first() else {
            return CommandLineResult {
                output: None,
                prompt: String::new(),
                awaiting: false,
                error: String::new(),
            };
        };
        let word = match first {
            CommandToken::Word(w) | CommandToken::OptionKeyword(w) => w.as_str(),
            _ => {
                let err = format!("unexpected token {trimmed:?}: expected a command word or alias");
                self.push_log(LogSeverity::Error, err.clone());
                return CommandLineResult {
                    output: Some(vec![format!("> {trimmed}")]),
                    prompt: String::new(),
                    awaiting: false,
                    error: err,
                };
            }
        };
        let Some(desc) = catalog.resolve_word_or_alias(word) else {
            let err = format!("unknown command {word:?}: expected a registered command or alias");
            self.push_log(LogSeverity::Error, err.clone());
            return CommandLineResult {
                output: Some(vec![format!("> {trimmed}")]),
                prompt: String::new(),
                awaiting: false,
                error: err,
            };
        };
        if !desc.enabled {
            let err = format!("command {:?} is disabled in the current context", desc.id);
            self.push_log(LogSeverity::Warning, err.clone());
            return CommandLineResult {
                output: Some(vec![format!("> {trimmed}")]),
                prompt: String::new(),
                awaiting: false,
                error: err,
            };
        }
        self.last_command = Some(desc.id.clone());
        let mut out = vec![format!("> {trimmed}")];
        let prompt = catalog
            .grammar(&desc.id)
            .and_then(|g| g.prompts.first().cloned())
            .unwrap_or_else(|| format!("Started {}", desc.display_name));
        let info = format!("Command: {} ({})", desc.id, desc.display_name);
        self.push_log(LogSeverity::Info, info.clone());
        out.push(info);
        if tokens.len() > 1 {
            let extra = format!("Parsed {} inline argument token(s)", tokens.len() - 1);
            self.push_log(LogSeverity::Info, extra.clone());
            out.push(extra);
        }
        self.push_log(LogSeverity::Prompt, prompt.clone());
        CommandLineResult {
            output: Some(out),
            prompt,
            awaiting: self.active_tool.is_some(),
            error: String::new(),
        }
    }

    fn handle_empty_enter(&mut self, catalog: &CommandCatalog) -> CommandLineResult {
        if let Some(mut tool) = self.active_tool.take() {
            return match tool.apply_input(ToolInput::Confirm) {
                Ok(ToolStepOutcome::Commit { summary }) => {
                    self.push_log(LogSeverity::Info, summary.clone());
                    CommandLineResult {
                        output: Some(vec![summary]),
                        prompt: String::new(),
                        awaiting: false,
                        error: String::new(),
                    }
                }
                Ok(ToolStepOutcome::Continue { prompt, .. }) => {
                    self.active_tool = Some(tool);
                    self.push_log(LogSeverity::Prompt, prompt.clone());
                    CommandLineResult {
                        output: None,
                        prompt,
                        awaiting: true,
                        error: String::new(),
                    }
                }
                Ok(ToolStepOutcome::Cancelled) => CommandLineResult {
                    output: Some(vec!["Cancelled".into()]),
                    prompt: String::new(),
                    awaiting: false,
                    error: String::new(),
                },
                Err(err) => {
                    self.active_tool = Some(tool);
                    let msg = err.to_string();
                    self.push_log(LogSeverity::Error, msg.clone());
                    CommandLineResult {
                        output: None,
                        prompt: self.active_prompt().unwrap_or_default().to_owned(),
                        awaiting: true,
                        error: msg,
                    }
                }
            };
        }
        if let Some(last) = self.last_command.clone() {
            return self.submit(&SubmitCommandLineArgs { line: last }, catalog);
        }
        CommandLineResult {
            output: None,
            prompt: String::new(),
            awaiting: false,
            error: String::new(),
        }
    }

    fn feed_active_tool(&mut self, tokens: &[CommandToken]) -> CommandLineResult {
        let mut out = Vec::new();
        for token in tokens {
            let Some(mut tool) = self.active_tool.take() else {
                break;
            };
            match tool.apply_input(ToolInput::CommandToken(token.clone())) {
                Ok(ToolStepOutcome::Continue { prompt, .. }) => {
                    self.push_log(LogSeverity::Prompt, prompt.clone());
                    out.push(prompt);
                    self.active_tool = Some(tool);
                }
                Ok(ToolStepOutcome::Commit { summary }) => {
                    self.push_log(LogSeverity::Info, summary.clone());
                    out.push(summary);
                }
                Ok(ToolStepOutcome::Cancelled) => {
                    self.focus_requested = true;
                    out.push("Cancelled".into());
                }
                Err(err) => {
                    let msg = err.to_string();
                    self.push_log(LogSeverity::Error, msg.clone());
                    let prompt = tool.prompt().to_owned();
                    self.active_tool = Some(tool);
                    return CommandLineResult {
                        output: Some(out),
                        prompt,
                        awaiting: true,
                        error: msg,
                    };
                }
            }
        }
        let prompt = self.active_prompt().unwrap_or_default().to_owned();
        CommandLineResult {
            output: Some(out),
            prompt,
            awaiting: self.active_tool.is_some(),
            error: String::new(),
        }
    }

    fn push_log(&mut self, severity: LogSeverity, text: String) {
        if self.scrollback.len() >= self.max_scrollback {
            self.scrollback.pop_front();
        }
        self.scrollback
            .push_back(ScrollbackEntry { severity, text });
    }
}

/// Tokenize one Command Bar line into words, absolute/relative coordinates, quantities, and options.
pub fn tokenize_line(line: &str) -> Vec<CommandToken> {
    line.split_whitespace().map(parse_token).collect()
}

fn parse_token(raw: &str) -> CommandToken {
    if let Some(rest) = raw.strip_prefix('@')
        && let Some(v) = parse_coord(rest)
    {
        return CommandToken::CoordRel(v);
    }
    if let Some(v) = parse_coord(raw) {
        return CommandToken::CoordAbs(v);
    }
    if let Some(opt) = raw.strip_prefix("--")
        && !opt.is_empty()
    {
        return CommandToken::OptionKeyword(opt.to_owned());
    }
    if let Some((value, unit)) = parse_quantity_token(raw) {
        return CommandToken::Quantity { value, unit };
    }
    CommandToken::Word(raw.to_owned())
}

fn parse_coord(raw: &str) -> Option<Vec3> {
    if !raw.contains(',') {
        return None;
    }
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return None;
    }
    let x = parts[0].parse::<f64>().ok()?;
    let y = parts[1].parse::<f64>().ok()?;
    let z = if parts.len() == 3 {
        parts[2].parse::<f64>().ok()?
    } else {
        0.0
    };
    Some(Vec3::new(x, y, z))
}

fn parse_quantity_token(raw: &str) -> Option<(f64, Option<String>)> {
    let split_at = raw
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '+' | '-')))
        .unwrap_or(raw.len());
    if split_at == 0 {
        return None;
    }
    let value = raw[..split_at].parse::<f64>().ok()?;
    let suffix = raw[split_at..].trim();
    let unit = (!suffix.is_empty()).then(|| suffix.to_owned());
    Some((value, unit))
}
