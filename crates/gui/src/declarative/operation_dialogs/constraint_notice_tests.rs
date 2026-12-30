// SPDX-License-Identifier: GPL-2.0-only
//! The answers that a notice of a sketch command takes.

use super::*;

#[test]
fn a_constraint_notice_closes_and_can_quiet_its_prompt() {
    let mut fixture = DialogFixture::new(notice(Notice::AlreadyExists));
    fixture.frame(&[], &mut Vec::new());
    fixture.dialogs.constraint.staged_frequency = PromptFrequency::SuppressPermanently;
    let found = fixture.click_all(WHOLE);
    assert!(found.contains(&GuiShellAction::DismissConstraintDialog));
    let prompt = ApplicationPrompt::DuplicateSketchConstraint;
    let quiets = |action: &GuiShellAction| matches!(action, GuiShellAction::SetPromptFrequency { prompt: it, .. } if *it == prompt);
    assert!(found.iter().any(quiets), "{found:?}");
}

#[test]
fn a_notice_without_a_prompt_has_only_cancel() {
    for kind in [
        Notice::FixedOrReference,
        Notice::FailedToCreate,
        Notice::BlockNameUsed,
        Notice::NoCutEdges(oblikovati_foundation::DocumentSketchId(4)),
        Notice::TooFewPolygonSides,
        Notice::TooManyPolygonSides,
    ] {
        let mut fixture = DialogFixture::new(notice(kind));
        let found = fixture.click_all(WHOLE);
        let dismiss = |action: &GuiShellAction| *action == GuiShellAction::DismissConstraintDialog;
        assert!(!found.is_empty() && found.iter().all(dismiss), "{found:?}");
    }
}
