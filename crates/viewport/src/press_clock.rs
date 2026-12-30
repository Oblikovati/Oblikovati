// SPDX-License-Identifier: GPL-2.0-only
//! Tells if two presses came fast one after the other, by the clock of the display server.
//!
//! A slow window reads both clicks of a double-click many milliseconds after the user made them,
//! and it needs some frames for each. Measured in frames, a double-click became two clicks (#4429).

use crate::ViewportButton;
use std::cell::Cell;

/// The longest time between the two presses of a double-click, as in Dear ImGui.
const REPEAT_LIMIT_MS: u32 = 300;

/// The last press of a window: its button, and its time in milliseconds of the server.
#[derive(Debug, Default)]
pub(crate) struct PressClock(Cell<Option<(ViewportButton, u32)>>);

impl PressClock {
    /// Note a press, and tell if it came fast after a press of the same button.
    ///
    /// Example: `clock.is_repeated(ViewportButton::Left, 1200)` after a press at 1100 is true.
    pub(crate) fn is_repeated(&self, button: ViewportButton, time_ms: u32) -> bool {
        let last = self.0.replace(Some((button, time_ms)));
        // The clock of the server starts again at zero after 49 days.
        last.is_some_and(|(before, at)| {
            before == button && time_ms.wrapping_sub(at) < REPEAT_LIMIT_MS
        })
    }
}

#[cfg(test)]
mod tests {
    use super::PressClock;
    use crate::ViewportButton::{Left, Right};

    #[test]
    fn a_fast_press_of_the_same_button_is_repeated() {
        let clock = PressClock::default();
        let presses = [(Left, 5000), (Left, 5110), (Left, 5410), (Right, 5420)];
        let found = presses.map(|(button, time)| clock.is_repeated(button, time));
        assert_eq!(found, [false, true, false, false]);
    }

    #[test]
    fn the_clock_of_the_server_can_start_again() {
        let clock = PressClock::default();
        assert!(!clock.is_repeated(Left, u32::MAX - 50));
        assert!(clock.is_repeated(Left, 60));
    }
}
