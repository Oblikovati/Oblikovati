// SPDX-License-Identifier: GPL-2.0-only
//! The ring, the arrow, and the value at the origin of a joint that a window changes (#4378).

use super::{
    assembly_panel_picks_tests::{Runtime, runtime_over_two_boxes},
    relationship_window_tests::{center_joint, change, choose},
};
use oblikovati_gui::{
    GuiBrowserChoice, GuiConstraintKind, GuiJointKind, GuiMotionAction, GuiRelationshipAction,
    GuiRelationshipChoice, GuiRelationshipId, GuiShellAction,
};

const TURN: [f32; 4] = [0.80, 0.45, 1.0, 1.0];
const SLIDE: [f32; 4] = [1.0, 0.40, 0.55, 1.0];

/// The ring or the arrow is in the view.
fn has_line(rt: &mut Runtime, color: [f32; 4]) -> bool {
    let lines = rt.build_frame_commands().gizmo_lines;
    let mut own = lines.iter().filter(|(_, other, _)| *other == color);
    own.any(|(points, _, text)| points.len() > 1 && text.is_empty())
}

/// The texts of the values in the view.
fn values(rt: &mut Runtime) -> Vec<String> {
    let lines = rt.build_frame_commands().gizmo_lines.into_iter();
    let texts = lines.map(|(.., text)| text);
    texts.filter(|text| !text.is_empty()).collect()
}

fn choose_kind(rt: &mut Runtime, kind: GuiJointKind) {
    change(rt, |draft| draft.kind = GuiConstraintKind::Joint(kind));
}

#[test]
fn a_joint_shows_only_the_motions_of_its_type() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    for (kind, turns, slides) in [
        (GuiJointKind::Rigid, false, false),
        (GuiJointKind::Rotational, true, false),
        (GuiJointKind::Slider, false, true),
        (GuiJointKind::Cylindrical, true, true),
    ] {
        choose_kind(&mut rt, kind);
        let shown = [TURN, SLIDE].map(|color| has_line(&mut rt, color));
        assert_eq!(shown, [turns, slides], "{kind:?}");
    }
    assert!(values(&mut rt).is_empty(), "no value is changed");
}

#[test]
fn the_view_shows_the_limit_that_the_user_changes() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    choose_kind(&mut rt, GuiJointKind::Cylindrical);
    change(&mut rt, |draft| {
        draft.joint.linear.end = Some("5 mm".into());
    });
    assert_eq!(values(&mut rt), ["5.000 mm"]);
    change(&mut rt, |draft| {
        draft.joint.angular.start = Some("-30".into());
    });
    assert_eq!(values(&mut rt), ["-30.000 deg"]);
    change(&mut rt, |draft| {
        draft.joint.angular.start = Some("-30 of".into());
    });
    assert_eq!(values(&mut rt), ["-30.000 deg"], "the last correct value");
}

#[test]
fn modify_shows_the_last_position_that_the_joint_can_have() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    choose_kind(&mut rt, GuiJointKind::Cylindrical);
    change(&mut rt, |draft| {
        (draft.joint.angular.start, draft.joint.angular.end) =
            (Some("0 deg".into()), Some("20 deg".into()));
    });
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Accept));
    assert!(values(&mut rt).is_empty(), "the window is closed");
    let id = GuiRelationshipId::Joint(1);
    let choice = GuiRelationshipChoice::Modify;
    choose(&mut rt, GuiBrowserChoice::Relationship { id, choice });
    assert_eq!(values(&mut rt), ["0.000 deg", "0.000 mm"]);
    let index = |caption: &str, rt: &mut Runtime| {
        let Some(oblikovati_gui::GuiMotionWindow::Modify(window)) =
            rt.build_frame_commands().motion_window
        else {
            panic!("expected the Modify window");
        };
        let mut fields = window.fields.iter();
        fields.position(|field| field.caption == caption).unwrap()
    };
    let (turn, slide) = (index("Angular", &mut rt), index("Linear", &mut rt));
    let mut give = |field: usize, text: &str| {
        rt.handle_shell_action(&GuiShellAction::Motion(GuiMotionAction::Field(
            field,
            text.into(),
        )));
        values(&mut rt)
    };
    assert_eq!(give(slide, "7 mm + 3 mm"), ["0.000 deg", "10.000 mm"]);
    assert_eq!(give(turn, "15 deg"), ["15.000 deg", "10.000 mm"]);
    let past_the_limit = give(turn, "30 deg");
    assert_eq!(past_the_limit, ["15.000 deg", "10.000 mm"]);
}

#[test]
fn modify_reverts_annotation_when_typing_invalid_angle_past_valid_prefix() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    choose_kind(&mut rt, GuiJointKind::Rotational);
    change(&mut rt, |draft| {
        (draft.joint.angular.start, draft.joint.angular.end) =
            (Some("0 deg".into()), Some("-30 deg".into()));
    });
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Accept));
    let id = GuiRelationshipId::Joint(1);
    choose(
        &mut rt,
        GuiBrowserChoice::Relationship {
            id,
            choice: GuiRelationshipChoice::Modify,
        },
    );
    let Some(oblikovati_gui::GuiMotionWindow::Modify(window)) =
        rt.build_frame_commands().motion_window
    else {
        panic!("expected the Modify window");
    };
    let turn = window
        .fields
        .iter()
        .position(|field| field.caption == "Angular")
        .unwrap();
    let mut give = |text: &str| {
        rt.handle_shell_action(&GuiShellAction::Motion(GuiMotionAction::Field(
            turn,
            text.into(),
        )));
        values(&mut rt)
    };
    assert_eq!(give("-15 deg"), ["-15.000 deg"]);
    assert_eq!(give(""), ["-15.000 deg"]);
    assert_eq!(give("-"), ["-15.000 deg"]);
    assert_eq!(give("-6"), ["-6.000 deg"]);
    assert_eq!(give("-60"), ["-15.000 deg"]);
    assert_eq!(give("-60 deg"), ["-15.000 deg"]);
}
