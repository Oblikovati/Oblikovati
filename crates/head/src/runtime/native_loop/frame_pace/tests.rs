// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const NOTHING: ViewportReady = ViewportReady {
    native_events: false,
    worker_wake: false,
};

fn after_quiet_frames(activity: GuiFrameActivity) -> FramePace {
    let mut pace = FramePace::default();
    (0..SETTLE_FRAMES).for_each(|_| pace.note_frame(false, activity));
    pace
}

#[test]
fn input_that_the_gui_did_not_handle_is_noted() {
    let mut pace = FramePace::default();
    for queued_input in [true, false] {
        let activity = GuiFrameActivity {
            queued_input,
            ..Default::default()
        };
        pace.note_frame(true, activity);
        assert_eq!(pace.has_input(), queued_input);
    }
}

#[test]
fn a_window_without_a_change_becomes_idle_after_some_frames() {
    let mut pace = FramePace::default();
    pace.note_frame(true, GuiFrameActivity::default());
    assert_eq!(pace.wait(), ANIMATION_WAIT);
    let mut pace = after_quiet_frames(GuiFrameActivity::default());
    pace.note_wait(NOTHING);
    assert_eq!(pace.wait(), IDLE_WAIT);
}

#[test]
fn input_a_worker_and_a_new_picture_end_the_idle_state() {
    let input = ViewportReady {
        native_events: true,
        ..NOTHING
    };
    let worker = ViewportReady {
        worker_wake: true,
        ..NOTHING
    };
    for ready in [input, worker] {
        let mut pace = after_quiet_frames(GuiFrameActivity::default());
        pace.note_wait(ready);
        assert_eq!(pace.wait(), ANIMATION_WAIT, "{ready:?}");
    }
    let mut pace = after_quiet_frames(GuiFrameActivity::default());
    pace.note_frame(true, GuiFrameActivity::default());
    assert_eq!(pace.wait(), ANIMATION_WAIT);
}

#[test]
fn the_blink_of_a_text_cursor_gets_one_fast_frame_and_an_animation_gets_more() {
    let text = GuiFrameActivity {
        interaction: true,
        ..GuiFrameActivity::default()
    };
    let mut pace = after_quiet_frames(text);
    pace.note_frame(true, text);
    assert_eq!(pace.wait(), ANIMATION_WAIT);
    pace.note_frame(false, text);
    assert_eq!(pace.wait(), INTERACTION_WAIT);

    pace.note_frame(true, text);
    pace.note_frame(true, text);
    pace.note_frame(false, text);
    assert_eq!(pace.wait(), ANIMATION_WAIT, "{pace:?}");
}

#[test]
fn a_control_below_the_pointer_keeps_its_timed_effects() {
    let hover = GuiFrameActivity {
        interaction: true,
        ..GuiFrameActivity::default()
    };
    assert_eq!(after_quiet_frames(hover).wait(), INTERACTION_WAIT);
}

#[test]
fn input_that_the_gui_did_not_use_yet_gets_its_frame_at_once() {
    let queued = GuiFrameActivity {
        queued_input: true,
        ..GuiFrameActivity::default()
    };
    assert_eq!(after_quiet_frames(queued).wait(), ANIMATION_WAIT);
}
