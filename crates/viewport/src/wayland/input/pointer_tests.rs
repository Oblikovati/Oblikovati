// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Wayland pointer button, resize edge, and scroll step helpers.

use super::*;

#[test]
fn decode_button_and_all_resize_edges_cover_frame_borders() {
    assert_eq!(decode_button(BTN_LEFT), Some(ViewportButton::Left));
    assert_eq!(decode_button(BTN_RIGHT), Some(ViewportButton::Right));
    assert_eq!(decode_button(BTN_MIDDLE), Some(ViewportButton::Middle));
    assert_eq!(decode_button(999), None);
    let cases = [
        ([1, 1], Some((ResizeEdge::TopLeft, CursorIcon::NwResize))),
        ([638, 2], Some((ResizeEdge::TopRight, CursorIcon::NeResize))),
        (
            [2, 478],
            Some((ResizeEdge::BottomLeft, CursorIcon::SwResize)),
        ),
        (
            [638, 478],
            Some((ResizeEdge::BottomRight, CursorIcon::SeResize)),
        ),
        ([2, 200], Some((ResizeEdge::Left, CursorIcon::WResize))),
        ([638, 200], Some((ResizeEdge::Right, CursorIcon::EResize))),
        ([200, 2], Some((ResizeEdge::Top, CursorIcon::NResize))),
        ([200, 478], Some((ResizeEdge::Bottom, CursorIcon::SResize))),
        ([-1, 10], None),
        ([640, 10], None),
        ([570, 16], None),
    ];
    for (pt, expected) in cases {
        assert_eq!(resize_edge(pt, [640, 480], 6), expected, "pt={pt:?}");
    }
}

#[test]
fn scroll_steps_handles_value120_discrete_continuous_and_stop() {
    let mut carry = 0.;
    let tick = AxisScroll {
        absolute: 2.,
        value120: -60,
        ..Default::default()
    };
    assert_eq!(scroll_steps(tick, &mut carry), 0);
    assert_eq!(scroll_steps(tick, &mut carry), 1);
    let discrete = AxisScroll {
        discrete: -2,
        ..Default::default()
    };
    assert_eq!(scroll_steps(discrete, &mut carry), 2);
    let continuous = AxisScroll {
        absolute: -24.,
        stop: true,
        ..Default::default()
    };
    assert_eq!(scroll_steps(continuous, &mut carry), 2);
    assert_eq!(carry, 0.);
}
