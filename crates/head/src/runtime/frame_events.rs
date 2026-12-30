// SPDX-License-Identifier: GPL-2.0-only
//! Divides the input that a slow frame receives into the parts that Dear ImGui needs.

use super::DesktopRuntime;
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The next frames still have to handle events of the window.
    /// Example: true after `push_viewport_event(press)` and before the next frame.
    pub(super) fn has_waiting_events(&self) -> bool {
        !self.frame.pending_events.is_empty()
    }

    /// Take the events of the next frame, and note if they give a button to the GUI.
    pub(super) fn take_next_events(&mut self) -> Vec<ViewportEvent> {
        let frame = &mut self.frame;
        let events = take_frame_events(&mut frame.pending_events, frame.has_open_click);
        frame.has_open_click |= events.iter().any(is_button);
        events
    }
}

/// The events of the next frame; a button or a wheel turn that follows a pointer move waits for one frame more.
///
/// Dear ImGui refuses the press on a tab while the pointer was above another control in the frame
/// before. A slow frame receives the move and the press together, and the click was lost (#4308).
/// The wheel waits too: the panel that the pointer left would take it until the next frame.
/// A release waits, because a window that the user drags would lose the last part of the move.
/// The second press of a frame waits: the GUI has one value for the time between two presses.
/// A key waits for the click before it (`has_open_click`, or a button in the same frame): the
/// owner handles a key at once, but the GUI tells of the click some frames later. F8 thus ran
/// before the click, and the click then selected again (#4429).
///
/// Example: `take_frame_events(&mut pending, false)` with a move and a press leaves the press in `pending`.
pub(super) fn take_frame_events(
    pending: &mut Vec<ViewportEvent>,
    has_open_click: bool,
) -> Vec<ViewportEvent> {
    let mut before = EventsBefore {
        clicked: has_open_click,
        ..Default::default()
    };
    let next = pending.iter().position(|event| before.delay(event));
    let later = next.map(|index| pending.split_off(index));
    std::mem::replace(pending, later.unwrap_or_default())
}

/// What the frame already has before an event.
#[derive(Default)]
struct EventsBefore {
    moved: bool,
    pressed: bool,
    clicked: bool,
}

impl EventsBefore {
    /// Note `event`, and tell if it must wait for the next frame.
    fn delay(&mut self, event: &ViewportEvent) -> bool {
        let ViewportEvent::Input(input) = event else {
            return false;
        };
        let waits = match input {
            ViewportInput::Motion { .. } => false,
            ViewportInput::RepeatedPress(_) => self.moved || self.pressed,
            ViewportInput::Button { .. } | ViewportInput::Wheel { .. } => self.moved,
            _ => self.clicked,
        };
        self.moved |= matches!(input, ViewportInput::Motion { .. });
        self.pressed |= matches!(input, ViewportInput::RepeatedPress(_));
        self.clicked |= is_button(event);
        waits
    }
}

fn is_button(event: &ViewportEvent) -> bool {
    matches!(event, ViewportEvent::Input(ViewportInput::Button { .. }))
}
