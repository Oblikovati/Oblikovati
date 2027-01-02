// SPDX-License-Identifier: GPL-2.0-only
//! Headless Command Bar REPL serving `METHOD_COMMAND_LINE_SUBMIT` over `CommandCatalog` and `InteractiveTool`.

use crate::{
    catalog::CommandCatalog,
    cmdline::{
        CommandScrollback, CommandSeverity, CommandToken, CommandWindowState, WorkingFrame,
        match_keyword, parse_coord, parse_distance, tokenize_line,
    },
    panel::PanelValue,
    tool::{InteractiveTool, ToolPick, ToolStepOutcome},
};
use oblikovati_api::wire::{CommandLineResult, SubmitCommandLineArgs};
use std::collections::BTreeMap;

/// Factory creating a fresh [`InteractiveTool`] instance for one canonical command ID.
pub type ToolFactory = Box<dyn Fn() -> Box<dyn InteractiveTool>>;

/// Headless Command Window REPL driving interactive tools, inline token sequences,
/// Enter-to-repeat, Escape cancel/focus restoration, autocomplete, and bounded scrollback.
pub struct CommandRepl {
    catalog: CommandCatalog,
    window: CommandWindowState,
    factories: BTreeMap<String, ToolFactory>,
    active_tool: Option<Box<dyn InteractiveTool>>,
    pending_commit: Option<Box<dyn InteractiveTool>>,
    last_command: Option<String>,
    command_bar_focused: bool,
    working_frame: Option<WorkingFrame>,
}

impl CommandRepl {
    /// Construct a REPL backed by a [`CommandCatalog`].
    pub fn new(catalog: CommandCatalog) -> Self {
        Self {
            catalog,
            window: CommandWindowState::default(),
            factories: BTreeMap::new(),
            active_tool: None,
            pending_commit: None,
            last_command: None,
            command_bar_focused: true,
            working_frame: None,
        }
    }

    /// The axes of the coordinates that the user types: an origin in the unit of the typed numbers
    /// and three unit axes. `None` is for the axes of the model.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// let axes = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];
    /// repl.set_working_frame(Some(([5.0, 0.0, 0.0], axes)));
    /// ```
    pub fn set_working_frame(&mut self, frame: Option<([f64; 3], [[f64; 3]; 3])>) {
        self.working_frame = frame.map(|(origin, axes)| WorkingFrame { origin, axes });
    }

    /// Return a shared reference to the command catalog.
    pub fn catalog(&self) -> &CommandCatalog {
        &self.catalog
    }

    /// Return a mutable reference to the command catalog.
    pub fn catalog_mut(&mut self) -> &mut CommandCatalog {
        &mut self.catalog
    }

    /// Return the command window scrollback buffer.
    pub fn scrollback(&self) -> &CommandScrollback {
        self.window.scrollback()
    }

    /// Change the Command Window: its lines, its prompt, and its focus request.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// repl.window_mut().append_info("Saved part1");
    /// assert_eq!(repl.scrollback().len(), 1);
    /// ```
    pub fn window_mut(&mut self) -> &mut CommandWindowState {
        &mut self.window
    }

    /// Tell if a tool is registered for `command_id`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// assert!(!CommandRepl::new(CommandCatalog::new()).has_tool("Edit.Undo"));
    /// ```
    pub fn has_tool(&self, command_id: &str) -> bool {
        self.factories.contains_key(command_id)
    }

    /// Return a shared reference to the currently active interactive tool, if any.
    pub fn active_tool(&self) -> Option<&dyn InteractiveTool> {
        self.active_tool.as_deref()
    }

    /// Return a mutable reference to the currently active interactive tool, if any.
    pub fn active_tool_mut(&mut self) -> Option<&mut (dyn InteractiveTool + 'static)> {
        self.active_tool.as_deref_mut()
    }

    /// Install a Create or hydrated Edit [`InteractiveTool`] as the single authoritative active tool.
    pub fn install_tool(&mut self, tool: Box<dyn InteractiveTool>) -> CommandLineResult {
        let mut output = Vec::new();
        let command_id = tool.command_id().to_owned();
        let prompt = tool.prompt().to_owned();
        self.last_command = Some(command_id.clone());
        self.window.scrollback_mut().record_command(&command_id);
        self.push_entry(CommandSeverity::Prompt, &prompt, &mut output);
        self.active_tool = Some(tool);
        self.pending_commit = None;
        self.result(output, String::new())
    }

    /// Take the currently active [`InteractiveTool`] out for transactional commit.
    pub fn take_active_tool(&mut self) -> Option<Box<dyn InteractiveTool>> {
        self.active_tool.take()
    }

    /// Restore an [`InteractiveTool`] after a rejected commit or `Apply` keep-open commit.
    pub fn restore_active_tool(&mut self, tool: Box<dyn InteractiveTool>) {
        self.active_tool = Some(tool);
    }

    /// Take a tool that transitioned to [`ToolStepOutcome::Committed`] during `submit`.
    pub fn take_pending_commit(&mut self) -> Option<Box<dyn InteractiveTool>> {
        self.pending_commit.take()
    }

    /// Forward one Property Panel field edit to the single active tool and log feedback.
    pub fn apply_panel_edit(&mut self, field_id: &str, value: PanelValue) -> CommandLineResult {
        let mut output = Vec::new();
        let Some(mut tool) = self.active_tool.take() else {
            return self.error_result("no active interactive tool", output);
        };
        let outcome = tool.on_panel_edit(field_id, value);
        self.apply_outcome(tool, outcome, &mut output)
    }

    /// Forward one viewport pick to the single active tool and log feedback.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl, ToolPick};
    /// let mut repl = CommandRepl::new(CommandCatalog::default());
    /// let refused = repl.apply_viewport_pick(ToolPick::Point2D([1.0, 2.0]));
    /// assert_eq!(refused.error, "no active interactive tool");
    /// ```
    pub fn apply_viewport_pick(&mut self, pick: ToolPick) -> CommandLineResult {
        let mut output = Vec::new();
        let Some(mut tool) = self.active_tool.take() else {
            return self.error_result("no active interactive tool", output);
        };
        let outcome = tool.on_viewport_pick(pick);
        self.apply_outcome(tool, outcome, &mut output)
    }

    /// Record a committed domain mutation message in scrollback and restore Command Bar focus.
    pub fn record_commit_message(&mut self, message: &str) {
        self.window
            .scrollback_mut()
            .append(message, CommandSeverity::Info);
        self.command_bar_focused = true;
    }

    /// Record a rejected domain commit error in scrollback.
    pub fn record_rejection(&mut self, reason: &str) {
        self.window
            .scrollback_mut()
            .append(reason, CommandSeverity::Error);
    }

    /// Report whether the command bar currently holds keyboard focus.
    pub fn is_command_bar_focused(&self) -> bool {
        self.command_bar_focused
    }

    /// Register a tool factory for one canonical command ID (e.g. `"Sketch.Line"`).
    pub fn register_tool_factory<F>(&mut self, command_id: impl Into<String>, factory: F)
    where
        F: Fn() -> Box<dyn InteractiveTool> + 'static,
    {
        self.factories.insert(command_id.into(), Box::new(factory));
    }

    /// Return autocomplete command suggestions matching a typed prefix.
    pub fn autocomplete(&self, prefix: &str) -> Vec<String> {
        let q = prefix.trim().to_ascii_lowercase();
        let mut results = Vec::new();
        for info in self.catalog.list().commands.unwrap_or_default() {
            let matches = q.is_empty()
                || info.display_name.to_ascii_lowercase().starts_with(&q)
                || info.id.to_ascii_lowercase().starts_with(&q)
                || (!info.alias.is_empty() && info.alias.to_ascii_lowercase().starts_with(&q));
            if matches {
                results.push(info.id);
            }
        }
        results
    }

    /// Serve `METHOD_COMMAND_LINE_SUBMIT` for one Command Window input line.
    pub fn submit(&mut self, args: &SubmitCommandLineArgs) -> CommandLineResult {
        let trimmed = args.line.trim();
        let mut output = Vec::new();
        if trimmed.is_empty() {
            return self.handle_empty_enter(output);
        }
        self.push_entry(CommandSeverity::Echo, trimmed, &mut output);
        let tokens = tokenize_line(trimmed);
        if self.active_tool.is_none() {
            return self.start_from_tokens(&tokens, output);
        }
        self.feed_tokens(&tokens, output)
    }

    /// Refuse `line` before it starts a command.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// assert_eq!(repl.refuse("REC", "the alias is off").error, "the alias is off");
    /// ```
    pub fn refuse(&mut self, line: &str, reason: &str) -> CommandLineResult {
        let mut output = Vec::new();
        self.push_entry(CommandSeverity::Echo, line, &mut output);
        self.error_result(reason, output)
    }

    /// Handle `Escape`: step back or cancel the active tool and return focus to the Command Bar.
    pub fn escape(&mut self) -> CommandLineResult {
        let mut output = Vec::new();
        self.command_bar_focused = true;
        let Some(mut tool) = self.active_tool.take() else {
            return self.result(output, String::new());
        };
        let outcome = tool.on_escape();
        self.apply_outcome(tool, outcome, &mut output)
    }

    fn handle_empty_enter(&mut self, mut output: Vec<String>) -> CommandLineResult {
        if let Some(mut tool) = self.active_tool.take() {
            let outcome = tool.on_enter();
            return self.apply_outcome(tool, outcome, &mut output);
        }
        let Some(last) = self.last_command.clone() else {
            return self.result(output, String::new());
        };
        self.activate_command(&last, &mut output)
    }

    fn start_from_tokens(&mut self, tokens: &[&str], mut output: Vec<String>) -> CommandLineResult {
        let Some(&word) = tokens.first() else {
            return self.error_result("expected a command word or alias", output);
        };
        let Some(desc) = self.catalog.resolve_id_or_alias(word).cloned() else {
            return self.error_result(&format!("unknown command {word:?}"), output);
        };
        if !desc.is_enabled_for(&self.catalog.catalog_state()) {
            return self.error_result(&format!("command {:?} is disabled", desc.id), output);
        }
        let start = self.activate_command(&desc.id, &mut output);
        if !start.error.is_empty() || tokens.len() == 1 {
            return start;
        }
        self.feed_tokens(&tokens[1..], output)
    }

    fn activate_command(&mut self, command_id: &str, out: &mut Vec<String>) -> CommandLineResult {
        self.last_command = Some(command_id.to_owned());
        self.window.scrollback_mut().record_command(command_id);
        let Some(factory) = self.factories.get(command_id) else {
            let reason = format!(
                "command {command_id:?} is not available: expected a command that has a tool"
            );
            return self.error_result(&reason, out.clone());
        };
        let tool = factory();
        let prompt = tool.prompt().to_owned();
        self.push_entry(CommandSeverity::Prompt, &prompt, out);
        self.active_tool = Some(tool);
        self.result(out.clone(), String::new())
    }

    fn feed_tokens(&mut self, tokens: &[&str], mut output: Vec<String>) -> CommandLineResult {
        for &raw in tokens {
            let Some(mut tool) = self.active_tool.take() else {
                break;
            };
            let parsed = parse_tool_token(raw, tool.options());
            let parsed = match self.working_frame {
                Some(frame) => frame.token_to_model(parsed),
                None => parsed,
            };
            let outcome = tool.on_command_token(&parsed);
            let res = self.apply_outcome(tool, outcome, &mut output);
            if !res.error.is_empty() || !res.awaiting {
                return res;
            }
        }
        self.result(output, String::new())
    }

    fn apply_outcome(
        &mut self,
        tool: Box<dyn InteractiveTool>,
        outcome: ToolStepOutcome,
        out: &mut Vec<String>,
    ) -> CommandLineResult {
        match outcome {
            ToolStepOutcome::Continue { prompt, message } => {
                self.continue_tool(tool, prompt, message, out)
            }
            ToolStepOutcome::Committed { message } => {
                self.pending_commit = Some(tool);
                self.finish_tool(CommandSeverity::Info, &message, out)
            }
            ToolStepOutcome::Cancelled { message } => {
                self.finish_tool(CommandSeverity::Warning, &message, out)
            }
            ToolStepOutcome::Rejected { reason } => self.reject_tool(tool, &reason, out),
        }
    }

    fn reject_tool(
        &mut self,
        tool: Box<dyn InteractiveTool>,
        reason: &str,
        out: &[String],
    ) -> CommandLineResult {
        self.active_tool = Some(tool);
        self.error_result(reason, out.to_vec())
    }

    fn continue_tool(
        &mut self,
        tool: Box<dyn InteractiveTool>,
        prompt: String,
        message: Option<String>,
        output: &mut Vec<String>,
    ) -> CommandLineResult {
        if let Some(msg) = message {
            self.push_entry(CommandSeverity::Info, &msg, output);
        }
        self.push_entry(CommandSeverity::Prompt, &prompt, output);
        self.active_tool = Some(tool);
        self.result(output.clone(), String::new())
    }

    fn finish_tool(
        &mut self,
        severity: CommandSeverity,
        message: &str,
        output: &mut Vec<String>,
    ) -> CommandLineResult {
        self.push_entry(severity, message, output);
        self.command_bar_focused = true;
        self.result(output.clone(), String::new())
    }

    fn push_entry(&mut self, severity: CommandSeverity, text: &str, output: &mut Vec<String>) {
        self.window.scrollback_mut().append(text, severity);
        output.push(text.to_owned());
    }

    fn error_result(&mut self, error: &str, mut output: Vec<String>) -> CommandLineResult {
        self.push_entry(CommandSeverity::Error, error, &mut output);
        self.result(output, error.to_owned())
    }

    fn result(&self, output: Vec<String>, error: String) -> CommandLineResult {
        let prompt = self
            .active_tool
            .as_ref()
            .map_or_else(String::new, |tool| tool.prompt().to_owned());
        CommandLineResult {
            output: (!output.is_empty()).then_some(output),
            prompt,
            awaiting: self.active_tool.is_some(),
            error,
        }
    }
}

fn parse_tool_token(raw: &str, options: &[&str]) -> CommandToken {
    if let Some(coord) = parse_coord(raw) {
        return CommandToken::Coord(coord);
    }
    if let Some(value) = parse_distance(raw) {
        return CommandToken::Value(value);
    }
    if let Some(matched) = match_keyword(raw, options) {
        return CommandToken::Keyword(matched.to_owned());
    }
    CommandToken::Keyword(raw.to_owned())
}
