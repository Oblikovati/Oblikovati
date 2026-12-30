// SPDX-License-Identifier: GPL-2.0-only
//! A drag and a click count also when a slow frame receives all their events together (#4429).

use super::{GuiFrameEngine, GuiFrameRequest, InputPace};
use crate::{
    GuiInputEvent::{self, PointerMoved},
    GuiPointerButton,
};

const START: [f32; 2] = [400., 300.];
const END: [f32; 2] = [520., 360.];

fn button(pressed: bool) -> GuiInputEvent {
    GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    }
}

/// The place of the pointer and the state of the button that each frame shows to the controls.
fn seen(batches: &[&[GuiInputEvent]]) -> Vec<([f32; 2], bool)> {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = GuiFrameRequest {
        extent: [1440, 900],
        events: vec![PointerMoved(START)],
        commands: Default::default(),
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    };
    engine.frame(&request).unwrap();
    let mut frames = Vec::new();
    for index in 0..12 {
        request.events = batches
            .get(index)
            .map_or_else(Vec::new, |batch| batch.to_vec());
        let output = engine.frame(&request).unwrap();
        let io = engine.context.io();
        frames.push((io.mouse_pos, io.mouse_down[0]));
        if index >= batches.len() && !output.activity.queued_input {
            break;
        }
    }
    frames.dedup();
    frames
}

#[test]
fn a_complete_drag_in_one_slow_frame_shows_the_move_with_the_button_down() {
    let frames = seen(&[&[button(true), PointerMoved(END)], &[button(false)]]);
    assert_eq!(frames, [(START, true), (END, true), (END, false)]);
}

#[test]
fn a_second_click_in_a_slow_frame_has_its_move_before_its_press() {
    let first = [button(true), button(false), PointerMoved(END)];
    let frames = seen(&[&first, &[button(true), button(false)]]);
    let wanted = [
        (START, true),
        (START, false),
        (END, false),
        (END, true),
        (END, false),
    ];
    assert_eq!(frames, wanted);
}

#[test]
fn moves_that_wait_take_one_frame_together() {
    let mut pace = InputPace::default();
    let middle = [460., 330.];
    assert_eq!(pace.next(&[PointerMoved(START)], false), None);
    assert_eq!(pace.next(&[PointerMoved(middle)], true), Some(vec![]));
    assert_eq!(pace.next(&[PointerMoved(END)], true), Some(vec![]));
    assert_eq!(pace.next(&[button(false)], true), Some(vec![]));
    assert!(pace.waits());
    let moves = vec![PointerMoved(middle), PointerMoved(END)];
    assert_eq!(pace.next(&[], false), Some(moves));
    assert_eq!(pace.next(&[], false), Some(vec![button(false)]));
    assert!(!pace.waits());
}

/// A wait for each letter lost the end of a word that somebody typed fast in a slow window.
#[test]
fn typed_keys_wait_only_for_the_pointer() {
    let mut pace = InputPace::default();
    let letter = |letter: &str| GuiInputEvent::Text(letter.into());
    assert_eq!(pace.next(&[letter("a")], false), None);
    assert_eq!(pace.next(&[letter("b")], true), None);
    assert_eq!(pace.next(&[button(true)], true), Some(vec![]));
    assert_eq!(pace.next(&[letter("c")], true), Some(vec![]));
    assert_eq!(pace.next(&[letter("d")], false), Some(vec![button(true)]));
    assert_eq!(pace.next(&[], true), Some(vec![]));
    assert_eq!(pace.next(&[], false), Some(vec![letter("c"), letter("d")]));
    assert_eq!(pace.next(&[letter("e")], true), None);
}
