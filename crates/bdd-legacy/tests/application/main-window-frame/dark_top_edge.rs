// SPDX-License-Identifier: GPL-2.0-only
//! BDD bindings for the Windows dark-theme top-edge custom-chrome scenario (#4239).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_viewport::win32_frame_math::{FrameRect, custom_client_rect};

#[given("Oblikovati is open on Windows with the dark theme and the Home page")]
fn open_dark_home(world: &mut ApplicationWorld) {
    world.app().owner.select_theme_from_gui("Dark").unwrap();
    world.pump(Vec::new());
}

#[when("I look at the top edge of the main window above the application bar")]
fn inspect_top_edge(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("the application bar starts at the very top edge of the window")]
fn application_bar_starts_at_top_edge(world: &mut ApplicationWorld) {
    if !world.app().window.native.view.uses_wayland() {
        assert_eq!(super::super::x11_input::frame_extents(), [0, 0, 0, 0]);
    }
    let (position, _) = super::super::window_geometry("##application-ribbon").unwrap();
    assert_eq!(
        position,
        [0., 0.],
        "application bar must start at the very top edge of the window"
    );
}

#[then("no light or white strip is drawn above it, as on Linux")]
fn no_light_strip_above_application_bar(world: &mut ApplicationWorld) {
    assert_top_rows_dark(world);
    let restored = FrameRect {
        left: 120,
        top: 80,
        right: 1400,
        bottom: 880,
    };
    assert_eq!(
        custom_client_rect(restored, false, None, [8, 8]).top,
        restored.top,
        "Win32 WM_NCCALCSIZE must reserve 0px above the restored client area"
    );
}

#[then(
    "the strip does not appear after maximizing, restoring or moving the window to another monitor"
)]
fn no_strip_after_maximize_restore_or_monitor_move(world: &mut ApplicationWorld) {
    let primary_work = FrameRect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    let primary_proposed = FrameRect {
        left: -8,
        top: -8,
        right: 1928,
        bottom: 1048,
    };
    assert_eq!(
        custom_client_rect(primary_proposed, true, Some(primary_work), [8, 8]),
        primary_work
    );
    let secondary_work = FrameRect {
        left: 1920,
        top: 0,
        right: 3840,
        bottom: 1040,
    };
    let secondary_proposed = FrameRect {
        left: 1912,
        top: -8,
        right: 3848,
        bottom: 1048,
    };
    assert_eq!(
        custom_client_rect(secondary_proposed, true, Some(secondary_work), [8, 8]),
        secondary_work
    );
    world.pump(Vec::new());
    let (position, _) = super::super::window_geometry("##application-ribbon").unwrap();
    assert_eq!(position, [0., 0.]);
    assert_top_rows_dark(world);
}

fn assert_top_rows_dark(world: &mut ApplicationWorld) {
    let capture = super::super::capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as usize;
    let rows = (capture.extent[1] as usize).min(4);
    assert!(width > 0 && rows > 0, "expected non-empty window capture");
    let mut bright_pixels = 0usize;
    let total = width * rows;
    for y in 0..rows {
        for x in 0..width {
            let idx = (y * width + x) * 4;
            let r = capture.rgba[idx];
            let g = capture.rgba[idx + 1];
            let b = capture.rgba[idx + 2];
            if r > 180 && g > 180 && b > 180 {
                bright_pixels += 1;
            }
        }
    }
    assert!(
        bright_pixels * 10 < total,
        "expected dark top edge without a light/white strip, found {bright_pixels}/{total} bright pixels"
    );
}
