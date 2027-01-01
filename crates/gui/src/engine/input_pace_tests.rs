// SPDX-License-Identifier: GPL-2.0-only
//! A drag and a click count also when a slow frame receives all their events together (#4429).

use super::{GuiFrameEngine, GuiFrameRequest, InputPace, LibraryWork};
use crate::{
    GuiInputEvent::{self, PointerMoved},
    GuiPointerButton,
};

const IDLE: LibraryWork = LibraryWork {
    has_input: false,
    moves_panel: false,
    holds_tab: false,
};
const BUSY: LibraryWork = LibraryWork {
    has_input: true,
    moves_panel: false,
    holds_tab: false,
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
    assert_eq!(pace.next(&[PointerMoved(START)], IDLE), None);
    assert_eq!(pace.next(&[PointerMoved(middle)], BUSY), Some(vec![]));
    assert_eq!(pace.next(&[PointerMoved(END)], BUSY), Some(vec![]));
    assert_eq!(pace.next(&[button(false)], BUSY), Some(vec![]));
    assert!(pace.waits());
    let moves = vec![PointerMoved(middle), PointerMoved(END)];
    assert_eq!(pace.next(&[], IDLE), Some(moves));
    assert_eq!(pace.next(&[], IDLE), Some(vec![button(false)]));
    assert!(!pace.waits());
}

#[test]
fn a_release_waits_only_for_a_moved_panel() {
    let moving = LibraryWork {
        has_input: false,
        moves_panel: true,
        holds_tab: false,
    };
    let mut pace = InputPace::default();
    assert_eq!(pace.next(&[PointerMoved(END)], moving), None);
    assert_eq!(pace.next(&[button(false)], moving), Some(vec![]));
    let held = (0..8).take_while(|_| pace.next(&[], moving) == Some(vec![]));
    assert_eq!(held.count(), usize::from(super::DOCK_FRAMES) - 1);
    assert!(!pace.waits());
    assert_eq!(pace.next(&[PointerMoved(START)], IDLE), None);
    assert_eq!(pace.next(&[button(false)], IDLE), None);
}

/// A wait for each letter lost the end of a word that somebody typed fast in a slow window.
/// A sketch takes the press of its click, and the library gets the move and the release only.
#[test]
fn a_release_without_its_press_does_not_wait() {
    let mut pace = InputPace::default();
    let click = [PointerMoved(END), button(false)];
    assert_eq!(pace.next(&click, IDLE), None);
    let drag = [button(true), PointerMoved(START), button(false)];
    assert_eq!(pace.next(&drag, IDLE), Some(drag[..2].to_vec()));
    assert_eq!(pace.next(&[], IDLE), Some(drag[2..].to_vec()));
    assert_eq!(pace.next(&click, IDLE), None);
    let on_tab = LibraryWork {
        holds_tab: true,
        ..IDLE
    };
    assert_eq!(pace.next(&click, on_tab), Some(click[..1].to_vec()));
}

#[test]
fn typed_keys_wait_only_for_the_pointer() {
    let mut pace = InputPace::default();
    let letter = |letter: &str| GuiInputEvent::Text(letter.into());
    assert_eq!(pace.next(&[letter("a")], IDLE), None);
    assert_eq!(pace.next(&[letter("b")], BUSY), None);
    assert_eq!(pace.next(&[button(true)], BUSY), Some(vec![]));
    assert_eq!(pace.next(&[letter("c")], BUSY), Some(vec![]));
    assert_eq!(pace.next(&[letter("d")], IDLE), Some(vec![button(true)]));
    assert_eq!(pace.next(&[], BUSY), Some(vec![]));
    assert_eq!(pace.next(&[], IDLE), Some(vec![letter("c"), letter("d")]));
    assert_eq!(pace.next(&[letter("e")], BUSY), None);
}

/// The width of the view after a drag of the Model tab to the right side, when each frame receives
/// the events of one batch.
fn view_after_dock_drag(
    batches: impl Fn([f32; 2], [f32; 2]) -> Vec<Vec<GuiInputEvent>>,
) -> [u32; 2] {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = GuiFrameRequest {
        extent: [1440, 900],
        events: Vec::new(),
        commands: crate::GuiCommandState {
            document: Some(1),
            authoring: crate::GuiAuthoringContext::Part,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    };
    let mut frames = (0..4).map(|_| engine.frame(&request).unwrap());
    let widgets = frames.by_ref().last().unwrap().accessible_widgets;
    let is_tab = |it: &&crate::GuiAccessibleWidget| {
        it.role == crate::GuiAccessibleRole::Tab && it.label == "Model"
    };
    let [left, top, right, bottom] = widgets.iter().find(is_tab).unwrap().bounds;
    let tab = [(left + right) / 2., (top + bottom) / 2.];
    for events in batches(tab, [1426., 520.]) {
        request.events = events;
        engine.frame(&request).unwrap();
    }
    request.events.clear();
    let after = (0..12).map(|_| engine.frame(&request).unwrap()).last();
    let [left, _, right, _] = after.unwrap().document_area.unwrap();
    [left, right]
}

/// A browser that somebody dropped at a side in a slow window stayed a floating panel (#4405).
#[test]
fn a_panel_docks_when_a_slow_frame_brings_its_move_and_its_release() {
    let slow = |tab: [f32; 2], end: [f32; 2]| {
        let middle = [(tab[0] + end[0]) / 2., (tab[1] + end[1]) / 2.];
        vec![
            vec![PointerMoved(tab)],
            vec![button(true)],
            vec![PointerMoved(middle), PointerMoved(end)],
            vec![button(false)],
        ]
    };
    let one = |tab: [f32; 2], end: [f32; 2]| vec![slow(tab, end).concat()];
    let late = |tab: [f32; 2], end: [f32; 2]| {
        let middle = [(tab[0] + end[0]) / 2., (tab[1] + end[1]) / 2.];
        let mut all = vec![vec![PointerMoved(tab)], vec![button(true)]];
        all.extend((0..4).map(|_| vec![PointerMoved(middle)]));
        all.push(vec![PointerMoved(end), button(false)]);
        all
    };
    let views = [
        view_after_dock_drag(slow),
        view_after_dock_drag(one),
        view_after_dock_drag(late),
    ];
    for view in views {
        assert!(view[0] < 10 && view[1] < 1300, "{views:?}");
    }
}

/// A drag of the browser away from its side deleted a node of the dock, and the next frame read
/// it (#4405). The C library fills deleted memory in the second process, thus each run shows it.
#[test]
fn a_browser_that_leaves_its_side_does_not_read_a_deleted_dock() {
    const FILLS: &str = "MALLOC_PERTURB_";
    if std::env::var_os(FILLS).is_none() {
        let name = "a_browser_that_leaves_its_side_does_not_read_a_deleted_dock";
        let program = std::env::current_exe().unwrap();
        let status = std::process::Command::new(program)
            .env(FILLS, "165")
            // Memory that goes to the cache of the thread is not filled.
            .env("GLIBC_TUNABLES", "glibc.malloc.tcache_count=0")
            .arg(name)
            .status()
            .unwrap();
        return assert!(status.success(), "{status}");
    }
    let view = view_after_dock_drag(|tab, _| {
        let free = [576., 400.];
        vec![
            vec![PointerMoved(tab)],
            vec![button(true)],
            vec![PointerMoved(free)],
            vec![button(false)],
        ]
    });
    assert_eq!(
        view,
        [0, 1440],
        "a floating browser leaves the view its full width"
    );
}
