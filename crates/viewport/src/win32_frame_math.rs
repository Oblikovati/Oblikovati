// SPDX-License-Identifier: GPL-2.0-only
//! Pure-Rust geometry and hit-test helpers for the Windows custom-chrome window frame (#4239).

/// Axis-aligned integer rectangle matching Win32 `RECT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Perimeter hit-test classification for a custom-chrome Win32 window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomHitTest {
    Client,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Compute the client rectangle for `WM_NCCALCSIZE` on a custom-chrome window (#4239).
///
/// Restored windows claim the entire proposed window rectangle (zero top non-client inset)
/// so Windows DWM does not paint a system-colored top strip above the application bar.
/// Maximized windows clamp to the monitor's work area (`rcWork`), or fall back to insetting
/// the off-screen `WS_THICKFRAME` border if the monitor work area is unavailable.
///
/// ```
/// use oblikovati_viewport::win32_frame_math::{FrameRect, custom_client_rect};
/// let restored = FrameRect { left: 100, top: 80, right: 900, bottom: 680 };
/// assert_eq!(custom_client_rect(restored, false, None, [8, 8]), restored);
/// ```
pub fn custom_client_rect(
    proposed: FrameRect,
    maximized: bool,
    work_area: Option<FrameRect>,
    frame_inset: [i32; 2],
) -> FrameRect {
    if !maximized {
        return proposed;
    }
    if let Some(work) = work_area.filter(|w| w.right > w.left && w.bottom > w.top) {
        return work;
    }
    let [inset_x, inset_y] = [frame_inset[0].max(0), frame_inset[1].max(0)];
    FrameRect {
        left: proposed.left.saturating_add(inset_x),
        top: proposed.top.saturating_add(inset_y),
        right: proposed.right.saturating_sub(inset_x),
        bottom: proposed.bottom.saturating_sub(inset_y),
    }
}

/// Classify a screen-space cursor position for `WM_NCHITTEST` on a custom-chrome window (#4239).
///
/// Because `WM_NCCALCSIZE` eliminates the native non-client border, perimeter resize handles
/// are reported explicitly while restored and disabled when maximized.
///
/// ```
/// use oblikovati_viewport::win32_frame_math::{CustomHitTest, FrameRect, custom_hit_test};
/// let win = FrameRect { left: 100, top: 100, right: 900, bottom: 700 };
/// assert_eq!(custom_hit_test(win, [102, 102], [8, 8], false), CustomHitTest::TopLeft);
/// assert_eq!(custom_hit_test(win, [102, 102], [8, 8], true), CustomHitTest::Client);
/// ```
pub fn custom_hit_test(
    window: FrameRect,
    cursor: [i32; 2],
    border: [i32; 2],
    maximized: bool,
) -> CustomHitTest {
    if maximized {
        return CustomHitTest::Client;
    }
    let [bx, by] = [border[0].max(1), border[1].max(1)];
    let edges = (
        cursor[0] >= window.left && cursor[0] < window.left.saturating_add(bx),
        cursor[0] < window.right && cursor[0] >= window.right.saturating_sub(bx),
        cursor[1] >= window.top && cursor[1] < window.top.saturating_add(by),
        cursor[1] < window.bottom && cursor[1] >= window.bottom.saturating_sub(by),
    );
    hit_test_from_edges(edges)
}

fn hit_test_from_edges(edges: (bool, bool, bool, bool)) -> CustomHitTest {
    match edges {
        (true, _, true, _) => CustomHitTest::TopLeft,
        (_, true, true, _) => CustomHitTest::TopRight,
        (true, _, _, true) => CustomHitTest::BottomLeft,
        (_, true, _, true) => CustomHitTest::BottomRight,
        (true, _, _, _) => CustomHitTest::Left,
        (_, true, _, _) => CustomHitTest::Right,
        (_, _, true, _) => CustomHitTest::Top,
        (_, _, _, true) => CustomHitTest::Bottom,
        _ => CustomHitTest::Client,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_custom_frame_keeps_zero_top_strip() {
        let proposed = FrameRect {
            left: 120,
            top: 90,
            right: 1400,
            bottom: 890,
        };
        let work = FrameRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        assert_eq!(
            custom_client_rect(proposed, false, Some(work), [8, 8]),
            proposed
        );
    }

    #[test]
    fn maximized_custom_frame_clamps_to_monitor_work_area_even_on_secondary_monitor() {
        let proposed = FrameRect {
            left: -1928,
            top: -8,
            right: 8,
            bottom: 1088,
        };
        let work = FrameRect {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1040,
        };
        assert_eq!(custom_client_rect(proposed, true, Some(work), [8, 8]), work);
    }

    #[test]
    fn maximized_custom_frame_falls_back_to_frame_inset_when_work_area_missing() {
        let proposed = FrameRect {
            left: -8,
            top: -8,
            right: 1928,
            bottom: 1048,
        };
        assert_eq!(
            custom_client_rect(proposed, true, None, [8, 8]),
            FrameRect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            }
        );
    }

    #[test]
    fn hit_test_covers_all_eight_restored_edges_and_disables_when_maximized() {
        let win = FrameRect {
            left: 100,
            top: 100,
            right: 900,
            bottom: 700,
        };
        let border = [8, 8];
        assert_eq!(
            custom_hit_test(win, [100, 100], border, false),
            CustomHitTest::TopLeft
        );
        assert_eq!(
            custom_hit_test(win, [899, 100], border, false),
            CustomHitTest::TopRight
        );
        assert_eq!(
            custom_hit_test(win, [100, 699], border, false),
            CustomHitTest::BottomLeft
        );
        assert_eq!(
            custom_hit_test(win, [899, 699], border, false),
            CustomHitTest::BottomRight
        );
        assert_eq!(
            custom_hit_test(win, [102, 400], border, false),
            CustomHitTest::Left
        );
        assert_eq!(
            custom_hit_test(win, [895, 400], border, false),
            CustomHitTest::Right
        );
        assert_eq!(
            custom_hit_test(win, [500, 102], border, false),
            CustomHitTest::Top
        );
        assert_eq!(
            custom_hit_test(win, [500, 695], border, false),
            CustomHitTest::Bottom
        );
        assert_eq!(
            custom_hit_test(win, [500, 120], border, false),
            CustomHitTest::Client
        );
        assert_eq!(
            custom_hit_test(win, [100, 100], border, true),
            CustomHitTest::Client
        );
    }
}
