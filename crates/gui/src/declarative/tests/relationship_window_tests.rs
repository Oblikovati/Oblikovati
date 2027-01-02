// SPDX-License-Identifier: GPL-2.0-only
//! Place Constraint and Edit Constraint with a real pointer (#4433).

use super::browser_rows_tests::Probe;
use crate::{
    GuiCommandState, GuiConflictAnswer, GuiConstraintDraft, GuiConstraintKind, GuiJointKind,
    GuiPointerButton, GuiRelationshipAction, GuiRelationshipConflict, GuiRelationshipId,
    GuiRelationshipSide, GuiRelationshipWindow, GuiShellAction,
};

fn side(label: &str) -> GuiRelationshipSide {
    GuiRelationshipSide {
        component: 1,
        entity: "YZ Plane".into(),
        label: label.into(),
        ..Default::default()
    }
}

fn window() -> GuiRelationshipWindow {
    GuiRelationshipWindow {
        draft: Some(GuiConstraintDraft {
            value: "0.000 mm".into(),
            preview: true,
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn probe(window: GuiRelationshipWindow) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: crate::GuiAuthoringContext::OtherDocument,
        relationship_window: Some(window),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str) -> Vec<GuiRelationshipAction> {
    own_actions(probe.press(label, GuiPointerButton::Left))
}

fn own_actions(actions: Vec<GuiShellAction>) -> Vec<GuiRelationshipAction> {
    actions
        .into_iter()
        .filter_map(|action| match action {
            GuiShellAction::Relationship(action) => Some(action),
            _ => None,
        })
        .collect()
}

fn changed(probe: &mut Probe, label: &str) -> GuiConstraintDraft {
    changed_draft(asked(probe, label))
}

fn changed_draft(asked: Vec<GuiRelationshipAction>) -> GuiConstraintDraft {
    match asked.into_iter().next() {
        Some(GuiRelationshipAction::Change(draft)) => *draft,
        other => panic!("expected changed inputs, got {other:?}"),
    }
}

#[test]
fn a_type_brings_its_own_value_and_solutions() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(window());
    let angle = changed(&mut probe, "Angle");
    assert_eq!(
        (angle.kind, angle.value.as_str()),
        (GuiConstraintKind::Angle, "0.000 deg")
    );
    let motion = changed(&mut probe, "Motion");
    assert_eq!(
        (motion.kind, motion.value.as_str()),
        (GuiConstraintKind::Rotation, "1.000 ul")
    );
    assert_eq!(changed(&mut probe, "Flush").solution, 1);
}

#[test]
fn a_reference_vector_opens_the_third_selection() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Angle;
    draft.sides[0] = vec![side("A")];
    draft.sides[1] = vec![side("B")];
    let mut probe = probe(open);
    assert!(!probe.find("3").enabled);
    let vector = changed(&mut probe, "Explicit Reference Vector");
    assert_eq!((vector.solution, vector.active), (2, 2));
}

#[test]
fn only_inputs_that_make_a_relationship_can_be_accepted() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    open.refusal = "value \"x\": expected a value in mm".into();
    let mut refused = probe(open.clone());
    assert!(!refused.find("OK").enabled);
    assert!(asked(&mut refused, "Apply").is_empty());
    open.can_accept = true;
    open.refusal.clear();
    refused.request.commands.relationship_window = Some(open);
    assert_eq!(asked(&mut refused, "OK"), [GuiRelationshipAction::Accept]);
    assert_eq!(asked(&mut refused, "Apply"), [GuiRelationshipAction::Apply]);
    assert_eq!(
        asked(&mut refused, "Cancel"),
        [GuiRelationshipAction::Close]
    );
}

#[test]
fn the_limits_open_below_the_buttons() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    open.editing = Some(GuiRelationshipId::Constraint(1));
    let mut probe = probe(open.clone());
    let expanded = changed(&mut probe, ">>");
    assert!(expanded.expanded);
    open.draft = Some(expanded);
    probe.request.commands.relationship_window = Some(open);
    assert!(!probe.find("Maximum Value").enabled);
    assert_eq!(
        changed(&mut probe, "Maximum").maximum.as_deref(),
        Some("0.000 mm")
    );
    assert!(changed(&mut probe, "Use Offset As Resting Position").resting);
}

#[test]
fn the_warning_waits_for_an_answer() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    open.conflict = Some(GuiRelationshipConflict {
        count: 1,
        undo: None,
    });
    let mut probe = probe(open.clone());
    let answer = GuiRelationshipAction::Answer;
    let accept = asked(&mut probe, "Accept the relationship");
    assert_eq!(accept, [answer(GuiConflictAnswer::Accept)]);
    open.conflict.as_mut().unwrap().undo = Some("Undo this change to suppression status");
    probe.request.commands.relationship_window = Some(open);
    let undo = asked(&mut probe, "Undo this change to suppression status");
    assert_eq!(undo, [answer(GuiConflictAnswer::Cancel)]);
}

#[test]
fn the_type_of_a_joint_decides_which_limits_are_active() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Joint(GuiJointKind::Rotational);
    let mut probe = probe(open.clone());
    assert!(!probe.find("Gap").enabled, "there are no origins yet");
    assert!(probe.find("Place Joint").enabled);
    let limits = changed(&mut probe, "Limits");
    assert!(limits.joint.shows_limits);
    open.draft = Some(limits);
    probe.request.commands.relationship_window = Some(open);
    assert!(probe.find("Angular Current (i)").enabled);
    assert!(!probe.find("Linear Current (i)").enabled);
    assert!(!probe.find("Angular Start").enabled);
}

#[test]
fn an_empty_gap_can_get_a_new_value() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Joint(GuiJointKind::Rigid);
    draft.sides = [vec![side("Face 1")], vec![side("Face 2")], Vec::new()];
    draft.value.clear();
    open.can_accept = false;
    let mut probe = probe(open);
    assert!(probe.find("Gap").enabled && !probe.find("OK").enabled);
}

#[test]
fn a_question_about_an_origin_has_two_answers() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    open.draft.as_mut().unwrap().kind = GuiConstraintKind::Joint(GuiJointKind::Automatic);
    open.question = "Do you want to continue?".into();
    let mut probe = probe(open);
    assert_eq!(
        asked(&mut probe, "Yes"),
        [GuiRelationshipAction::Confirm(true)]
    );
    assert_eq!(
        asked(&mut probe, "No"),
        [GuiRelationshipAction::Confirm(false)]
    );
}

#[test]
fn the_align_buttons_wait_for_the_origins_of_a_joint() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Joint(GuiJointKind::Rigid);
    let mut probe = probe(open.clone());
    assert!(!probe.find("Align 1").enabled, "there are no origins yet");
    let draft = open.draft.as_mut().unwrap();
    draft.sides[0] = vec![side("A")];
    draft.sides[1] = vec![side("B")];
    draft.joint.alignment[1] = Some(side("Edge"));
    probe.request.commands.relationship_window = Some(open);
    assert_eq!(changed(&mut probe, "Align 1").joint.aligning, Some(0));
    let removed = changed(&mut probe, "Align 2").joint;
    assert_eq!((removed.aligning, removed.alignment), (None, [None, None]));
    assert!(changed(&mut probe, "Invert Align").joint.inverted);
}

#[test]
fn animate_waits_for_the_origins_and_automatic_playing_can_be_cleared() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Joint(GuiJointKind::Rigid);
    let mut probe = probe(open.clone());
    assert!(!probe.find("Animate").enabled);
    assert_eq!(probe.find("Automatic Playing").checked, Some(true));
    let cleared = changed(&mut probe, "Automatic Playing");
    assert!(cleared.joint.plays_by_hand);
    let draft = open.draft.as_mut().unwrap();
    draft.sides[0] = vec![side("A")];
    draft.sides[1] = vec![side("B")];
    probe.request.commands.relationship_window = Some(open);
    let animate = [GuiRelationshipAction::Animate];
    assert_eq!(asked(&mut probe, "Animate"), animate);
}

/// The window fills an empty position in its first frame, which is a change too.
fn fill_positions(draft: &mut GuiConstraintDraft) {
    draft.joint.angular.current = "0.00 deg".into();
    draft.joint.linear.current = "0.000 mm".into();
}

/// Press the check box of the turn; the slide has one with the same name below it.
fn changed_turn(probe: &mut Probe, end: &str) -> GuiConstraintDraft {
    let [left, ..] = probe.find(end).bounds;
    let [_, top, _, bottom] = probe.find(&format!("Angular {end}")).bounds;
    let at = [left + 8., (top + bottom) / 2.];
    changed_draft(own_actions(probe.press_at(at, GuiPointerButton::Left)))
}

/// A turn has both limits or none, and an end that comes back has its earlier text (#4378).
#[test]
fn one_check_box_turns_both_limits_of_a_turn_on_and_off() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Joint(GuiJointKind::Rotational);
    draft.joint.shows_limits = true;
    fill_positions(draft);
    draft.joint.angular.start = Some("-30 deg".into());
    draft.joint.angular.end = Some("30 deg".into());
    let mut probe = probe(open.clone());
    let off = changed_turn(&mut probe, "Start");
    let angular = &off.joint.angular;
    assert_eq!((&angular.start, &angular.end), (&None, &None));
    open.draft = Some(off);
    probe.request.commands.relationship_window = Some(open);
    let shown = probe.find("Angular End");
    assert_eq!(
        (shown.enabled, shown.value.as_deref()),
        (false, Some("30 deg"))
    );
    let on = changed_turn(&mut probe, "End").joint.angular;
    let texts = [on.start.as_deref(), on.end.as_deref()];
    assert_eq!(texts, [Some("-30 deg"), Some("30 deg")]);
}

#[test]
fn a_slide_can_have_one_limit() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.kind = GuiConstraintKind::Joint(GuiJointKind::Slider);
    draft.joint.shows_limits = true;
    fill_positions(draft);
    let mut probe = probe(open);
    let shown = probe.find("Linear Start");
    assert_eq!(
        (shown.enabled, shown.value.as_deref()),
        (false, Some("0.000 mm"))
    );
    let linear = changed(&mut probe, "Start").joint.linear;
    assert_eq!((linear.start, linear.end), (Some("0.000 mm".into()), None));
}

#[test]
fn suppress_disables_preview_and_limits_disable_value_until_resting() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    let draft = open.draft.as_mut().unwrap();
    draft.suppressed = true;
    draft.expanded = true;
    draft.maximum = Some("10.000 mm".into());
    let mut probe = probe(open.clone());
    assert!(!probe.find("Preview").enabled);
    assert!(!probe.find("Offset").enabled);
    let draft = open.draft.as_mut().unwrap();
    draft.suppressed = false;
    draft.resting = true;
    probe.request.commands.relationship_window = Some(open);
    assert!(probe.find("Preview").enabled);
    assert!(probe.find("Offset").enabled);
}

#[test]
fn range_warning_modal_dismisses_back_to_constraint_dialog() {
    let _lease = crate::test_context::acquire();
    let mut open = window();
    open.range_warning = "The expression evaluates outside the expected range.".into();
    let mut probe = probe(open);
    assert!(probe.find("Expression Warning").enabled);
    assert_eq!(
        asked(&mut probe, "OK"),
        [GuiRelationshipAction::DismissWarning]
    );
}
