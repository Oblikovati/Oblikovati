// SPDX-License-Identifier: GPL-2.0-only
//! Modal prompts and answer resolution for guarded document close and application exit.
use super::{
    CloseAnswer, CloseOutcome, ClosePrompt, EXIT_ENVIRONMENT, SAVE_CHANGES, answer, document_name,
    other_edited_documents,
};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::frequency_list;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};

fn exit_environment_message(leaving_for_save: bool) -> &'static str {
    if leaving_for_save {
        "The current environment must be exited before saving."
    } else {
        "Exit the sketch environment and continue?"
    }
}

impl ClosePrompt {
    pub(super) fn exit_environment_prompt(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        outcome: &mut CloseOutcome,
    ) {
        if std::mem::take(&mut self.opening_exit) {
            ui.open_popup(EXIT_ENVIRONMENT);
        }
        let Some(_prompt) = ui.modal_dialog(EXIT_ENVIRONMENT) else {
            return;
        };
        self.draw_exit_environment_body(ui, state, outcome);
    }

    fn draw_exit_environment_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        outcome: &mut CloseOutcome,
    ) {
        let msg = exit_environment_message(self.leaving_for_save);
        self.begin_semantics(ui, EXIT_ENVIRONMENT, msg.into());
        ui.plain_text(msg);
        let actions = frequency_list(ui, state, ApplicationPrompt::ExitEnvironment);
        outcome.actions.extend(actions);
        self.finish_exit_environment_buttons(ui, outcome);
    }

    fn finish_exit_environment_buttons(&mut self, ui: &Ui, outcome: &mut CloseOutcome) {
        use crate::GuiClosePromptChoice as C;
        let choice = self.accessible_choice.take();
        let accepted =
            self.prompt_button(ui, "OK", C::ContinueSketch) || choice == Some(C::ContinueSketch);
        ui.same_line();
        let cancelled = self.prompt_button(ui, "Cancel", C::Cancel)
            || choice == Some(C::Cancel)
            || self.escape.pressed(ui);
        if accepted {
            self.accept_exit_environment(outcome);
        } else if cancelled {
            self.leaving.clear();
            self.leaving_for_save = false;
        }
        if accepted || cancelled {
            self.accessible_prompt = None;
            ui.close_current_popup();
        }
    }

    fn accept_exit_environment(&mut self, outcome: &mut CloseOutcome) {
        let held = std::mem::take(&mut self.leaving);
        if std::mem::take(&mut self.leaving_for_save) {
            outcome.actions.push(GuiShellAction::FinishSketch);
            outcome.actions.push(GuiShellAction::Save);
        } else {
            self.leave_sketch(held, outcome);
        }
    }

    pub(super) fn save_changes_prompt(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        outcome: &mut CloseOutcome,
    ) {
        let Some(&id) = self.asking.first() else {
            return;
        };
        if std::mem::take(&mut self.opening_save) {
            ui.open_popup(SAVE_CHANGES);
        }
        let Some(_prompt) = ui.modal_dialog(SAVE_CHANGES) else {
            return;
        };
        self.draw_save_changes_body(ui, state, id, outcome);
    }

    fn draw_save_changes_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        id: u64,
        outcome: &mut CloseOutcome,
    ) {
        let msg = format!(
            "Save changes to {} before closing?",
            document_name(state, id)
        );
        self.begin_semantics(ui, SAVE_CHANGES, msg.clone());
        ui.plain_text(msg);
        self.show_shared_exit_documents(ui, state, id);
        let freq = frequency_list(ui, state, ApplicationPrompt::SaveChanges);
        outcome.actions.extend(freq);
        if let Some(choice) = self.save_changes_buttons(ui) {
            self.finish_save_changes_choice(ui, state, choice, outcome);
        }
    }

    fn finish_save_changes_choice(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        choice: CloseAnswer,
        outcome: &mut CloseOutcome,
    ) {
        self.resolve(state, choice, outcome);
        self.opening_save = !self.asking.is_empty();
        self.accessible_prompt = None;
        ui.close_current_popup();
    }

    fn show_shared_exit_documents(&self, ui: &Ui, state: &GuiCommandState, id: u64) {
        if !self.application_exit || state.prompts.save_changes != PromptFrequency::OncePerOperation
        {
            return;
        }
        let others = other_edited_documents(state, Some(id));
        if others.is_empty() {
            return;
        }
        ui.plain_text("This answer also applies to:");
        ui.child_window("##shared-exit-documents")
            .size([360., 80.])
            .border(true)
            .build(|| {
                for document in others {
                    ui.plain_text(document_name(state, document));
                }
            });
    }

    /// Once per operation, one answer covers every waiting document; Cancel always ends the operation.
    pub(super) fn resolve(
        &mut self,
        state: &GuiCommandState,
        choice: CloseAnswer,
        outcome: &mut CloseOutcome,
    ) {
        if self.application_exit {
            self.resolve_application_exit(state, choice);
        }
        let shared = state.prompts.save_changes == PromptFrequency::OncePerOperation;
        let count = if (shared && !self.application_exit) || choice == CloseAnswer::Keep {
            self.asking.len()
        } else {
            1
        };
        for id in self.asking.drain(..count) {
            answer(state, id, choice, outcome);
        }
    }

    fn resolve_application_exit(&mut self, state: &GuiCommandState, choice: CloseAnswer) {
        if choice == CloseAnswer::Keep {
            self.cancel_application_exit();
        } else {
            self.remember_shared_exit_answer(state, choice);
            self.exit_waiting = self.asking.first().copied();
            self.exit_advance = true;
        }
    }

    fn remember_shared_exit_answer(&mut self, state: &GuiCommandState, choice: CloseAnswer) {
        if state.prompts.save_changes != PromptFrequency::OncePerOperation {
            return;
        }
        let current = self.asking.first().copied();
        let documents = other_edited_documents(state, current);
        self.shared_exit_answer = Some((choice, documents));
    }
}
