// SPDX-License-Identifier: GPL-2.0-only
//! A window that changes its title stays where the user moved it. The first place and the dock
//! registry looked for another identity before, thus each frame put the window back (#4378).

use super::browser_rows_tests::Probe;
use crate::dockable_window::retitled;
use crate::*;

fn commands() -> GuiCommandState {
    GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::OtherDocument,
        ..Default::default()
    }
}

fn joint(shows_limits: bool) -> GuiCommandState {
    let mut draft = GuiConstraintDraft {
        kind: GuiConstraintKind::Joint(GuiJointKind::Rigid),
        ..Default::default()
    };
    draft.joint.shows_limits = shows_limits;
    GuiCommandState {
        relationship_window: Some(GuiRelationshipWindow {
            draft: Some(draft),
            ..Default::default()
        }),
        ..commands()
    }
}

/// The corner of the window after a drag of its title by `way` pixels, and the wanted corner.
fn drag(probe: &mut Probe, title: &str, way: [f32; 2]) -> [[f32; 2]; 2] {
    let [left, top, ..] = probe.find(title).bounds;
    let from = [left + 60., top + 10.];
    let button = GuiPointerButton::Left;
    let event = |pressed| GuiInputEvent::PointerButton { button, pressed };
    probe.frame(vec![GuiInputEvent::PointerMoved(from)]);
    probe.frame(vec![event(true)]);
    for part in [0.3, 0.7, 1.] {
        let at = [from[0] + way[0] * part, from[1] + way[1] * part];
        probe.frame(vec![GuiInputEvent::PointerMoved(at)]);
    }
    probe.frame(vec![event(false)]);
    let [x, y, ..] = probe.find(title).bounds;
    [[x, y], [left + way[0], top + way[1]]]
}

#[test]
fn a_window_with_a_changing_title_stays_where_the_user_moves_it() {
    let _lease = crate::test_context::acquire();
    let pattern = GuiCommandState {
        pattern_window: Some(GuiPatternWindow::default()),
        ..commands()
    };
    let drive = GuiDriveWindow {
        is_joint: true,
        parameters: vec!["Linear".into()],
        ..Default::default()
    };
    let drive = GuiCommandState {
        motion_window: Some(GuiMotionWindow::Drive(drive)),
        ..commands()
    };
    let windows = [
        ("Place Joint", joint(false)),
        ("Pattern Component", pattern),
        ("Drive Joint", drive),
    ];
    for (title, state) in windows {
        let [found, wanted] = drag(&mut Probe::new(state), title, [150., 40.]);
        assert_eq!(found, wanted, "{title}");
    }
}

#[test]
fn the_window_grows_for_the_limits_and_keeps_its_place() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(joint(false));
    let [corner, _] = drag(&mut probe, "Place Joint", [100., 20.]);
    let height = |[_, top, _, bottom]: [f32; 4]| bottom - top;
    let compact = height(probe.find("Place Joint").bounds);
    probe.request.commands = GuiCommandState { ..joint(true) };
    let tall = probe.find("Place Joint").bounds;
    assert!(height(tall) > compact + 100., "{compact} and {tall:?}");
    assert_eq!([tall[0], tall[1]], corner);
}

#[test]
fn each_title_of_a_window_has_the_same_identity() {
    let identity = |label: &str| {
        let label = std::ffi::CString::new(label).unwrap();
        crate::widget_abi::dock_window_identity(&label)
    };
    let place = identity(&retitled("Place Joint", "Place Constraint"));
    assert_eq!(place, identity(&retitled("Edit Joint", "Place Constraint")));
    assert_ne!(place, identity("Place Constraint"));
}
