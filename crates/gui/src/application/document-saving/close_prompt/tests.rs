// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::GuiDocumentStorage;
use oblikovati_model::application_prompts::PromptPreferences;
impl ClosePrompt {
    fn is_waiting(&self) -> bool {
        !self.asking.is_empty() || !self.leaving.is_empty()
    }
}
struct Row {
    id: u64,
    dirty: bool,
    edited: bool,
    path: Option<&'static str>,
}
fn state(rows: &[Row]) -> GuiCommandState {
    GuiCommandState {
        document: rows.first().map(|row| row.id),
        documents: rows
            .iter()
            .map(|row| DocumentInfo {
                id: row.id,
                name: format!("Part{}", row.id),
                dirty: row.dirty,
                visible: true,
                ..Default::default()
            })
            .collect(),
        document_storage: rows
            .iter()
            .map(|row| {
                let storage = GuiDocumentStorage {
                    path: row.path.map(str::to_string),
                    unsaved_edits: row.edited,
                };
                (row.id, storage)
            })
            .collect(),
        ..Default::default()
    }
}
const EDITED_NEW: fn(u64) -> Row = |id| Row {
    id,
    dirty: true,
    edited: true,
    path: None,
};
const EDITED_SAVED: fn(u64) -> Row = |id| Row {
    id,
    dirty: true,
    edited: true,
    path: Some("a.opd"),
};
const UNTOUCHED_NEW: fn(u64) -> Row = |id| Row {
    id,
    dirty: true,
    edited: false,
    path: None,
};
const CLEAN_SAVED: fn(u64) -> Row = |id| Row {
    id,
    dirty: false,
    edited: false,
    path: Some("a.opd"),
};

#[test]
fn application_close_prompts_for_edited_document_and_cancel_keeps_it() {
    let state = state(&[EDITED_NEW(1), CLEAN_SAVED(2)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&state, &mut actions, false);
    assert_eq!(prompt.asking, [1]);
    assert!(actions.is_empty());
    prompt.resolve(&state, CloseAnswer::Keep, &mut CloseOutcome::default());
    assert!(!prompt.application_exit && prompt.asking.is_empty());
    assert!(actions.is_empty());
}

#[test]
fn application_close_discards_only_confirmed_documents_then_exits() {
    let initial = state(&[EDITED_SAVED(1), EDITED_SAVED(2)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&initial, &mut actions, false);
    let mut outcome = CloseOutcome::default();
    prompt.resolve(&initial, CloseAnswer::Discard, &mut outcome);
    assert_eq!(outcome.actions, [close(1, true)]);
    let remaining = state(&[EDITED_SAVED(2)]);
    prompt.advance_application_exit(&remaining, &mut actions, false);
    assert_eq!(prompt.asking, [2]);
    prompt.resolve(
        &remaining,
        CloseAnswer::Discard,
        &mut CloseOutcome::default(),
    );
    prompt.advance_application_exit(&state(&[]), &mut actions, false);
    assert_eq!(actions, [GuiShellAction::Exit]);
}

#[test]
fn once_per_operation_discard_covers_each_edited_exit_document() {
    let mut initial = state(&[EDITED_SAVED(1), EDITED_SAVED(2)]);
    initial.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::OncePerOperation,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&initial, &mut actions, false);
    let mut outcome = CloseOutcome::default();
    prompt.resolve(&initial, CloseAnswer::Discard, &mut outcome);
    assert_eq!(outcome.actions, [close(1, true)]);
    let mut remaining = state(&[EDITED_SAVED(2)]);
    remaining.prompts = initial.prompts;
    prompt.advance_application_exit(&remaining, &mut actions, false);
    assert!(prompt.asking.is_empty());
    assert_eq!(actions, [close(2, true)]);
}

#[test]
fn once_per_operation_save_routes_each_document_through_its_save() {
    let mut initial = state(&[EDITED_SAVED(1), EDITED_SAVED(2)]);
    initial.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::OncePerOperation,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&initial, &mut actions, false);
    prompt.resolve(&initial, CloseAnswer::Save, &mut CloseOutcome::default());
    let mut remaining = state(&[EDITED_SAVED(2)]);
    remaining.prompts = initial.prompts;
    prompt.advance_application_exit(&remaining, &mut actions, false);
    prompt.intercept(&remaining, &mut actions);
    assert_eq!(actions, [GuiShellAction::Save, close(2, false)]);
    assert!(prompt.asking.is_empty());
    actions.clear();
    prompt.advance_application_exit(&remaining, &mut actions, false);
    assert!(!prompt.application_exit);
    assert!(actions.is_empty());
}

#[test]
fn shared_exit_answer_does_not_apply_to_a_later_edited_document() {
    let mut initial = state(&[EDITED_SAVED(1), CLEAN_SAVED(2)]);
    initial.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::OncePerOperation,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&initial, &mut actions, false);
    prompt.resolve(&initial, CloseAnswer::Discard, &mut CloseOutcome::default());
    let mut changed = state(&[EDITED_SAVED(2)]);
    changed.prompts = initial.prompts;
    prompt.advance_application_exit(&changed, &mut actions, false);
    assert_eq!(prompt.asking, [2]);
    assert!(actions.is_empty());
}

#[test]
fn cancelling_shared_first_save_keeps_the_other_document_open() {
    let mut initial = state(&[EDITED_SAVED(1), EDITED_NEW(2), EDITED_SAVED(3)]);
    initial.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::OncePerOperation,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&initial, &mut actions, false);
    prompt.resolve(&initial, CloseAnswer::Save, &mut CloseOutcome::default());
    let mut remaining = state(&[EDITED_NEW(2), EDITED_SAVED(3)]);
    remaining.prompts = initial.prompts;
    assert_eq!(
        prompt.advance_application_exit(&remaining, &mut actions, false),
        [2]
    );
    prompt.cancel_application_exit();
    prompt.resume_application_exit();
    assert!(
        prompt
            .advance_application_exit(&remaining, &mut actions, false)
            .is_empty()
    );
    assert!(actions.is_empty() && !prompt.application_exit);
}

#[test]
fn failed_save_cancels_application_exit_without_discarding() {
    let state = state(&[EDITED_SAVED(1)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&state, &mut actions, false);
    prompt.resolve(&state, CloseAnswer::Save, &mut CloseOutcome::default());
    prompt.advance_application_exit(&state, &mut actions, false);
    assert!(!prompt.application_exit && actions.is_empty());
}

#[test]
fn cancelled_first_save_ends_application_exit() {
    let state = state(&[EDITED_NEW(1)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&state, &mut actions, false);
    prompt.resolve(&state, CloseAnswer::Save, &mut CloseOutcome::default());
    prompt.advance_application_exit(&state, &mut actions, true);
    prompt.cancel_application_exit();
    assert!(!prompt.application_exit && actions.is_empty());
}

#[test]
fn repeated_application_close_does_not_duplicate_the_confirmation() {
    let state = state(&[EDITED_NEW(1)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&state, &mut actions, false);
    prompt.request_application_exit();
    prompt.advance_application_exit(&state, &mut actions, false);
    assert_eq!(prompt.asking, [1]);
    assert!(actions.is_empty());
}

#[test]
fn application_close_discards_an_untouched_new_part_without_prompt() {
    let initial = state(&[UNTOUCHED_NEW(1)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&initial, &mut actions, false);
    assert_eq!(actions, [close(1, true)]);
    actions.clear();
    prompt.advance_application_exit(&state(&[]), &mut actions, false);
    assert_eq!(actions, [GuiShellAction::Exit]);
}

#[test]
fn application_close_never_discards_an_open_transaction() {
    let mut state = state(&[UNTOUCHED_NEW(1)]);
    state.transaction_open = true;
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    prompt.advance_application_exit(&state, &mut actions, false);
    assert!(actions.is_empty());
    assert!(!prompt.application_exit);
}

#[test]
fn suppressed_application_close_saves_a_dirty_existing_document() {
    let mut state = state(&[EDITED_SAVED(1)]);
    state.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::SuppressForSession,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    let first_saves = prompt.advance_application_exit(&state, &mut actions, false);
    assert!(first_saves.is_empty() && prompt.asking.is_empty());
    assert_eq!(actions, [GuiShellAction::Save, close(1, false)]);
}

#[test]
fn suppressed_application_close_requests_first_save_without_discarding() {
    let mut state = state(&[EDITED_NEW(1)]);
    state.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::SuppressPermanently,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = Vec::new();
    prompt.request_application_exit();
    let first_saves = prompt.advance_application_exit(&state, &mut actions, false);
    assert_eq!(first_saves, [1]);
    assert!(prompt.asking.is_empty() && actions.is_empty());
}

#[test]
fn an_edited_document_waits_and_the_other_commands_proceed() {
    let state = state(&[EDITED_NEW(1), CLEAN_SAVED(2)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = vec![
        close(1, false),
        close(2, false),
        close(1, true),
        GuiShellAction::Save,
    ];
    prompt.intercept(&state, &mut actions);
    assert_eq!(
        actions,
        [close(2, false), close(1, true), GuiShellAction::Save]
    );
    assert_eq!(prompt.asking, [1]);
    assert!(prompt.is_waiting() && prompt.needs_frame());
}
#[test]
fn an_untouched_new_part_closes_forced_without_a_prompt() {
    let state = state(&[UNTOUCHED_NEW(1)]);
    let mut prompt = ClosePrompt::default();
    let mut actions = vec![close(1, false)];
    prompt.intercept(&state, &mut actions);
    assert_eq!(actions, [close(1, true)]);
    assert!(!prompt.is_waiting());
}
#[test]
fn saving_a_document_with_a_file_activates_saves_and_closes_unforced() {
    let state = state(&[CLEAN_SAVED(1), EDITED_SAVED(2)]);
    let mut outcome = CloseOutcome::default();
    answer(&state, 2, CloseAnswer::Save, &mut outcome);
    assert_eq!(
        outcome.actions,
        [
            activate_unless_active(&state, 2).unwrap(),
            GuiShellAction::Save,
            close(2, false),
        ]
    );
    assert!(outcome.first_saves.is_empty());
}
#[test]
fn saving_a_document_without_a_file_asks_for_the_first_save() {
    let state = state(&[EDITED_NEW(1)]);
    let mut outcome = CloseOutcome::default();
    answer(&state, 1, CloseAnswer::Save, &mut outcome);
    assert_eq!(outcome.first_saves, [1]);
    assert!(outcome.actions.is_empty());
}
#[test]
fn discarding_forces_the_close_and_keeping_does_nothing() {
    let state = state(&[EDITED_NEW(1)]);
    let mut outcome = CloseOutcome::default();
    answer(&state, 1, CloseAnswer::Keep, &mut outcome);
    assert_eq!(outcome, CloseOutcome::default());
    answer(&state, 1, CloseAnswer::Discard, &mut outcome);
    assert_eq!(outcome.actions, [close(1, true)]);
}
#[test]
fn a_suppressed_prompt_saves_and_never_discards() {
    let mut state = state(&[EDITED_SAVED(1)]);
    state.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::SuppressPermanently,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = vec![close(1, false)];
    let outcome = prompt.intercept(&state, &mut actions);
    assert!(actions.is_empty() && !prompt.is_waiting());
    assert_eq!(outcome.actions, [GuiShellAction::Save, close(1, false)]);
}
#[test]
fn once_per_operation_applies_one_answer_to_every_waiting_document() {
    let mut state = state(&[EDITED_SAVED(1), EDITED_SAVED(2)]);
    state.prompts = PromptPreferences::default().with(
        ApplicationPrompt::SaveChanges,
        PromptFrequency::OncePerOperation,
    );
    let mut prompt = ClosePrompt {
        asking: vec![1, 2],
        ..Default::default()
    };
    let mut outcome = CloseOutcome::default();
    prompt.resolve(&state, CloseAnswer::Discard, &mut outcome);
    assert_eq!(outcome.actions, [close(1, true), close(2, true)]);
    assert!(!prompt.is_waiting());
}
#[test]
fn always_show_asks_again_for_the_next_document() {
    let state = state(&[EDITED_SAVED(1), EDITED_SAVED(2)]);
    let mut prompt = ClosePrompt {
        asking: vec![1, 2],
        ..Default::default()
    };
    let mut outcome = CloseOutcome::default();
    prompt.resolve(&state, CloseAnswer::Discard, &mut outcome);
    assert_eq!(outcome.actions, [close(1, true)]);
    assert_eq!(prompt.asking, [2]);
}
#[test]
fn cancel_keeps_every_waiting_document() {
    let state = state(&[EDITED_NEW(1), EDITED_NEW(2)]);
    let mut prompt = ClosePrompt {
        asking: vec![1, 2],
        ..Default::default()
    };
    let mut outcome = CloseOutcome::default();
    prompt.resolve(&state, CloseAnswer::Keep, &mut outcome);
    assert_eq!(outcome, CloseOutcome::default());
    assert!(!prompt.is_waiting());
}
#[test]
fn closing_during_a_sketch_edit_asks_to_leave_first() {
    let mut state = state(&[EDITED_NEW(1)]);
    state.authoring = GuiAuthoringContext::Sketch;
    let mut prompt = ClosePrompt::default();
    let mut actions = vec![close(1, false)];
    prompt.intercept(&state, &mut actions);
    assert!(actions.is_empty());
    assert_eq!(prompt.leaving, [1]);
    assert!(prompt.asking.is_empty());
}
#[test]
fn a_clean_inactive_document_closes_during_a_sketch_edit_without_a_prompt() {
    let mut state = state(&[EDITED_NEW(1), CLEAN_SAVED(2)]);
    state.authoring = GuiAuthoringContext::Sketch;
    assert_eq!(close_route(&state, 2), CloseRoute::Pass);
}
#[test]
fn leaving_finishes_the_sketch_once_and_resumes_the_close_after_it() {
    let mut state = state(&[EDITED_NEW(1), EDITED_NEW(2)]);
    state.authoring = GuiAuthoringContext::Sketch;
    let mut prompt = ClosePrompt::default();
    let mut outcome = CloseOutcome::default();
    prompt.leave_sketch([1], &mut outcome);
    prompt.leave_sketch([2], &mut outcome);
    assert_eq!(outcome.actions, [GuiShellAction::FinishSketch]);
    assert!(prompt.needs_frame());
    state.authoring = GuiAuthoringContext::Part;
    let mut actions = Vec::new();
    prompt.intercept(&state, &mut actions);
    assert_eq!(prompt.asking, [1, 2]);
    assert!(prompt.continuing.is_empty());
}
#[test]
fn a_refused_finish_keeps_the_held_document_open() {
    let mut state = state(&[EDITED_NEW(1)]);
    state.authoring = GuiAuthoringContext::Sketch;
    let mut prompt = ClosePrompt {
        continuing: vec![1],
        ..Default::default()
    };
    let mut actions = Vec::new();
    prompt.intercept(&state, &mut actions);
    assert!(actions.is_empty() && !prompt.is_waiting() && !prompt.needs_frame());
}
#[test]
fn a_suppressed_exit_prompt_finishes_the_sketch_at_once() {
    let mut state = state(&[EDITED_NEW(1)]);
    state.authoring = GuiAuthoringContext::Sketch;
    state.prompts = PromptPreferences::default().with(
        ApplicationPrompt::ExitEnvironment,
        PromptFrequency::SuppressForSession,
    );
    let mut prompt = ClosePrompt::default();
    let mut actions = vec![close(1, false)];
    let outcome = prompt.intercept(&state, &mut actions);
    assert_eq!(outcome.actions, [GuiShellAction::FinishSketch]);
    assert_eq!(prompt.continuing, [1]);
}
#[test]
fn every_frequency_has_its_own_label() {
    let labels: std::collections::BTreeSet<&str> = PromptFrequency::ALL
        .into_iter()
        .map(PromptFrequency::label)
        .collect();
    assert_eq!(labels.len(), PromptFrequency::ALL.len());
}
#[test]
fn leave_sketch_honors_once_per_operation_and_resets_after_sketch() {
    let mut s = state(&[EDITED_NEW(1)]);
    s.authoring = GuiAuthoringContext::Sketch;
    s.prompts.exit_environment = PromptFrequency::OncePerOperation;
    let mut p = ClosePrompt::default();
    let first = p.intercept(&s, &mut vec![close(1, false)]);
    assert!(first.actions.is_empty() && p.leaving == [1]);
    p.leaving.clear();
    let second = p.intercept(&s, &mut vec![close(1, false)]);
    assert_eq!(second.actions, [GuiShellAction::FinishSketch]);
    s.authoring = GuiAuthoringContext::Part;
    p.continuing.clear();
    let _ = p.intercept(&s, &mut Vec::new());
    s.authoring = GuiAuthoringContext::Sketch;
    let third = p.intercept(&s, &mut vec![close(1, false)]);
    assert!(third.actions.is_empty() && p.leaving == [1]);
}
