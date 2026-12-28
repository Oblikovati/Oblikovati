// SPDX-License-Identifier: GPL-2.0-only
//! Navigation wheel hit testing.
use super::*;
#[test]
fn the_full_ring_has_its_tools_where_a_pointer_finds_them() {
    assert_eq!(tool_at(WheelLayout::Full, [0., -0.4]), Some("Zoom"));
    assert_eq!(tool_at(WheelLayout::Full, [0.4, 0.]), Some("Orbit"));
    assert_eq!(tool_at(WheelLayout::Full, [0., -0.1]), Some("Center"));
    assert_eq!(tool_at(WheelLayout::Full, [0.1, 0.1]), Some("Walk"));
    assert_eq!(tool_at(WheelLayout::Full, [-0.1, 0.1]), Some("Look"));
    assert_eq!(tool_at(WheelLayout::Full, [-0.1, -0.1]), Some("Up Down"));
    assert_eq!(tool_at(WheelLayout::Full, [0.6, 0.]), None);
}
#[test]
fn the_mini_ring_has_rewind_on_its_right() {
    assert_eq!(
        tool_at(WheelLayout::MiniViewObject, [0.3, 0.]),
        Some("Rewind")
    );
    assert!(WheelLayout::MiniFull.tools().0.len() > WheelLayout::MiniViewObject.tools().0.len());
    assert!(WheelLayout::MiniFull.side() < WheelLayout::Full.side());
}

#[test]
fn wheel_overlay_records_layout_segments_and_scaled_bounds() {
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [1000., 800.];
    ctx.fonts().build_rgba32_texture();
    let mut wheel = NavigationWheel::default();

    let capture = |ctx: &mut crate::test_context::TestContext, wheel: &NavigationWheel| {
        let guard = crate::accessibility::begin_frame_capture();
        {
            let ui = ctx.frame();
            ui.window("##probe").build(|| {
                wheel.draw(ui, [400., 300.], wheel.side(), None);
            });
        }
        ctx.render();
        crate::accessibility::finish_frame_capture(guard, [1., 1.])
            .into_iter()
            .find(|w| w.label == "Navigation Wheel Overlay")
            .expect("Navigation Wheel Overlay annotation")
    };

    let full_normal = capture(&mut ctx, &wheel);
    assert_eq!(
        full_normal.value.as_deref(),
        Some("Full Navigation Wheel (8)")
    );
    let normal_w = full_normal.bounds[2] - full_normal.bounds[0];

    wheel.options.big_size = 2; // Large
    let full_large = capture(&mut ctx, &wheel);
    assert!(full_large.bounds[2] - full_large.bounds[0] > normal_w + 20.);

    wheel.layout = WheelLayout::MiniViewObject;
    let mini_normal = capture(&mut ctx, &wheel);
    assert_eq!(
        mini_normal.value.as_deref(),
        Some("Mini View Object Wheel (4)")
    );
    let mini_w = mini_normal.bounds[2] - mini_normal.bounds[0];
    assert!(mini_w < normal_w);

    wheel.layout = WheelLayout::MiniFull;
    let mini_full = capture(&mut ctx, &wheel);
    assert_eq!(
        mini_full.value.as_deref(),
        Some("Mini Full Navigation Wheel (8)")
    );
}
