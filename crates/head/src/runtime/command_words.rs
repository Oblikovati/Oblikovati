// SPDX-License-Identifier: GPL-2.0-only
//! Words of the Command Window that the workspace has no tool for (#4308).
//!
//! The command vocabulary is the contract of the Command Manual. A word starts the
//! tool of the workspace when that tool is for the same environment. All other words
//! start the same command as the ribbon.
use super::{DesktopRuntime, view_tools::TypedNumbers};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{CommandDescriptor, CommandVocabulary};
use oblikovati_workspace::DocumentFiles;

/// The tool of the workspace only refuses these commands, because the work is in this window.
const WINDOW_COMMANDS: [&str; 1] = ["Help.CheckForUpdates"];
const LOCAL_WORDS: [&str; 3] = ["HELP", "CLEAR", "HISTORY"];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn dispatch_wire_command_line_submit(
        &mut self,
        request: &[u8],
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        let method = oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT;
        let args: oblikovati_api::wire::SubmitCommandLineArgs =
            oblikovati_workspace::decode_wire_arguments(method, request)?;
        let reply = self.submit_repl_line(&args.line);
        self.sync_camera_from_workspace();
        oblikovati_workspace::encode_wire_reply(&reply)
    }

    /// Run one line of the Command Window; an alias of the user stands for its command.
    pub(super) fn submit_repl_line(&mut self, line: &str) -> CommandLineResult {
        match self.workspace.expand_alias(line) {
            Ok(line) => self.submit_expanded_line(&line),
            Err(reason) => {
                self.status_message.clone_from(&reason);
                self.workspace.repl_mut().refuse(line, &reason)
            }
        }
    }

    /// Run `line` when its word is not a tool of the workspace; `None` leaves the line to the tools.
    pub(super) fn try_command_word(&mut self, line: &str) -> Option<CommandLineResult> {
        if self.workspace.repl().active_tool().is_some() {
            return None;
        }
        let line = line.trim();
        let (word, arguments) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let shown = self.workspace.repl().scrollback().len();
        if let Some(error) = self.try_tool_numbers(line) {
            return Some(self.command_word_reply(shown, error));
        }
        if self.run_local_word(line, word) {
            return Some(self.command_word_reply(shown, String::new()));
        }
        let word = self.word_or_last_command(word)?;
        let command = self.command_without_tool(&word)?;
        Some(self.execute_command_word(line, &word, &command, arguments.trim(), shown))
    }

    /// An empty line starts the last command again.
    fn word_or_last_command(&self, word: &str) -> Option<String> {
        let word = match word {
            "" => self.workspace.repl().scrollback().last_command()?,
            word => word,
        };
        Some(word.to_owned())
    }

    /// Give the numbers of the line to the running tool. The text is the reason of a
    /// refusal; `None` leaves the line to the commands.
    fn try_tool_numbers(&mut self, line: &str) -> Option<String> {
        let error = match self.type_precision(line) {
            Some(error) => error,
            None => {
                let typed = self.numbers_for_tool(line)?;
                self.type_in_tool(&typed).err().unwrap_or_default()
            }
        };
        self.workspace.repl_mut().window_mut().append_echo(line);
        self.report_command_word(&error);
        Some(error)
    }

    fn numbers_for_tool(&self, line: &str) -> Option<TypedNumbers> {
        let of_view = self.frame.view_tools.typed(line);
        let of_body = || self.frame.direct_body_pick.typed(line);
        of_view
            .or_else(of_body)
            .or_else(|| self.frame.cv_moves.typed(line))
            .or_else(|| self.frame.cv_transform.typed(line))
            .or_else(|| self.frame.object_move.typed(line))
            .or_else(|| self.frame.object_pivot.typed(line))
            .or_else(|| self.frame.construction_vector.typed(line))
            .or_else(|| self.frame.construction_tool.typed(line))
    }

    fn type_in_tool(&mut self, typed: &TypedNumbers) -> Result<(), String> {
        if self.frame.cv_moves.is_running() {
            return self.type_in_cv_tool(typed);
        }
        if self.frame.cv_transform.is_running() {
            return self.type_in_transform(typed);
        }
        if self.frame.object_move.is_running() {
            return self.type_in_move_tool(typed);
        }
        match self.frame.direct_body_pick.is_running() {
            true => self.type_in_body_tool(typed),
            false => self.type_in_placing_tool(typed),
        }
    }

    /// The tools that place a pivot or a vector; the tools of the view are the last ones.
    fn type_in_placing_tool(&mut self, typed: &TypedNumbers) -> Result<(), String> {
        if self.frame.object_pivot.is_running() {
            return self.type_in_pivot_tool(typed);
        }
        if self.frame.construction_vector.is_running() {
            return self.type_in_vector_tool(typed);
        }
        match self.frame.construction_tool.is_running() {
            true => self.type_in_construction_tool(typed),
            false => self.type_in_view_tool(typed),
        }
    }

    fn execute_command_word(
        &mut self,
        line: &str,
        word: &str,
        command: &str,
        arguments: &str,
        shown: usize,
    ) -> CommandLineResult {
        let window = self.workspace.repl_mut().window_mut();
        window.append_echo(if line.is_empty() { word } else { line });
        window.scrollback_mut().record_command(word);
        let error = self
            .start_command_with(command, arguments)
            .err()
            .unwrap_or_default();
        self.report_command_word(&error);
        self.command_word_reply(shown, error)
    }

    fn run_local_word(&mut self, line: &str, word: &str) -> bool {
        if word.eq_ignore_ascii_case("STATUS") {
            self.report_status_word(line);
            return true;
        }
        if !LOCAL_WORDS
            .iter()
            .any(|name| word.eq_ignore_ascii_case(name))
        {
            return false;
        }
        let _ = self
            .workspace
            .repl_mut()
            .window_mut()
            .classify_submission(line, false, &[]);
        true
    }

    fn report_status_word(&mut self, line: &str) {
        let document = self
            .workspace
            .active_document_id()
            .map_or_else(|| "none".to_owned(), |id| id.to_string());
        let environment = self
            .workspace
            .repl()
            .catalog()
            .catalog_state()
            .active_environment;
        let window = self.workspace.repl_mut().window_mut();
        window.append_echo(line);
        window.append_info(format!(
            "Document: {document} | Environment: {environment:?}"
        ));
    }

    /// The command of `word` when no tool of the workspace is for the same environment.
    fn command_without_tool(&self, word: &str) -> Option<String> {
        let tool = self.workspace.repl().catalog().resolve_id_or_alias(word);
        if tool.is_some_and(|tool| WINDOW_COMMANDS.contains(&tool.id.as_str())) {
            return tool.map(|tool| tool.id.clone());
        }
        let Some(command) = CommandVocabulary::default_vocabulary().resolve(word) else {
            let key_command = self.key_command_without_tool(word);
            return key_command.or_else(|| self.choice_without_tool(tool?, word));
        };
        if let Some(tool) = tool.filter(|tool| self.replaces(tool, word, command.action_id)) {
            return Some(tool.id.clone());
        }
        let has_tool = tool.is_some_and(|tool| {
            environment_of(&tool.id) == environment_of(command.action_id)
                && self.workspace.repl().has_tool(&tool.id)
        });
        (!has_tool).then(|| command.action_id.to_owned())
    }

    /// A command that opens the panel of another command has a name, but no tool of its own.
    fn choice_without_tool(&self, command: &CommandDescriptor, word: &str) -> Option<String> {
        let repl = self.workspace.repl();
        let is_it = command.display_name.eq_ignore_ascii_case(word)
            && command.is_enabled_for(&repl.catalog().catalog_state())
            && !repl.has_tool(&command.id);
        is_it.then(|| command.id.clone())
    }

    /// Whether `word` is the full name of `tool` and the other command of this name cannot start
    /// now, as for a sketch tool when no sketch is open.
    fn replaces(&self, tool: &CommandDescriptor, word: &str, other: &str) -> bool {
        let catalog = self.workspace.repl().catalog();
        let state = catalog.catalog_state();
        let other = catalog.resolve_id_or_alias(other);
        tool.display_name.eq_ignore_ascii_case(word)
            && tool.is_enabled_for(&state)
            && other.is_some_and(|other| !other.is_enabled_for(&state))
    }

    /// An alias of the user can name each command that has a key, also one without a word.
    fn key_command_without_tool(&self, word: &str) -> Option<String> {
        let operations = self.workspace.router().search_operations(word);
        let mut commands = operations
            .into_iter()
            .map(|operation| &operation.command_id);
        let command = commands.find(|command| command.eq_ignore_ascii_case(word))?;
        (!self.workspace.repl().has_tool(command)).then(|| command.clone())
    }

    fn start_command_with(&mut self, command: &str, arguments: &str) -> Result<(), String> {
        self.start_command(command)?;
        if arguments.is_empty() {
            return Ok(());
        }
        if let Some(typed) = self.numbers_for_tool(arguments) {
            return self.type_in_tool(&typed);
        }
        if self.workspace.repl().active_tool().is_none() {
            return Err(format!(
                "{command}: expected no arguments, got {arguments:?}"
            ));
        }
        let reply = self.workspace.submit_command_line(arguments);
        if reply.error.is_empty() {
            Ok(())
        } else {
            Err(reply.error)
        }
    }

    fn report_command_word(&mut self, error: &str) {
        let status = self.status_message.clone();
        let window = self.workspace.repl_mut().window_mut();
        if error.is_empty() {
            window.append_info(status);
            return;
        }
        window.append_error(error);
        self.status_message = error.to_owned();
    }

    fn command_word_reply(&self, shown: usize, error: String) -> CommandLineResult {
        let tool = self.workspace.repl().active_tool();
        CommandLineResult {
            output: Some(self.workspace.repl().scrollback().texts_since(shown)),
            prompt: tool
                .map(|tool| tool.prompt().to_owned())
                .unwrap_or_default(),
            awaiting: tool.is_some(),
            error,
        }
    }
}

/// The environment that a command changes. The same word can name a drawing and a part command.
fn environment_of(command: &str) -> &str {
    let area = command.split('.').next().unwrap_or_default();
    match area {
        "Assemble" => "Assembly",
        "Assembly" | "Drawing" | "Sketch" | "Sketch3D" => area,
        _ => "Part",
    }
}
