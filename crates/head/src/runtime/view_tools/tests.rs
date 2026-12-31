// SPDX-License-Identifier: GPL-2.0-only
//! The tools of the view on the live runtime: typed numbers, drags, and the panels (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{frame, pixel_at, runtime_over_box};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn start(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

fn in_perspective() -> Runtime {
    let mut rt = runtime_over_box();
    let mut camera = rt.workspace.camera().clone();
    camera.orthographic = false;
    rt.show_view(camera);
    rt
}

fn angles(rt: &Runtime) -> [f64; 2] {
    angles::angles_of(rt.workspace.camera()).unwrap()
}

fn drag(rt: &mut Runtime, by: [i32; 2]) {
    let from = pixel_at(rt, [1.8, 0.8]);
    let to = [from[0] + by[0], from[1] + by[1]];
    let modifiers = ViewportModifiers::default();
    let press = |position, pressed| ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers,
    };
    let motion = ViewportInput::Motion {
        position: to,
        modifiers,
    };
    for input in [press(from, true), motion, press(to, false)] {
        rt.route_viewport_events(&[ViewportEvent::Input(input)]);
        frame(rt);
    }
}

#[test]
fn typed_angles_put_the_eye_there_and_the_view_comes_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = in_perspective();
    let before = rt.workspace.camera().clone();
    start(&mut rt, "View.AzimuthElevation");
    assert_eq!(rt.submit_repl_line("30 20").error, "");
    let found = angles(&rt);
    assert!((found[0] - 30.0).abs() < 1e-9 && (found[1] - 20.0).abs() < 1e-9);
    assert_eq!(rt.submit_repl_line("r 5").error, "");
    assert!((angles(&rt)[0] - 35.0).abs() < 1e-9);
    rt.show_previous_view();
    rt.show_previous_view();
    assert_eq!(*rt.workspace.camera(), before);
}

#[test]
fn a_word_with_its_number_changes_the_view_at_once() {
    let _lease = crate::test_context::acquire();
    let mut rt = in_perspective();
    assert_eq!(rt.submit_repl_line("twist 15").error, "");
    let twist = angles::twist_of(rt.workspace.camera()).unwrap();
    assert!((twist - 15.0).abs() < 1e-9, "got {twist}");
}

#[test]
fn an_orthographic_view_has_no_angles() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let before = rt.workspace.camera().clone();
    start(&mut rt, "View.Tumble");
    let message = "not available in orthographic window";
    assert!(rt.status_message().contains(message));
    drag(&mut rt, [40, 0]);
    assert!(rt.submit_repl_line("30 20").error.contains(message));
    assert_eq!(*rt.workspace.camera(), before);
}

#[test]
fn a_drag_turns_the_view_and_selects_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = in_perspective();
    start(&mut rt, "View.Tumble");
    let before = angles(&rt);
    drag(&mut rt, [40, 20]);
    let after = angles(&rt);
    assert!(
        (after[0] - before[0] - 10.0).abs() < 1e-6,
        "{before:?} {after:?}"
    );
    assert!(rt.selected_model_items().is_empty());
    rt.escape_active_interaction();
    drag(&mut rt, [40, 20]);
    assert_eq!(angles(&rt), after, "Escape ends the tool");
}

#[test]
fn the_window_keeps_two_scales_until_the_toggle() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("View.ToggleNonProportional").unwrap();
    assert!(rt.status_message().contains("no scale set"));
    start(&mut rt, "View.NonProportional");
    assert_eq!(rt.submit_repl_line("1 5").error, "");
    assert_eq!(rt.current_camera.stretch, 5.0);
    rt.start_command("View.ToggleNonProportional").unwrap();
    assert_eq!(rt.current_camera.stretch, 1.0);
    rt.start_command("View.ToggleNonProportional").unwrap();
    assert_eq!(rt.current_camera.stretch, 5.0);
}

/// A pan moves the model with the pointer in both directions.
#[test]
fn a_pan_follows_the_pointer_with_two_scales() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "View.NonProportional");
    rt.submit_repl_line("1 5");
    let extent = rt.view_extent();
    let place = |rt: &Runtime| rt.current_camera.model_pixel([1.0, 0.5, 0.5], extent);
    let before = place(&rt).unwrap().unwrap();
    rt.pan_view([30.0, 40.0]);
    let after = place(&rt).unwrap().unwrap();
    let moved = [after[0] - before[0], after[1] - before[1]];
    assert!(
        (moved[0] - 30).abs() <= 1 && (moved[1] - 40).abs() <= 1,
        "got {moved:?}"
    );
}

#[test]
fn a_perspective_view_refuses_two_scales() {
    let _lease = crate::test_context::acquire();
    let mut rt = in_perspective();
    start(&mut rt, "View.NonProportional");
    let reply = rt.submit_repl_line("1 5");
    assert!(reply.error.contains("orthographic only"), "{reply:?}");
    assert!(rt.status_message().contains("orthographic only"));
}

#[test]
fn the_clipping_planes_follow_the_numbers_and_the_drag() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "View.ClippingPlanes");
    assert_eq!(rt.submit_repl_line("1 300").error, "");
    assert_eq!((rt.current_camera.near, rt.current_camera.far), (0.1, 30.0));
    for _ in 0..5 {
        drag(&mut rt, [0, 300]);
    }
    assert_eq!(rt.current_camera.near, optics::LEAST_NEAR);
    assert!(rt.status_message().contains("near 0.001 mm, far 300 mm"));
    rt.escape_active_interaction();
    assert!(!rt.frame.view_tools.is_running());
    assert_eq!(rt.current_camera.far, 30.0, "the planes stay");
}

#[test]
fn a_distance_has_no_empty_digits() {
    assert_eq!(length_text(0.001), "0.001");
    assert_eq!(length_text(100_000.0), "100000");
}

#[test]
fn the_form_of_the_camera_waits_for_ok() {
    let _lease = crate::test_context::acquire();
    let mut rt = in_perspective();
    start(&mut rt, "View.Twist");
    assert!(rt.view_form_is_open());
    let mut form = rt.shell.property_panel().active_spec().cloned().unwrap();
    for control in &mut form.sections[0].controls {
        if let oblikovati_command_core::PanelControlSpec::TextInput { id, value, .. } = control
            && id == "Zoom"
        {
            *value = "30".into();
        }
    }
    rt.shell.update_property_panel(form);
    assert!((rt.workspace.camera().fov_degrees - 30.0).abs() > 1.0);
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert_eq!(rt.workspace.camera().fov_degrees, 30.0);
    assert!(!rt.view_form_is_open());
}
