// SPDX-License-Identifier: GPL-2.0-only
//! Drive and Modify move the components of one relationship (#4433).

use super::{
    assembly_panel_picks_tests::{Runtime, runtime_over_two_boxes},
    call_wire,
    relationship_window_tests::{center_joint, change, choose, constraints, joints, origin},
};
use oblikovati_api::wire::{METHOD_ASSEMBLY_JOINTS_SET_LIMITS, METHOD_ASSEMBLY_JOINTS_SET_STATE};
use oblikovati_command_core::OriginItem;
use oblikovati_gui::{
    GuiBrowserChoice, GuiConstraintKind, GuiDrivePlay, GuiDriveWindow, GuiJointKind,
    GuiModifyWindow, GuiMotionAction, GuiMotionWindow, GuiRelationshipAction,
    GuiRelationshipChoice, GuiRelationshipId, GuiShellAction,
};
use serde_json::json;

fn place_joint(rt: &mut Runtime, kind: GuiJointKind) {
    center_joint(rt);
    change(rt, |draft| draft.kind = GuiConstraintKind::Joint(kind));
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Accept));
}

fn open(rt: &mut Runtime, id: GuiRelationshipId, choice: GuiRelationshipChoice) {
    choose(rt, GuiBrowserChoice::Relationship { id, choice });
}

fn ask(rt: &mut Runtime, action: GuiMotionAction) {
    rt.handle_shell_action(&GuiShellAction::Motion(action));
}

fn drive(rt: &mut Runtime) -> GuiDriveWindow {
    match rt.build_frame_commands().motion_window {
        Some(GuiMotionWindow::Drive(window)) => window,
        other => panic!("expected the Drive window, got {other:?}"),
    }
}

fn modify(rt: &mut Runtime) -> GuiModifyWindow {
    match rt.build_frame_commands().motion_window {
        Some(GuiMotionWindow::Modify(window)) => window,
        other => panic!("expected the Modify window, got {other:?}"),
    }
}

/// Play to the end of the queue; a drive that never ends fails the test.
fn play(rt: &mut Runtime, play: GuiDrivePlay) {
    ask(rt, GuiMotionAction::Play(play));
    for _ in 0..200 {
        let output = rt.step_frame([1024, 640], [1.0, 1.0], 0.1).unwrap();
        if !drive(rt).is_playing {
            return;
        }
        assert!(output.activity.pending_layout, "the next frame is due");
    }
    panic!("expected the end of the drive, got {:?}", drive(rt));
}

#[test]
fn a_drive_moves_a_slider_and_stores_the_accepted_position() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    let shown = drive(&mut rt);
    let texts = [&shown.position, &shown.inputs.start, &shown.inputs.end];
    assert_eq!(texts, ["0.000 mm", "0.000 mm", "10.000 mm"]);
    play(&mut rt, GuiDrivePlay::Forward);
    let played = drive(&mut rt);
    assert_eq!(played.position, "10.000 mm", "{}", played.refusal);
    assert_eq!(
        joints(&mut rt)[0]["linearPosition"].as_f64().unwrap_or(0.0),
        0.0
    );
    ask(&mut rt, GuiMotionAction::Accept);
    assert_eq!(joints(&mut rt)[0]["linearPosition"], json!(1.0));
    let assembly = rt.workspace().active_document_id().unwrap();
    let _ = rt.workspace.undo(assembly).unwrap();
    assert_eq!(
        joints(&mut rt)[0]["linearPosition"].as_f64().unwrap_or(0.0),
        0.0
    );
}

#[test]
fn a_drive_keeps_its_inputs_and_goes_back_to_the_start() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    let mut inputs = drive(&mut rt).inputs;
    (inputs.end, inputs.returns) = ("4 mm".into(), true);
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs)));
    play(&mut rt, GuiDrivePlay::Forward);
    let played = drive(&mut rt);
    assert_eq!(
        (played.position.as_str(), played.refusal.as_str()),
        ("0.000 mm", "")
    );
    ask(&mut rt, GuiMotionAction::Close);
    assert!(rt.build_frame_commands().motion_window.is_none());
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    assert_eq!(drive(&mut rt).inputs.end, "4 mm");
}

/// The start can be after the end, for example when the joint rests past its limit (#4378).
#[test]
fn reverse_goes_to_the_smaller_value_and_forward_to_the_larger_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    open(
        &mut rt,
        GuiRelationshipId::Joint(1),
        GuiRelationshipChoice::Drive,
    );
    let mut inputs = drive(&mut rt).inputs;
    (inputs.start, inputs.end) = ("10 mm".into(), "5 mm".into());
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs)));
    play(&mut rt, GuiDrivePlay::Reverse);
    assert_eq!(drive(&mut rt).position, "5.000 mm");
    play(&mut rt, GuiDrivePlay::Forward);
    assert_eq!(drive(&mut rt).position, "10.000 mm");
}

/// The turn has other units than the slide, thus its inputs cannot drive the slide (#4378).
#[test]
fn a_drive_of_another_motion_starts_with_its_own_units() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Cylindrical);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    let mut inputs = drive(&mut rt).inputs;
    assert_eq!(inputs.increment, "1.000 deg");
    inputs.parameter = 1;
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs.clone())));
    play(&mut rt, GuiDrivePlay::Forward);
    let played = drive(&mut rt);
    assert_eq!(played.position, "10.000 mm", "{}", played.refusal);
    inputs.parameter = 0;
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs)));
    ask(&mut rt, GuiMotionAction::Close);
    open(&mut rt, id, GuiRelationshipChoice::Edit);
    change(&mut rt, |draft| {
        draft.kind = GuiConstraintKind::Joint(GuiJointKind::Slider);
    });
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Accept));
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    let shown = drive(&mut rt).inputs;
    assert_eq!([shown.start, shown.end], ["0.000 mm", "10.000 mm"]);
}

#[test]
fn modify_marks_a_wrong_text_and_stores_a_correct_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    rt.start_command("Assembly.Flush").unwrap();
    origin(&mut rt, 0, OriginItem::YzPlane);
    origin(&mut rt, 1, OriginItem::YzPlane);
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Accept));
    let id = GuiRelationshipId::Constraint(1);
    open(&mut rt, id, GuiRelationshipChoice::Modify);
    ask(&mut rt, GuiMotionAction::Field(0, "nonsense".into()));
    let wrong = modify(&mut rt);
    assert!(wrong.fields[0].is_wrong && !wrong.can_accept, "{wrong:?}");
    ask(&mut rt, GuiMotionAction::Field(0, "7 mm + 3 mm".into()));
    assert!(modify(&mut rt).can_accept);
    ask(&mut rt, GuiMotionAction::Accept);
    assert_eq!(constraints(&mut rt)[0]["value"], json!(1.0));
}

#[test]
fn a_cylindrical_joint_turns_to_a_position_between_its_limits() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Cylindrical);
    let limits = json!({"hasAngularMin": true, "angularMin": -0.5, "hasAngularMax": true});
    let args = json!({"id": 1, "limits": limits});
    let _ = call_wire(&mut rt, METHOD_ASSEMBLY_JOINTS_SET_LIMITS, args);
    let args = json!({"id": 1, "angularPosition": -0.35});
    let _ = call_wire(&mut rt, METHOD_ASSEMBLY_JOINTS_SET_STATE, args);
    assert_eq!(joints(&mut rt)[0]["angularPosition"], json!(-0.35));
}

/// A drive can go past the limits, and Modify cannot (#4378).
#[test]
fn an_accepted_drive_past_the_limits_removes_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    let limits = json!({"hasLinearMin": true, "hasLinearMax": true, "linearMax": 0.5});
    let args = json!({"id": 1, "limits": limits});
    let _ = call_wire(&mut rt, METHOD_ASSEMBLY_JOINTS_SET_LIMITS, args);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Modify);
    ask(&mut rt, GuiMotionAction::Field(1, "8 mm".into()));
    let refused = modify(&mut rt);
    assert!(refused.fields[1].is_wrong && !refused.can_accept);
    assert!(refused.refusal.contains("5.000 mm"), "{}", refused.refusal);
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    let mut inputs = drive(&mut rt).inputs;
    inputs.end = "10 mm".into();
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs)));
    play(&mut rt, GuiDrivePlay::ToEnd);
    ask(&mut rt, GuiMotionAction::Accept);
    let joint = joints(&mut rt).remove(0);
    assert_eq!(joint["linearPosition"], json!(1.0));
    assert_ne!(joint["limits"]["hasLinearMax"], json!(true), "{joint}");
}

/// One limit gives the drive no range, but a joint past it goes back to it (#4378).
#[test]
fn one_limit_is_the_end_of_a_drive_only_for_a_joint_past_it() {
    let _lease = crate::test_context::acquire();
    for (slide, expected) in [(0.0, "10.000 mm"), (1.0, "5.000 mm")] {
        let mut rt = runtime_over_two_boxes();
        place_joint(&mut rt, GuiJointKind::Slider);
        let args = json!({"id": 1, "limits": {"hasLinearMax": true, "linearMax": 0.5}});
        let _ = call_wire(&mut rt, METHOD_ASSEMBLY_JOINTS_SET_LIMITS, args);
        let args = json!({"id": 1, "linearPosition": slide});
        let _ = call_wire(&mut rt, METHOD_ASSEMBLY_JOINTS_SET_STATE, args);
        open(
            &mut rt,
            GuiRelationshipId::Joint(1),
            GuiRelationshipChoice::Drive,
        );
        assert_eq!(drive(&mut rt).inputs.end, expected, "from {slide} cm");
    }
}

/// Only two limits together make a range that Modify keeps (#4378).
#[test]
fn modify_goes_past_the_only_limit_and_keeps_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    let args = json!({"id": 1, "limits": {"hasLinearMax": true, "linearMax": 0.5}});
    let _ = call_wire(&mut rt, METHOD_ASSEMBLY_JOINTS_SET_LIMITS, args);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Modify);
    ask(&mut rt, GuiMotionAction::Field(1, "6 mm".into()));
    let shown = modify(&mut rt);
    assert!(shown.can_accept && !shown.fields[1].is_wrong, "{shown:?}");
    ask(&mut rt, GuiMotionAction::Accept);
    let joint = joints(&mut rt).remove(0);
    let slide = joint["linearPosition"].as_f64().unwrap();
    assert!((slide - 0.6).abs() < 1e-9, "{joint}");
    assert_eq!(joint["limits"]["hasLinearMax"], json!(true));
}

type Triangles = Vec<[[f32; 3]; 3]>;

fn shown_triangles(rt: &Runtime) -> Triangles {
    let scene = rt.current_scene().triangles.iter();
    scene.map(|triangle| triangle.positions).collect()
}

/// The drive showed only outlines before, and the shaded components stayed at the old place.
#[test]
fn a_drive_moves_the_shaded_component_and_cancel_puts_it_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    rt.sync_display_from_workspace().unwrap();
    let before = shown_triangles(&rt);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    play(&mut rt, GuiDrivePlay::ToEnd);
    let driven = shown_triangles(&rt);
    let changed = before.iter().zip(&driven).filter(|(old, new)| old != new);
    assert_eq!(changed.count() * 2, before.len(), "one of two equal boxes");
    ask(&mut rt, GuiMotionAction::Close);
    assert_eq!(shown_triangles(&rt), before);
}

#[test]
fn a_drive_stops_at_a_collision_only_when_the_user_asks_for_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    place_joint(&mut rt, GuiJointKind::Slider);
    let id = GuiRelationshipId::Joint(1);
    open(&mut rt, id, GuiRelationshipChoice::Drive);
    let mut inputs = drive(&mut rt).inputs;
    inputs.finds_collisions = true;
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs)));
    play(&mut rt, GuiDrivePlay::Forward);
    let stopped = drive(&mut rt);
    assert_eq!(stopped.position, "1.000 mm");
    assert_eq!(stopped.refusal, "Collision detected at 1.000 mm");
    let mut inputs = stopped.inputs;
    inputs.finds_collisions = false;
    ask(&mut rt, GuiMotionAction::Drive(Box::new(inputs)));
    play(&mut rt, GuiDrivePlay::Forward);
    assert_eq!(drive(&mut rt).position, "10.000 mm");
}

#[test]
fn expansion_state_persists_across_cancel_and_range_warning_blocks_invalid_limits() {
    use super::relationship_window_tests::{
        act, change, constraints, draft, origin, start, window,
    };
    use oblikovati_command_core::OriginItem;
    use oblikovati_gui::GuiRelationshipAction as Action;
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    assert!(!draft(&mut rt).expanded);
    change(&mut rt, |d| d.expanded = true);
    act(&mut rt, Action::Close);
    assert_eq!(window(&mut rt), None);
    start(&mut rt);
    assert!(draft(&mut rt).expanded);

    change(&mut rt, |d| {
        d.solution = 1;
        d.minimum = Some("20 mm".into());
        d.maximum = Some("10 mm".into());
    });
    origin(&mut rt, 0, OriginItem::XyPlane);
    origin(&mut rt, 1, OriginItem::XyPlane);
    let open = window(&mut rt).unwrap();
    assert!(open.refusal.contains("expected range"), "{}", open.refusal);
    assert!(open.can_accept);
    act(&mut rt, Action::Accept);
    let warned = window(&mut rt).unwrap();
    assert!(warned.range_warning.contains("expected range"));
    assert!(constraints(&mut rt).is_empty());
    act(&mut rt, Action::DismissWarning);
    assert!(window(&mut rt).unwrap().range_warning.is_empty());
}
