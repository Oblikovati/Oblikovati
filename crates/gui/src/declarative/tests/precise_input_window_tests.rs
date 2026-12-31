// SPDX-License-Identifier: GPL-2.0-only
//! Precise Input in the real frame: Auto Fade, and the close request of the host (#4429).

use super::browser_rows_tests::Probe;
use crate::{GuiCommandState, GuiInputEvent, GuiPointerButton, GuiShellAction};
use oblikovati_foundation::DocumentSketchId;

const MODE: &str = "Coordinate mode";

fn in_sketch() -> GuiCommandState {
    GuiCommandState {
        document: Some(12),
        active_sketch: Some(DocumentSketchId(1)),
        ..Default::default()
    }
}

#[test]
fn a_faded_window_shows_only_its_values_until_the_pointer_is_over_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(in_sketch());
    probe
        .engine
        .request_action(GuiShellAction::OpenPreciseInput);
    let field = probe.find("X").bounds;
    probe.press("Options", GuiPointerButton::Left);
    probe.press("Auto Fade", GuiPointerButton::Left);
    probe.frame(vec![GuiInputEvent::PointerMoved([5., 880.])]);
    let shown = probe.labels();
    assert!(
        !shown
            .iter()
            .any(|it| it == MODE || it == "Reposition Triad")
    );
    assert_eq!(probe.find("X").bounds, field, "the values keep their place");
    let over = [field[0] + 4., field[1] + 4.];
    probe.frame(vec![GuiInputEvent::PointerMoved(over)]);
    let shown = probe.labels();
    assert!(shown.iter().any(|it| it == MODE) && shown.iter().any(|it| it == "Reposition Triad"));
    // The window opens again with all rows, although Auto Fade is on and the pointer is away.
    probe.frame(vec![GuiInputEvent::PointerMoved([5., 880.])]);
    let close = GuiShellAction::ClosePreciseInput;
    probe.engine.request_action(close);
    probe.frame(Vec::new());
    probe
        .engine
        .request_action(GuiShellAction::OpenPreciseInput);
    assert!(probe.labels().iter().any(|it| it == MODE));
}

#[test]
fn the_settings_button_is_above_the_values() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(in_sketch());
    probe
        .engine
        .request_action(GuiShellAction::OpenPreciseInput);
    let [button, field] = ["Options", "X"].map(|name| probe.find(name).bounds);
    assert!(button[3] <= field[1], "{button:?} above {field:?}");
}

#[test]
fn the_host_can_close_the_window() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(in_sketch());
    probe
        .engine
        .request_action(GuiShellAction::OpenPreciseInput);
    probe.find(MODE);
    probe
        .engine
        .request_action(GuiShellAction::ClosePreciseInput);
    assert!(!probe.labels().iter().any(|it| it == MODE));
}
