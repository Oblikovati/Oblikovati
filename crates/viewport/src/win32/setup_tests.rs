// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn logical_window_extents_scale_without_accepting_overflow() {
    assert_eq!(physical_extent([640, 480], 144).unwrap(), [960, 720]);
    assert_eq!(physical_extent([640, 480], 96).unwrap(), [640, 480]);
    assert!(physical_extent([0, 480], 144).is_err());
    assert!(physical_extent([i32::MAX as u32, 480], 144).is_err());
}

#[test]
fn native_setup_runs_before_the_window_is_visible() {
    for system_frame in [false, true] {
        let visited = Cell::new(false);
        let hidden = |handle| {
            // SAFETY: the window is live during its setup, and the call only reads its state.
            assert_eq!(unsafe { IsWindowVisible(handle as HWND) }, 0);
            visited.set(true);
        };
        let extent = [640, 480];
        let native =
            NativeWindow::create_with_setup("setup visibility", extent, system_frame, hidden)
                .expect("create a native test window");
        assert!(visited.get());
        // SAFETY: `native` owns the window, and the call only reads its state.
        assert_ne!(unsafe { IsWindowVisible(native.hwnd) }, 0);
        assert_eq!(native.style == WS_OVERLAPPEDWINDOW, system_frame);
    }
}
