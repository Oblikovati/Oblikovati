// SPDX-License-Identifier: GPL-2.0-only
//! How long the window waits before its next frame. A window without a change must not use the
//! processor, thus it waits for an event and looks only sometimes at its timed effects (#4429).

use oblikovati_gui::GuiFrameActivity;
use oblikovati_viewport::ViewportReady;
use std::time::Duration;

/// A change of one frame can cause a change in the next ones, for example a new layout.
const SETTLE_FRAMES: u8 = 4;
/// The time between two frames of an animation.
const ANIMATION_WAIT: Duration = Duration::from_millis(16);
/// A tooltip or a text cursor changes some time after the last input.
const INTERACTION_WAIT: Duration = Duration::from_millis(50);
/// A frame counts 250 ms at the most, thus a longer wait would stop the clock of the effects.
const IDLE_WAIT: Duration = Duration::from_millis(250);

/// The number of frames since the last change, and the reasons for a next frame.
#[derive(Debug, Default)]
pub(super) struct FramePace {
    quiet_frames: u8,
    waits_for_effect: bool,
    has_input: bool,
}

impl FramePace {
    /// Note what ended the wait: input and the signal of a worker start a series of fast frames.
    ///
    /// Example: `pace.note_wait(view.wait_events(&wake, Some(pace.wait()))?)`.
    pub(super) fn note_wait(&mut self, ready: ViewportReady) {
        if ready.native_events || ready.worker_wake {
            self.quiet_frames = 0;
        }
    }

    /// Note one frame; `is_new` tells that its picture is different from the one before.
    ///
    /// Example: `pace.note_frame(presented, output.activity)` after the presentation.
    pub(super) fn note_frame(&mut self, is_new: bool, activity: GuiFrameActivity) {
        self.waits_for_effect = activity.needs_frame();
        self.has_input = activity.queued_input;
        self.quiet_frames = if activity.queued_input {
            0
        } else if is_new {
            self.frames_after_new_picture()
        } else {
            self.quiet_frames.saturating_add(1)
        };
    }

    /// A picture that changes at rest is a timed effect, for example the blink of a text cursor.
    /// It gets one fast frame. A second new picture is an animation, which gets all of them.
    fn frames_after_new_picture(&self) -> u8 {
        if self.quiet_frames >= SETTLE_FRAMES {
            return SETTLE_FRAMES - 1;
        }
        0
    }

    /// The GUI still has input for its next frames.
    ///
    /// Example: true after a click, which needs one frame for the press and one for the release.
    pub(super) fn has_input(&self) -> bool {
        self.has_input
    }

    /// The longest time to the next frame; an event ends the wait before it.
    ///
    /// Example: 16 ms after a change, and 250 ms when nothing moves.
    pub(super) fn wait(&self) -> Duration {
        if self.quiet_frames < SETTLE_FRAMES {
            return ANIMATION_WAIT;
        }
        if self.waits_for_effect {
            return INTERACTION_WAIT;
        }
        IDLE_WAIT
    }
}

#[cfg(test)]
mod tests;
