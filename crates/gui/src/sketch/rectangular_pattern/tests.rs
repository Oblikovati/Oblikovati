// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::document_sketch::DocumentSketchId;

fn state() -> GuiCommandState {
    let mut state = GuiCommandState {
        document: Some(7),
        authoring: GuiAuthoringContext::Sketch,
        sketch_at_ready: true,
        sketch_pattern_available: true,
        ..Default::default()
    };
    state
        .sketch_selection
        .entities
        .push((DocumentSketchId(2), SketchEntityId(4)));
    state
}

#[test]
fn draft_builds_checked_requests_and_preview_only_when_changed() {
    let state = state();
    let mut dialog = RectangularPatternDialog::default();
    dialog.open(&state);
    let mut actions = Vec::new();
    dialog.update_preview(&state, &mut actions);
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, GuiShellAction::PreviewSketchPattern(Some(_))))
    );
    let request = dialog.request(&state).expect("expected valid draft");
    assert_eq!(request.seed, [SketchEntityId(4)]);
    assert_eq!(request.counts, [2, 1]);
    let count_before = actions.len();
    dialog.update_preview(&state, &mut actions);
    assert_eq!(actions.len(), count_before);
    dialog.count_text[0] = "0".into();
    dialog.update_preview(&state, &mut actions);
    assert!(matches!(
        actions.last(),
        Some(GuiShellAction::PreviewSketchPattern(None))
    ));
    dialog.count_text[0] = "3".into();
    dialog.reverse[0] = true;
    dialog.fitted = true;
    let request = dialog.request(&state).unwrap();
    assert_eq!(request.counts, [3, 1]);
    assert_eq!(request.directions[0], [-1., 0.]);
    assert!(request.fitted);
}

#[test]
fn document_change_closes_pattern_before_docking_once() {
    let mut dialog = RectangularPatternDialog::default();
    let mut state = state();
    dialog.open(&state);
    state.document = None;
    let mut actions = Vec::new();
    dialog.sync_before_docking(&state, &mut actions);
    dialog.sync_before_docking(&state, &mut actions);
    assert!(dialog.document.is_none());
    assert_eq!(
        actions,
        [
            GuiShellAction::PreviewSketchPattern(None),
            GuiShellAction::SketchPatternPickMode(None),
        ]
    );
}

#[test]
fn cancel_discards_the_draft_and_clears_the_preview() {
    let state = state();
    let mut dialog = RectangularPatternDialog::default();
    dialog.open(&state);
    let mut actions = Vec::new();
    dialog.update_preview(&state, &mut actions);
    dialog.close(&mut actions);
    assert!(dialog.document.is_none());
    assert!(actions.contains(&GuiShellAction::PreviewSketchPattern(None)));
}

#[test]
fn failed_creation_keeps_the_draft_open_for_retry() {
    let mut state = state();
    let mut dialog = RectangularPatternDialog::default();
    dialog.open(&state);
    dialog.pending = Some(None);
    let mut actions = Vec::new();
    state.sketch_pattern_created = Some((1, false));
    dialog.observe_result(&state, &mut actions);
    assert_eq!(dialog.document, Some(7));
    assert!(dialog.pending.is_none());
    dialog.pending = Some(state.sketch_pattern_created);
    state.sketch_pattern_created = Some((2, true));
    dialog.observe_result(&state, &mut actions);
    assert!(dialog.document.is_none());
    assert!(actions.contains(&GuiShellAction::PreviewSketchPattern(None)));
}

#[test]
fn command_requires_the_host_capability_and_a_ready_sketch() {
    let mut state = state();
    let mut dialog = RectangularPatternDialog::default();
    dialog.open(&state);
    let action = GuiShellAction::CreateSketchPattern(dialog.request(&state).unwrap());
    assert!(action.enabled(&state));
    state.sketch_pattern_available = false;
    assert!(!action.enabled(&state));
    assert!(GuiShellAction::PreviewSketchPattern(None).enabled(&state));
}
