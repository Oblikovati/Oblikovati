// SPDX-License-Identifier: GPL-2.0-only
//! Keeps the requests of the clients behind the input that came before them (#4429).
//!
//! A click needs some frames: Dear ImGui handles the move, the press, and the release one after
//! the other, and a menu shows its rows one frame later. A request that came after the click got
//! its answer before these frames, thus it read, or changed, the state before the click. Each
//! client had to guess how long a click takes, and a slow computer made the guess wrong.

/// The frames without input that a control needs to show the effect of the last input.
const QUIET_FRAMES: u8 = 2;
/// Input that does not stop, for example a drag, must not hold the clients for more frames than
/// this. Only the frames that receive new input count: a text that came at one time needs one
/// frame or more for each letter, and its end is certain.
const LONGEST_DELAY: u8 = 12;

/// The input that a frame has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FrameInput {
    /// The window received events after the last frame.
    pub(super) is_new: bool,
    /// The GUI still has events of an earlier frame.
    pub(super) is_left: bool,
}

/// Decides for each frame if the requests of the clients get their answers.
#[derive(Debug, Default)]
pub(super) struct RequestOrder {
    quiet: u8,
    /// The frames with new input since the last answer.
    delayed: u8,
    holds: bool,
}

impl RequestOrder {
    /// Note the next frame, and tell if all input before it had its effect.
    ///
    /// Example: `order.admits(FrameInput { is_new: true, is_left: false })` is false in the frame of
    /// a click.
    pub(super) fn admits(&mut self, input: FrameInput) -> bool {
        self.quiet = if input.is_new || input.is_left {
            0
        } else {
            self.quiet.saturating_add(1)
        };
        let admits = self.quiet >= QUIET_FRAMES || self.delayed >= LONGEST_DELAY;
        self.delayed = if admits {
            0
        } else {
            self.delayed + u8::from(input.is_new)
        };
        self.holds = !admits;
        admits
    }

    /// The last frame delayed the requests, thus the next one must come without a pause.
    pub(super) fn delays(&self) -> bool {
        self.holds
    }
}

#[cfg(test)]
mod tests;
