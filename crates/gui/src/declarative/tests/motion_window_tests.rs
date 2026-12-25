// SPDX-License-Identifier: GPL-2.0-only
//! Drive and Modify with a real pointer (#4433).

use super::browser_rows_tests::Probe;
use crate::{
    GuiCommandState, GuiDriveInputs, GuiDrivePlay, GuiDriveWindow, GuiModifyField, GuiModifyWindow,
    GuiMotionAction, GuiMotionWindow, GuiPointerButton, GuiShellAction,
};

fn drive(is_joint: bool) -> GuiDriveWindow {
    GuiDriveWindow {
        name: "Slider:1".into(),
        is_joint,
        parameters: vec!["Linear".into()],
        inputs: GuiDriveInputs {
            start: "0.000 mm".into(),
            end: "10.000 mm".into(),
            pause: "0.000 s".into(),
            increment: "1.000 mm".into(),
            repetitions: "1".into(),
            ..Default::default()
        },
        position: "0.000 mm".into(),
        ..Default::default()
    }
}

fn probe(window: GuiMotionWindow) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: crate::GuiAuthoringContext::OtherDocument,
        motion_window: Some(window),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str) -> Vec<GuiMotionAction> {
    let actions = probe.press(label, GuiPointerButton::Left).into_iter();
    actions
        .filter_map(|action| match action {
            GuiShellAction::Motion(action) => Some(action),
            _ => None,
        })
        .collect()
}

#[test]
fn the_buttons_play_the_drive_and_a_playing_drive_can_only_stop() {
    let _lease = crate::test_context::acquire();
    let mut open = drive(true);
    let mut probe = probe(GuiMotionWindow::Drive(open.clone()));
    let forward = [GuiMotionAction::Play(GuiDrivePlay::Forward)];
    assert_eq!(asked(&mut probe, "Play Forward"), forward);
    assert!(asked(&mut probe, "Stop").is_empty());
    open.is_playing = true;
    probe.request.commands.motion_window = Some(GuiMotionWindow::Drive(open));
    assert!(asked(&mut probe, "Play Forward").is_empty());
    let stop = [GuiMotionAction::Play(GuiDrivePlay::Stop)];
    assert_eq!(asked(&mut probe, "Stop"), stop);
}

#[test]
fn the_expander_shows_the_increment_and_the_repetitions() {
    let _lease = crate::test_context::acquire();
    let mut open = drive(false);
    let mut probe = probe(GuiMotionWindow::Drive(open.clone()));
    let [GuiMotionAction::Drive(inputs)] = &asked(&mut probe, ">>")[..] else {
        panic!("expected the changed inputs of the drive");
    };
    assert!(inputs.expanded);
    open.inputs = (**inputs).clone();
    probe.request.commands.motion_window = Some(GuiMotionWindow::Drive(open));
    assert_eq!(
        probe.find("Increment Value").value.as_deref(),
        Some("1.000 mm")
    );
    assert!(!probe.find("Drive Adaptivity").enabled);
    let [GuiMotionAction::Drive(inputs)] = &asked(&mut probe, "Collision Detection")[..] else {
        panic!("expected the changed inputs of the drive");
    };
    assert!(inputs.finds_collisions);
    let [GuiMotionAction::Drive(inputs)] = &asked(&mut probe, "Total number of steps")[..] else {
        panic!("expected the changed inputs of the drive");
    };
    assert!(inputs.counts_steps);
}

#[test]
fn a_wrong_text_cannot_be_accepted() {
    let _lease = crate::test_context::acquire();
    let mut open = GuiModifyWindow {
        name: "Slider:1".into(),
        is_joint: true,
        fields: vec![GuiModifyField {
            caption: "Linear".into(),
            text: "abc".into(),
            is_wrong: true,
        }],
        ..Default::default()
    };
    let mut probe = probe(GuiMotionWindow::Modify(open.clone()));
    assert!(asked(&mut probe, "Accept").is_empty());
    (open.fields[0].is_wrong, open.can_accept) = (false, true);
    probe.request.commands.motion_window = Some(GuiMotionWindow::Modify(open));
    assert_eq!(asked(&mut probe, "Accept"), [GuiMotionAction::Accept]);
    assert_eq!(asked(&mut probe, "Cancel"), [GuiMotionAction::Close]);
}

/// The menu of the mini-toolbar (#4378).
#[test]
fn the_options_of_modify_pin_it_fade_it_and_close_it() {
    let _lease = crate::test_context::acquire();
    let open = GuiModifyWindow {
        name: "Slider:1".into(),
        is_joint: true,
        ..Default::default()
    };
    let mut probe = probe(GuiMotionWindow::Modify(open));
    assert!(asked(&mut probe, "Options").is_empty());
    assert!(probe.find("Pin Mini-Toolbar Position").enabled);
    assert!(probe.find("Auto Fade").enabled);
    assert_eq!(asked(&mut probe, "Close"), [GuiMotionAction::Close]);
}
