// SPDX-License-Identifier: GPL-2.0-only
//! Headless Command Window REPL state shared across desktop owner, GUI, and automation (ADR-0037).
use super::{
    CommandCoord, CommandScrollback, CommandSeverity, CommandToken, match_keyword, parse_coord,
    parse_distance,
};

/// Outcome of inspecting or feeding a raw line to `CommandWindowState`.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandSubmission {
    /// Empty idle submit with no prior command to repeat.
    Empty,
    /// Built-in meta command handled locally (`HELP`, `CLEAR`, `HISTORY`, `STATUS`).
    HandledLocally,
    /// Start a resolved command word with optional inline arguments.
    StartCommand { word: String, inline: Vec<String> },
    /// Feed a parsed token to an active command-driven tool.
    ActiveToolToken(CommandToken),
    /// Empty submit while a tool is active: commit or cancel the active tool.
    FinishActiveTool,
    /// Unrecognized token for an active tool.
    UnrecognizedToken(String),
}

/// Transport-agnostic Command Bar state (scrollback, relative anchor, prompt, focus/seed signals).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandWindowState {
    scrollback: CommandScrollback,
    active_prompt: String,
    active_options: Vec<String>,
    last_point: Option<CommandCoord>,
    active_chord_prefix: String,
    focus_request_seq: u64,
    type_seed_seq: u64,
    type_seed: String,
    toggle_request_seq: u64,
}

impl CommandWindowState {
    /// Borrow the rolling scrollback buffer; example: `state.scrollback().lines()`.
    pub fn scrollback(&self) -> &CommandScrollback {
        &self.scrollback
    }

    /// Mutably borrow the rolling scrollback buffer; example: `state.scrollback_mut().clear()`.
    pub fn scrollback_mut(&mut self) -> &mut CommandScrollback {
        &mut self.scrollback
    }

    /// Append an informational line to the transcript; example: `state.append_info("Ready")`.
    pub fn append_info(&mut self, text: impl Into<String>) {
        self.scrollback.append(text, CommandSeverity::Info);
    }

    /// Append a user echo line to the transcript; example: `state.append_echo("LINE")`.
    pub fn append_echo(&mut self, text: impl Into<String>) {
        self.scrollback.append(text, CommandSeverity::Echo);
    }

    /// Append a prompt line to the transcript; example: `state.append_prompt("Specify first point")`.
    pub fn append_prompt(&mut self, text: impl Into<String>) {
        self.scrollback.append(text, CommandSeverity::Prompt);
    }

    /// Append a warning line to the transcript; example: `state.append_warning("No active sketch")`.
    pub fn append_warning(&mut self, text: impl Into<String>) {
        self.scrollback.append(text, CommandSeverity::Warning);
    }

    /// Append an error line to the transcript; example: `state.append_error("Unknown command")`.
    pub fn append_error(&mut self, text: impl Into<String>) {
        self.scrollback.append(text, CommandSeverity::Error);
    }

    /// Update the active prompt and clickable keyword options, echoing prompt changes once.
    /// Example: `state.set_prompt("Specify next point", &["Close", "Undo"])`.
    pub fn set_prompt(&mut self, prompt: &str, options: &[&str]) {
        let next_options: Vec<String> = options.iter().map(|opt| (*opt).to_owned()).collect();
        let prompt_changed = self.active_prompt != prompt;
        self.active_prompt = prompt.to_owned();
        self.active_options = next_options;
        if prompt_changed && !prompt.is_empty() {
            let line = if self.active_options.is_empty() {
                prompt.to_owned()
            } else {
                format!("{prompt} [{}]", self.active_options.join("/"))
            };
            self.append_prompt(line);
        }
    }

    /// Clear the active prompt, options, and relative-coordinate anchor.
    pub fn reset_interaction(&mut self) {
        self.active_prompt.clear();
        self.active_options.clear();
        self.last_point = None;
    }

    /// Read the active prompt string; example: `state.active_prompt()`.
    pub fn active_prompt(&self) -> &str {
        &self.active_prompt
    }

    /// Read the active prompt's clickable keyword options; example: `state.active_options()`.
    pub fn active_options(&self) -> &[String] {
        &self.active_options
    }

    /// Set the active multi-key chord prefix indicator; example: `state.set_chord_prefix("C")`.
    pub fn set_chord_prefix(&mut self, prefix: &str) {
        self.active_chord_prefix = prefix.to_owned();
    }

    /// Read the active multi-key chord prefix indicator; example: `state.chord_prefix()`.
    pub fn chord_prefix(&self) -> &str {
        &self.active_chord_prefix
    }

    /// Request one-shot keyboard focus on the Command Bar input (e.g. on Escape).
    pub fn request_focus(&mut self) {
        self.focus_request_seq = self.focus_request_seq.saturating_add(1);
    }

    /// Read the monotonic focus request counter.
    pub fn focus_request_seq(&self) -> u64 {
        self.focus_request_seq
    }

    /// Hand a bare typed character to the Command Bar and focus it (Go `BeginCommandTyping`).
    pub fn begin_typing(&mut self, seed: &str) {
        if seed.is_empty() {
            return;
        }
        self.focus_request_seq = self.focus_request_seq.saturating_add(1);
        self.type_seed_seq = self.type_seed_seq.saturating_add(1);
        self.type_seed = seed.to_owned();
    }

    /// Read the latest typing seed sequence and text, if any.
    pub fn type_seed(&self) -> Option<(u64, &str)> {
        (self.type_seed_seq > 0 && !self.type_seed.is_empty())
            .then_some((self.type_seed_seq, self.type_seed.as_str()))
    }

    /// Request toggling the Command Bar's visibility (`Ctrl+9` / `COMMANDLINE`).
    pub fn request_toggle(&mut self) {
        self.toggle_request_seq = self.toggle_request_seq.saturating_add(1);
    }

    /// Read the monotonic visibility toggle request counter.
    pub fn toggle_request_seq(&self) -> u64 {
        self.toggle_request_seq
    }

    /// Resolve a potentially relative (`@`) coordinate against the last point and record it.
    /// Example: `state.resolve_relative(coord)`.
    pub fn resolve_relative(&mut self, coord: CommandCoord) -> CommandCoord {
        let abs = if coord.relative
            && let Some(prev) = self.last_point
        {
            CommandCoord {
                x: prev.x + coord.x,
                y: prev.y + coord.y,
                z: prev.z + coord.z,
                relative: false,
                has_z: coord.has_z || prev.has_z,
            }
        } else {
            CommandCoord {
                relative: false,
                ..coord
            }
        };
        self.last_point = Some(abs);
        abs
    }

    /// Record an absolute point picked in the viewport as the anchor for `@relative` typing.
    pub fn record_anchor_point(&mut self, x: f64, y: f64, z: f64, has_z: bool) {
        self.last_point = Some(CommandCoord {
            x,
            y,
            z,
            relative: false,
            has_z,
        });
    }

    /// Parse one raw token for an active tool using its keyword options, coordinates, or values.
    pub fn parse_step_token(&mut self, raw: &str, options: &[&str]) -> Option<CommandToken> {
        if let Some(kw) = match_keyword(raw, options) {
            return Some(CommandToken::Keyword(kw.to_owned()));
        }
        if let Some(coord) = parse_coord(raw) {
            return Some(CommandToken::Coord(self.resolve_relative(coord)));
        }
        parse_distance(raw).map(CommandToken::Value)
    }

    /// Classify a submitted input line given whether a command-driven tool is currently active.
    pub fn classify_submission(
        &mut self,
        line: &str,
        tool_active: bool,
        options: &[&str],
    ) -> CommandSubmission {
        let trimmed = line.trim();
        if tool_active {
            return self.classify_tool_submission(trimmed, options);
        }
        let tokens = super::tokenize_line(trimmed);
        let Some((&first, rest)) = tokens.split_first() else {
            return self.repeat_last_command();
        };
        if let Some(handled) = self.try_handle_builtin(trimmed, first, rest) {
            return handled;
        }
        self.start_parsed_command(trimmed, first, rest)
    }

    fn start_parsed_command(
        &mut self,
        trimmed: &str,
        first: &str,
        rest: &[&str],
    ) -> CommandSubmission {
        self.append_echo(trimmed);
        self.scrollback.record_command(first);
        CommandSubmission::StartCommand {
            word: first.to_owned(),
            inline: rest.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn classify_tool_submission(&mut self, trimmed: &str, options: &[&str]) -> CommandSubmission {
        if trimmed.is_empty() {
            return CommandSubmission::FinishActiveTool;
        }
        self.append_echo(trimmed);
        match self.parse_step_token(trimmed, options) {
            Some(tok) => CommandSubmission::ActiveToolToken(tok),
            None => CommandSubmission::UnrecognizedToken(trimmed.to_owned()),
        }
    }

    fn repeat_last_command(&mut self) -> CommandSubmission {
        let Some(last) = self.scrollback.last_command().map(str::to_owned) else {
            return CommandSubmission::Empty;
        };
        self.append_echo(&last);
        CommandSubmission::StartCommand {
            word: last,
            inline: Vec::new(),
        }
    }

    fn try_handle_builtin(
        &mut self,
        trimmed: &str,
        first: &str,
        rest: &[&str],
    ) -> Option<CommandSubmission> {
        if first.eq_ignore_ascii_case("CLEAR") && rest.is_empty() {
            self.scrollback.clear();
            return Some(CommandSubmission::HandledLocally);
        }
        if first.eq_ignore_ascii_case("HELP") {
            self.print_help(trimmed, rest.first().copied());
            return Some(CommandSubmission::HandledLocally);
        }
        if first.eq_ignore_ascii_case("HISTORY") && rest.is_empty() {
            self.print_history(trimmed);
            return Some(CommandSubmission::HandledLocally);
        }
        None
    }

    fn print_help(&mut self, trimmed: &str, query: Option<&str>) {
        self.append_echo(trimmed);
        for line in super::CommandVocabulary::default_vocabulary().help_lines(query) {
            self.append_info(line);
        }
    }

    fn print_history(&mut self, trimmed: &str) {
        self.append_echo(trimmed);
        let entries: Vec<String> = self
            .scrollback
            .history()
            .iter()
            .enumerate()
            .map(|(i, cmd)| format!("{}: {cmd}", i + 1))
            .collect();
        if entries.is_empty() {
            self.append_info("Command history is empty.");
        } else {
            for entry in entries {
                self.append_info(entry);
            }
        }
    }
}
