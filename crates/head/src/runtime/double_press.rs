// SPDX-License-Identifier: GPL-2.0-only
//! The one rule for a double-click in the view, for each tool that takes the presses (#4430).

use oblikovati_foundation::Instant;
use std::time::Duration;

/// The longest time between two presses of a client, which have no time of the window.
pub(super) const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(500);
/// The pointer can move a small distance between the two presses, in pixels.
const DOUBLE_CLICK_REACH: i32 = 4;

/// The last press of the button, until a second press makes it a double-click.
#[derive(Default)]
pub(super) struct LastPress {
    before: Option<(Instant, [i32; 2])>,
    /// The window tells before each press if it came fast after the press before it.
    is_repeated: bool,
}

impl LastPress {
    /// Keep what the window told about the time of the next press.
    pub(super) fn note_clock(&mut self, is_repeated: bool) {
        self.is_repeated = is_repeated;
    }

    /// Whether a press at `position` is the second one of a double-click.
    ///
    /// The window measures the time between two presses of the user. The time at which the frames
    /// handle them is longer when the frames are slow, and the double-click was then lost.
    pub(super) fn is_doubled_by(&mut self, now: Instant, position: [i32; 2]) -> bool {
        let is_repeated = std::mem::take(&mut self.is_repeated);
        let is_double = self.before.take().is_some_and(|(before, at)| {
            let is_near = |axis: usize| (position[axis] - at[axis]).abs() <= DOUBLE_CLICK_REACH;
            let is_fast = is_repeated || now.duration_since(before) <= DOUBLE_CLICK_TIME;
            is_fast && is_near(0) && is_near(1)
        });
        if !is_double {
            self.before = Some((now, position));
        }
        is_double
    }

    /// Make the last press older, as in a window with slow frames.
    #[cfg(test)]
    pub(super) fn age(&mut self, time: Duration) {
        let press = self.before.as_mut();
        let press = press.expect("the first press");
        press.0 = press.0.checked_sub(time).expect("a time after the start");
    }
}

#[cfg(test)]
#[path = "tests/double_press_tests.rs"]
mod tests;
