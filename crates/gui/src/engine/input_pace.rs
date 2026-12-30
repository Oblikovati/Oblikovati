// SPDX-License-Identifier: GPL-2.0-only
//! Keeps the input of different frames apart in Dear ImGui (#4429).
//!
//! The library handles a press and the move after it in two frames. When a slow frame receives a
//! complete drag, the move waits in the library until the next frame, and that frame also brings
//! the release. The library then handles the move and the release together: no frame shows the
//! moved pointer with the button down, and the drag has no effect. In the same way, a second click
//! got its move and its press in one frame. Thus new input waits until the library has no old input,
//! when one of them moves or presses the pointer.

use super::{GuiFrameEngine, GuiFrameRequest};
use crate::GuiInputEvent;
use std::collections::VecDeque;

/// The input of earlier frames, one entry for each frame.
#[derive(Debug, Default)]
pub(crate) struct InputPace {
    waiting: VecDeque<Vec<GuiInputEvent>>,
    /// The input that the library still has can include the pointer.
    has_pointer: bool,
}

impl InputPace {
    /// The input for this frame, or `None` when the frame can use its own `events`.
    ///
    /// Example: `pace.next(&[release], true)` gives no event while the library holds a move.
    fn next(
        &mut self,
        events: &[GuiInputEvent],
        library_is_busy: bool,
    ) -> Option<Vec<GuiInputEvent>> {
        self.has_pointer &= library_is_busy;
        // The library keeps typed keys in order without help, and a wait would only add frames.
        let can_join = !library_is_busy || (!self.has_pointer && only_keys(events));
        if can_join && self.waiting.is_empty() {
            self.has_pointer |= !only_keys(events);
            return None;
        }
        if !events.is_empty() {
            self.waiting.push_back(events.to_vec());
        }
        let next = (!library_is_busy).then(|| self.take_next());
        Some(next.unwrap_or_default())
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
        next
    }

    pub(super) fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }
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
        let is_busy = crate::widget_abi::library_has_input(&self.context);
        let events = self.frame_state.input_pace.next(&request.events, is_busy)?;
        Some(GuiFrameRequest {
            events,
            ..request.clone()
        })
    }
}

#[cfg(test)]
#[path = "input_pace_tests.rs"]
mod tests;
