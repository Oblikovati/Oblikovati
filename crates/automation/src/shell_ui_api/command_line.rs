// SPDX-License-Identifier: GPL-2.0-only
//! Headless `commandLine.submit` REPL backed by `oblikovati_model::cmdline` (ADR-0037).

use oblikovati_api::{
    types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART},
    wire::CommandLineResult,
};
use oblikovati_model::{
    cmdline::{CommandSubmission, CommandVocabulary, CommandWindowState},
    keymap::Keymap,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Headless Command Window REPL state for `FileHost`'s `commandLine.submit` route.
#[derive(Default)]
pub(crate) struct CommandLineState {
    window: CommandWindowState,
}

impl CommandLineState {
    /// Submit one command line through the canonical vocabulary and optional session keymap.
    pub(crate) fn submit<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        keymap: Option<&Keymap>,
        line: &str,
    ) -> CommandLineResult {
        let before = self.window.scrollback().lines().len();
        let mut error = String::new();

        match self.window.classify_submission(line, false, &[]) {
            CommandSubmission::Empty => {
                return CommandLineResult {
                    output: None,
                    prompt: prompt_text(&self.window),
                    awaiting: false,
                    error,
                };
            }
            CommandSubmission::HandledLocally => {}
            CommandSubmission::StartCommand { word, inline } => {
                if word.eq_ignore_ascii_case("STATUS") && inline.is_empty() {
                    self.record_status(files);
                } else if word.chars().count() < 2 {
                    error = format!(
                        "unknown command {word:?} (typed commands require at least 2 characters)"
                    );
                    self.window.append_error(&error);
                } else if let Some((canonical, action_id)) = resolve_command(keymap, &word) {
                    error = self.execute_resolved(files, &canonical, &action_id, &inline);
                } else {
                    error = format!("unknown command {word:?}");
                    self.window.append_error(&error);
                }
            }
            CommandSubmission::ActiveToolToken(_)
            | CommandSubmission::FinishActiveTool
            | CommandSubmission::UnrecognizedToken(_) => {}
        }

        let added = newly_added_lines(&self.window, before);
        CommandLineResult {
            output: (!added.is_empty()).then_some(added),
            prompt: prompt_text(&self.window),
            awaiting: !self.window.active_prompt().is_empty(),
            error,
        }
    }

    fn record_status<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
    ) {
        let open_count = files.workspace().documents().len();
        let active = files.workspace().active_document().map(|id| {
            let label = match files.document_type(id).ok() {
                Some(DOCUMENT_PART) => "part",
                Some(DOCUMENT_ASSEMBLY) => "assembly",
                Some(DOCUMENT_DRAWING) => "drawing",
                _ => "unknown",
            };
            format!("doc {id} ({label})")
        });
        let summary = match active {
            Some(desc) => format!("Open documents: {open_count}; active: {desc}."),
            None => format!("Open documents: {open_count}; no active document."),
        };
        self.window.append_info(summary);
    }

    fn execute_resolved<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        canonical: &str,
        action_id: &str,
        inline: &[String],
    ) -> String {
        match action_id {
            "edit.undo" => self.run_history_step(files, true),
            "edit.redo" => self.run_history_step(files, false),
            _ => {
                let msg = if inline.is_empty() {
                    format!("Command {canonical} ({action_id}).")
                } else {
                    format!("Command {canonical} ({action_id}): {}.", inline.join(" "))
                };
                self.window.append_info(msg);
                String::new()
            }
        }
    }

    fn run_history_step<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        undo: bool,
    ) -> String {
        let label = if undo { "undo" } else { "redo" };
        let Some(id) = files.workspace().active_document() else {
            let msg = format!("cannot {label}: no active document");
            self.window.append_error(&msg);
            return msg;
        };
        let outcome = files
            .commands(id)
            .map_err(|err| err.to_string())
            .and_then(|mut cmds| {
                if undo {
                    cmds.undo().map_err(|err| err.to_string())
                } else {
                    cmds.redo().map_err(|err| err.to_string())
                }
            });
        match outcome {
            Ok(_) => {
                self.window.append_info(if undo {
                    "Undid last change."
                } else {
                    "Redid last change."
                });
                String::new()
            }
            Err(err) => {
                let msg = format!("cannot {label}: {err}");
                self.window.append_error(&msg);
                msg
            }
        }
    }
}

fn resolve_command(keymap: Option<&Keymap>, word: &str) -> Option<(String, String)> {
    let vocab = CommandVocabulary::default_vocabulary();
    if let Some(km) = keymap
        && let Some(action_id) = km.resolve_command_word(word)
    {
        let canonical = vocab
            .by_action_id(action_id)
            .map(|spec| spec.canonical.to_owned())
            .unwrap_or_else(|| word.to_ascii_uppercase());
        return Some((canonical, action_id.to_owned()));
    }
    if let Some(spec) = vocab.resolve(word) {
        return Some((spec.canonical.to_owned(), spec.action_id.to_owned()));
    }
    if keymap.is_none()
        && let Some(action_id) = Keymap::desktop_defaults().resolve_command_word(word)
    {
        return Some((word.to_ascii_uppercase(), action_id.to_owned()));
    }
    None
}

fn prompt_text(window: &CommandWindowState) -> String {
    let active = window.active_prompt();
    if active.is_empty() {
        "Command:".into()
    } else {
        active.to_owned()
    }
}

fn newly_added_lines(window: &CommandWindowState, before: usize) -> Vec<String> {
    let lines = window.scrollback().lines();
    if before >= lines.len() {
        return Vec::new();
    }
    lines[before..]
        .iter()
        .map(|line| line.text.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::wire::TransactionEventPayload;
    use oblikovati_model::{
        history::DocumentSnapshot,
        identity::{IdentityRegistration, SystemGuidSource},
    };
    use oblikovati_persistence::file_access::MemoryDocumentFiles;
    use oblikovati_persistence::package::DocumentPackage;
    use std::path::Path;

    struct NoopObserver;
    impl TransactionObserver for NoopObserver {
        fn before(
            &mut self,
            _: &TransactionEventPayload,
            _: &DocumentSnapshot,
        ) -> Result<(), String> {
            Ok(())
        }
        fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
        fn changed(&mut self, _: u64, _: u64) {}
    }
    impl WorkspaceObserver for NoopObserver {
        fn interest_client_present(&self, _: &str) -> bool {
            false
        }
        fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
        fn created(&mut self, _: u64, _: IdentityRegistration) {}
        fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
        fn before_open(&mut self, _: &Path) -> Result<(), String> {
            Ok(())
        }
        fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
            Ok(())
        }
        fn saved(&mut self, _: u64) {}
        fn opened(&mut self, _: u64, _: IdentityRegistration) {}
        fn activated(&mut self, _: u64) {}
        fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
            Ok(())
        }
        fn closed(&mut self, _: u64, _: Option<u64>) {}
    }

    fn test_workspace() -> FileWorkspace<NoopObserver, NoopObserver, MemoryDocumentFiles> {
        let mut files = FileWorkspace::new(NoopObserver, MemoryDocumentFiles::default());
        let mut guids = SystemGuidSource;
        let _ = files
            .create(
                Path::new("/tmp/cmdline-test.ipt"),
                DocumentPackage::empty(DOCUMENT_PART, "CmdLinePart"),
                NoopObserver,
                "test",
                &mut guids,
            )
            .expect("create part");
        files
    }

    #[test]
    fn submits_help_status_manual_surfacing_and_errors() {
        let mut files = test_workspace();
        let mut repl = CommandLineState::default();

        let help = repl.submit(&mut files, None, "help");
        assert!(help.error.is_empty());
        assert!(help.output.as_ref().is_some_and(|lines| lines.len() >= 2));

        let extrude_help = repl.submit(&mut files, None, "HELP EXTRUDE");
        assert!(extrude_help.error.is_empty());
        assert!(
            extrude_help
                .output
                .as_ref()
                .is_some_and(|lines| lines.iter().any(|l| l.contains("EXTRUDE")))
        );

        let surfacing = repl.submit(&mut files, None, "SURFSKIN");
        assert!(surfacing.error.is_empty());
        assert!(
            surfacing
                .output
                .as_ref()
                .is_some_and(|lines| lines.iter().any(|l| l.contains("Surface.Skin")))
        );

        // Empty submit repeats the last command (SURFSKIN).
        let repeat = repl.submit(&mut files, None, "");
        assert!(repeat.error.is_empty());
        assert!(
            repeat
                .output
                .as_ref()
                .is_some_and(|lines| lines.iter().any(|l| l.contains("Surface.Skin")))
        );

        let single = repl.submit(&mut files, None, "L");
        assert!(single.error.contains("at least 2 characters"));

        let unknown = repl.submit(&mut files, None, "NO_SUCH_CMD");
        assert!(unknown.error.contains("unknown command"));

        let status = repl.submit(&mut files, None, "STATUS");
        assert!(status.error.is_empty());
        assert!(
            status
                .output
                .as_ref()
                .is_some_and(|lines| lines.iter().any(|l| l.contains("Open documents: 1")))
        );

        let cleared = repl.submit(&mut files, None, "CLEAR");
        assert!(cleared.error.is_empty());
        assert!(cleared.output.is_none());
    }

    #[test]
    fn resolves_custom_keymap_aliases() {
        let mut files = test_workspace();
        let mut repl = CommandLineState::default();
        let mut km = Keymap::desktop_defaults();
        km.set_alias("Create.Extrude", "MYEX").expect("set alias");

        let result = repl.submit(&mut files, Some(&km), "MYEX");
        assert!(result.error.is_empty());
        assert!(
            result
                .output
                .as_ref()
                .is_some_and(|lines| lines.iter().any(|l| l.contains("Create.Extrude")))
        );
    }
}
