// SPDX-License-Identifier: GPL-2.0-only
//! A double-click opens a text also when the frames are slow (#4430).

use crate::runtime::tests::sketch_tool_input_tests::{Runtime, click, frame, open_sketch};
use oblikovati_foundation::Instant;
use oblikovati_gui::{GuiRichText, GuiShellAction, GuiTextEdit};
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use std::time::Duration;

const PLACE: [f64; 2] = [1.0, 1.0];

/// A sketch with the text "ab", and no active command.
fn with_text() -> Runtime {
    let mut rt = open_sketch();
    rt.start_command(super::SKETCH_TEXT).expect("the command");
    click(&mut rt, PLACE);
    let letters = GuiTextEdit::Text(GuiRichText::plain("ab"));
    for edit in [letters, GuiTextEdit::Accept] {
        let written = rt.run_action(&GuiShellAction::EditText(edit));
        written.expect("write the text");
        (0..3).for_each(|_| frame(&mut rt));
    }
    rt.escape_active_interaction();
    frame(&mut rt);
    rt
}

/// Click the text two times in frames that are 2 s apart. The window tells if the presses were fast.
fn click_twice_in_slow_frames(rt: &mut Runtime, are_fast: bool) {
    click(rt, PLACE);
    let press = rt.frame.sketch_text.last_press.as_mut();
    press.expect("the first press").0 = Instant::now() - Duration::from_secs(2);
    let clock = ViewportInput::RepeatedPress(are_fast);
    rt.push_viewport_event(ViewportEvent::Input(clock));
    click(rt, PLACE);
}

/// The application handled the second press late and did not open the text.
#[test]
fn a_fast_double_click_opens_the_text_in_slow_frames() {
    let _lease = crate::test_context::acquire();
    for are_fast in [false, true] {
        let mut rt = with_text();
        click_twice_in_slow_frames(&mut rt, are_fast);
        assert_eq!(
            rt.sketch_text_is_open(),
            are_fast,
            "{}",
            rt.status_message()
        );
    }
}
