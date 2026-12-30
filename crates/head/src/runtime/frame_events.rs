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
}

/// The events of the next frame; a button or a wheel turn that follows a pointer move waits for one frame more.
///
/// Dear ImGui refuses the press on a tab while the pointer was above another control in the frame
/// before. A slow frame receives the move and the press together, and the click was lost (#4308).
/// The wheel waits too: the panel that the pointer left would take it until the next frame.
/// A release waits, because a window that the user drags would lose the last part of the move.
/// The second press of a frame waits: the GUI has one value for the time between two presses.
///
/// Example: `take_frame_events(&mut pending)` with a move and a press leaves the press in `pending`.
pub(super) fn take_frame_events(pending: &mut Vec<ViewportEvent>) -> Vec<ViewportEvent> {
    let (mut moved, mut pressed) = (false, false);
    let next = pending.iter().position(|event| match event {
        ViewportEvent::Input(ViewportInput::Motion { .. }) => {
            moved = true;
            false
        }
        ViewportEvent::Input(ViewportInput::RepeatedPress(_)) => {
            moved || std::mem::replace(&mut pressed, true)
        }
        ViewportEvent::Input(ViewportInput::Button { .. } | ViewportInput::Wheel { .. }) => moved,
        _ => false,
    });
    let later = next.map(|index| pending.split_off(index));
    std::mem::replace(pending, later.unwrap_or_default())
}
