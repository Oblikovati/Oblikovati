// SPDX-License-Identifier: GPL-2.0-only
//! The identity of a display, to keep the settings of each one (#4405).

/// The output of the computer and the size of the glass. Another display on the same output has
/// usually another size.
pub(crate) fn display_identity(output: &str, [width, height]: [i64; 2]) -> String {
    format!("{output} {width}x{height} mm")
}

/// The index of the display with the middle of the window. A display is its left, top, width, and
/// height in pixels.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn display_below(
    displays: impl IntoIterator<Item = [i32; 4]>,
    [left, top, right, bottom]: [i32; 4],
) -> Option<usize> {
    let middle = [left + (right - left) / 2, top + (bottom - top) / 2];
    displays.into_iter().position(|[x, y, width, height]| {
        (x..x + width).contains(&middle[0]) && (y..y + height).contains(&middle[1])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_of_the_window_tells_the_display() {
        let displays = [[0, 0, 800, 600], [800, 0, 800, 600]];
        assert_eq!(display_below(displays, [0, 0, 700, 500]), Some(0));
        assert_eq!(display_below(displays, [500, 0, 1300, 500]), Some(1));
        assert_eq!(display_below(displays, [5000, 0, 5800, 500]), None);
    }

    #[test]
    fn two_displays_on_one_output_have_two_names() {
        let small = display_identity("DP-1", [527, 296]);
        assert_eq!(small, "DP-1 527x296 mm");
        assert_ne!(small, display_identity("DP-1", [698, 393]));
    }
}
