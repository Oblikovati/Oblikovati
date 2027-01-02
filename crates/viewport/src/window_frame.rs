// SPDX-License-Identifier: GPL-2.0-only
//! Window-manager operations for the application frame.

/// The smallest client size that every window system gives to the main window, in logical points.
/// At this width the ribbon has room for its panel buttons and puts the last tabs into a list,
/// and all controls of the application bar stay in reach (#4429).
///
/// ```
/// let [width, height] = oblikovati_viewport::LEAST_WINDOW_SIZE;
/// assert!(width <= 480 && height <= 480, "half of a small display");
/// ```
pub const LEAST_WINDOW_SIZE: [u32; 2] = [480, 480];

/// The least size in pixels of a display with this number of dots for each inch.
///
/// Example: `least_window_pixels(144)` is one and a half times the logical size.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn least_window_pixels(dots_per_inch: u32) -> [i32; 2] {
    LEAST_WINDOW_SIZE.map(|points| ((points * dots_per_inch.max(96) + 48) / 96) as i32)
}

/// A window action requested by its application bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportWindowAction {
    /// Hide the window in the taskbar.
    Minimize,
    /// Toggle between the restored and maximized states.
    ToggleMaximize,
    /// Ask the window manager to move the restored window from the current pointer.
    Move,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_least_size_follows_the_dots_of_the_display() {
        let [width, height] = LEAST_WINDOW_SIZE.map(|points| points as i32);
        assert_eq!(least_window_pixels(96), [width, height]);
        assert_eq!(least_window_pixels(192), [2 * width, 2 * height]);
        assert_eq!(
            least_window_pixels(0),
            [width, height],
            "a display without a number"
        );
    }
}
