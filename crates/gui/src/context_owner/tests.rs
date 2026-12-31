// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[derive(Default)]
struct FakeActivityWindows {
    context: imgui::sys::ImGuiContext,
    window: imgui::sys::ImGuiWindow,
}
#[test]
fn native_activity_reads_require_owned_context_and_window_entries() {
    let _lease = crate::test_context::acquire();
    assert!(
        frame_activity()
            .unwrap_err()
            .contains("live exclusive context")
    );
    let mut fixture = FakeActivityWindows::default();
    assert!(!pending_window_layout(&fixture.context).unwrap());
    fixture.context.Windows.Size = -1;
    assert!(pending_window_layout(&fixture.context).is_err());
    fixture.context.Windows.Size = 1;
    assert!(pending_window_layout(&fixture.context).is_err());
    let mut entry = std::ptr::null_mut();
    fixture.context.Windows.Data = &mut entry;
    assert!(pending_window_layout(&fixture.context).is_err());
    entry = &mut fixture.window;
    assert!(!entry.is_null());
    fixture.window.Active = true;
    fixture.window.HiddenFramesCanSkipItems = 1;
    assert!(!pending_window_layout(&fixture.context).unwrap());
    fixture.window.HiddenFramesCannotSkipItems = 1;
    assert!(pending_window_layout(&fixture.context).unwrap());
    fixture.window.Active = false;
    assert!(!pending_window_layout(&fixture.context).unwrap());
}
#[test]
fn native_activity_includes_each_interactive_timer_source() {
    let mut fixture = FakeActivityWindows::default();
    assert!(!interactive_context(&fixture.context));
    fixture.context.ActiveId = 1;
    assert!(interactive_context(&fixture.context));
    fixture.context.ActiveId = 0;
    fixture.context.HoveredId = 1;
    assert!(interactive_context(&fixture.context));
    fixture.context.HoveredId = 0;
    fixture.context.IO.WantTextInput = true;
    assert!(interactive_context(&fixture.context));
    fixture.context.IO.WantTextInput = false;
    fixture.context.IO.MouseDown[0] = true;
    assert!(interactive_context(&fixture.context));
    fixture.context.IO.MouseDown[0] = false;
    fixture.context.MovingWindow = &mut fixture.window;
    assert!(interactive_context(&fixture.context));
    fixture.context.MovingWindow = std::ptr::null_mut();
    fixture.context.WheelingWindowReleaseTimer = 0.1;
    assert!(interactive_context(&fixture.context));
}

#[test]
fn only_active_windows_with_pending_layout_request_another_frame() {
    let mut fixture = FakeActivityWindows::default();
    fixture.window.Active = true;
    assert!(!window_needs_layout(&fixture.window));
    fixture.window.AutoFitFramesX = 1;
    assert!(window_needs_layout(&fixture.window));
    fixture.window.AutoFitFramesX = 0;
    fixture.window.AutoFitFramesY = 1;
    assert!(window_needs_layout(&fixture.window));
    fixture.window.AutoFitFramesY = 0;
    fixture.window.HiddenFramesCannotSkipItems = 1;
    assert!(window_needs_layout(&fixture.window));
    fixture.window.Active = false;
    assert!(!window_needs_layout(&fixture.window));
}

#[test]
fn pending_dock_requests_require_a_follow_up_frame() {
    let mut fixture = FakeActivityWindows::default();
    assert!(!pending_docking(&fixture.context));
    fixture.context.DockContext.Requests.Size = 1;
    assert!(pending_docking(&fixture.context));
    fixture.context.DockContext.Requests.Size = 0;
    fixture.context.DockContext.WantFullRebuild = true;
    assert!(pending_docking(&fixture.context));
}

/// Show a window for some frames while the left button drags from `press`; give its last place.
fn place_after_drag(context: &mut imgui::Context, press: [f32; 2]) -> [f32; 2] {
    let mut place = [0.; 2];
    for frame in 0..6_u8 {
        let io = context.io_mut();
        io.display_size = [800., 600.];
        io.delta_time = 1. / 60.;
        let travel = 30. * f32::from(frame.saturating_sub(2));
        io.add_mouse_pos_event([press[0] + travel, press[1]]);
        io.add_mouse_button_event(imgui::MouseButton::Left, frame > 1 && frame < 5);
        let ui = context.frame();
        ui.window("Dialog")
            .position([100., 100.], imgui::Condition::Once)
            .size([300., 200.], imgui::Condition::Once)
            .build(|| place = ui.window_pos());
        context.render();
    }
    place
}

/// The Open dialog went off the screen with a drag beside its list (#4405).
#[test]
fn a_drag_moves_a_window_by_its_title_bar_only() {
    let _lease = crate::test_context::acquire();
    let mut context = create_owner_context().unwrap();
    context.set_ini_filename(None);
    context.fonts().build_rgba32_texture();
    assert_eq!(place_after_drag(&mut context, [200., 220.]), [100., 100.]);
    let moved = place_after_drag(&mut context, [200., 108.]);
    assert!(moved[0] > 110., "drag of the title bar: {moved:?}");
}
