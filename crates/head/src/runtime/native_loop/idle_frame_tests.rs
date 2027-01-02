// SPDX-License-Identifier: GPL-2.0-only
//! A window without a change must not draw (#4429).

use super::*;
use std::time::Duration;

const IDLE: Duration = Duration::from_millis(250);
/// The first frames load the fonts and arrange the panels.
const START_FRAMES: usize = 200;

fn step_until_idle(
    window: &mut NativeLoopContext,
    desktop: &mut DesktopRuntime<NativeDocumentFiles>,
) {
    for _ in 0..START_FRAMES {
        window.wait_for_change(HeadOptions::default()).unwrap();
        window.pump_events(desktop).unwrap();
        window.render_frame_step(desktop).unwrap();
        if window.pace.wait() == IDLE {
            return;
        }
    }
    panic!(
        "the window draws after {START_FRAMES} frames: {:?}",
        window.pace
    );
}

#[test]
fn an_idle_window_presents_only_a_damaged_picture_and_a_worker_ends_its_wait() {
    let _gui = crate::runtime::tests::lock_gui_runtime();
    let mut desktop = init_desktop_runtime(&[]).unwrap();
    let (mut window, _) = open_prepared_context(&mut desktop, true).expect("a native window");
    step_until_idle(&mut window, &mut desktop);

    let shown = window.view.completed_generations();
    assert!(shown.is_some());
    window.render_frame_step(&mut desktop).unwrap();
    assert_eq!(window.view.completed_generations(), shown);

    window.settle_for_capture(&mut desktop).unwrap();
    window.capture().expect("the picture of the last frame");

    window.state.shown = None;
    window.render_frame_step(&mut desktop).unwrap();
    assert_ne!(window.view.completed_generations(), shown);

    step_until_idle(&mut window, &mut desktop);
    window.wake.wake().unwrap();
    window.wait_for_change(HeadOptions::default()).unwrap();
    assert!(window.pace.wait() < IDLE);
}
