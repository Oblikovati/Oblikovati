// SPDX-License-Identifier: GPL-2.0-only
//! Keeps the input of different frames apart in Dear ImGui (#4429).
//!
//! The library handles a press and the move after it in two frames. When a slow frame receives a
//! complete drag, the move waits in the library until the next frame, and that frame also brings
//! the release. The library then handles the move and the release together: no frame shows the
//! moved pointer with the button down, and the drag has no effect. In the same way, a second click
//! got its move and its press in one frame. Thus new input waits until the library has no old input,
//! when one of them moves or presses the pointer.
//!
//! A panel needs more frames: it leaves its dock, it goes below the pointer, and it finds the place
//! where it can dock. A release before that left the panel floating (#4405).

use super::{GuiFrameEngine, GuiFrameRequest};
use crate::GuiInputEvent;
use std::collections::VecDeque;

/// The frames that a moved panel needs to find its dock.
const DOCK_FRAMES: u8 = 3;

/// What the library still does with the input of the earlier frames.
#[derive(Clone, Copy, Debug, Default)]
struct LibraryWork {
    has_input: bool,
    moves_panel: bool,
    /// The button is down on the tab of a docked panel, and the next move can take the panel out.
    holds_tab: bool,
}

/// The input of earlier frames, one entry for each frame.
#[derive(Debug, Default)]
pub(crate) struct InputPace {
    waiting: VecDeque<Vec<GuiInputEvent>>,
    /// The input that the library still has can include the pointer.
    has_pointer: bool,
    /// The frames without new input after the last input that the library received.
    quiet_frames: u8,
}

impl InputPace {
    /// The input for this frame, or `None` when the frame can use its own `events`.
    ///
    /// Example: `pace.next(&[release], work)` gives no event while the library holds a move.
    fn next(&mut self, events: &[GuiInputEvent], work: LibraryWork) -> Option<Vec<GuiInputEvent>> {
        self.has_pointer &= work.has_input;
        self.count_quiet_frame(events, work.has_input);
        let parts = split_before_release(events, work.moves_panel || work.holds_tab);
        if self.waiting.is_empty() && parts.len() < 2 && self.can_join(events, work) {
            self.has_pointer |= !only_keys(events);
            return None;
        }
        self.waiting.extend(parts);
        let first = self.waiting.front().map_or(&[][..], Vec::as_slice);
        if work.has_input || self.must_hold(first, work) {
            return Some(Vec::new());
        }
        Some(self.take_next())
    }

    fn count_quiet_frame(&mut self, events: &[GuiInputEvent], library_is_busy: bool) {
        let gives_none =
            events.is_empty() || !self.waiting.is_empty() || starts_with_release(events);
        self.quiet_frames = if gives_none && !library_is_busy {
            self.quiet_frames.saturating_add(1)
        } else {
            0
        };
    }

    fn can_join(&self, events: &[GuiInputEvent], work: LibraryWork) -> bool {
        // The library keeps typed keys in order without help, and a wait would only add frames.
        let in_order = !work.has_input || (!self.has_pointer && only_keys(events));
        in_order && !self.must_hold(events, work)
    }

    fn must_hold(&self, events: &[GuiInputEvent], work: LibraryWork) -> bool {
        work.moves_panel && self.quiet_frames <= DOCK_FRAMES && starts_with_release(events)
    }

    fn take_next(&mut self) -> Vec<GuiInputEvent> {
        let mut next = self.waiting.pop_front().unwrap_or_default();
        // The library handles all moves of a frame, thus a slow window does not stay behind.
        while self
            .waiting
            .front()
            .is_some_and(|after| can_share(&next, after))
        {
            next.extend(self.waiting.pop_front().unwrap_or_default());
        }
        self.has_pointer = !only_keys(&next);
        self.quiet_frames = 0;
        next
    }

    pub(super) fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }
}

fn is_release(event: &GuiInputEvent) -> bool {
    matches!(event, GuiInputEvent::PointerButton { pressed: false, .. })
}

fn starts_with_release(events: &[GuiInputEvent]) -> bool {
    events.first().is_some_and(is_release)
}

/// The release of a drag gets its own frame, because it can need a wait of its own. A drag is a move
/// with the button down. A sketch keeps the press of its click, and the release comes here alone: it
/// ends no drag, thus it does not wait. `held` tells that an earlier press holds a panel.
fn split_before_release(events: &[GuiInputEvent], mut held: bool) -> Vec<Vec<GuiInputEvent>> {
    let mut parts = vec![Vec::new()];
    let mut drags = false;
    for event in events {
        if is_release(event) && drags {
            parts.push(Vec::new());
        }
        if let GuiInputEvent::PointerButton { pressed, .. } = event {
            held = *pressed;
        }
        drags = held && (drags || matches!(event, GuiInputEvent::PointerMoved(_)));
        parts.last_mut().expect("one part").push(event.clone());
    }
    parts.retain(|part| !part.is_empty());
    parts
}

fn can_share(first: &[GuiInputEvent], second: &[GuiInputEvent]) -> bool {
    [only_moves as fn(&[GuiInputEvent]) -> bool, only_keys]
        .iter()
        .any(|is_kind| is_kind(first) && is_kind(second))
}

fn only_keys(events: &[GuiInputEvent]) -> bool {
    events.iter().all(|event| {
        matches!(
            event,
            GuiInputEvent::Key { .. } | GuiInputEvent::Text(_) | GuiInputEvent::Modifiers(_)
        )
    })
}

fn only_moves(events: &[GuiInputEvent]) -> bool {
    events.iter().all(|event| {
        matches!(
            event,
            GuiInputEvent::PointerMoved(_) | GuiInputEvent::Modifiers(_)
        )
    })
}

impl GuiFrameEngine {
    /// The request with the input that this frame can handle, when that is not its own input.
    pub(super) fn paced_request(&mut self, request: &GuiFrameRequest) -> Option<GuiFrameRequest> {
        let work = LibraryWork {
            has_input: crate::widget_abi::library_has_input(&self.context),
            moves_panel: crate::context_owner::library_moves_panel(&self.context),
            holds_tab: crate::context_owner::library_holds_tab(&self.context),
        };
        let events = self.frame_state.input_pace.next(&request.events, work)?;
        Some(GuiFrameRequest {
            events,
            ..request.clone()
        })
    }
}

#[cfg(test)]
#[path = "input_pace_tests.rs"]
mod tests;
