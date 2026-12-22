// SPDX-License-Identifier: GPL-2.0-only
//! Mouse navigation, the orientation control, and the navigation bar on `DesktopRuntime`.

use super::{author_extruded_part, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{
    GuiCubeFace, GuiOrientCommand, GuiShellAction, GuiViewCommand, GuiViewProjection,
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A part with one box of 2 x 1 x 2 cm.
fn runtime_with_box() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Box", "2 cm");
    rt.sync_display_from_workspace().unwrap();
    rt
}

fn view(command: GuiViewCommand) -> GuiShellAction {
    GuiShellAction::ViewCommand(command)
}

fn eye_direction(rt: &Runtime) -> [f64; 3] {
    let camera = rt.current_camera();
    let delta: [f64; 3] = std::array::from_fn(|axis| camera.eye[axis] - camera.target[axis]);
    let length = delta.iter().map(|part| part * part).sum::<f64>().sqrt();
    delta.map(|part| (part / length * 1e6).round() / 1e6)
}

fn middle(pressed: bool, position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Middle,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })
}

#[test]
fn a_middle_drag_pans_and_view_previous_restores_the_view() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    let before = rt.current_camera();
    let _ = rt.take_camera_dirty();
    rt.route_viewport_events(&[
        middle(true, [600, 400]),
        motion([640, 400]),
        middle(false, [640, 400]),
    ]);
    assert_ne!(rt.current_camera().target, before.target);
    assert!(rt.take_camera_dirty());
    rt.start_command("View.Previous").unwrap();
    assert_eq!(rt.current_camera(), before);
}

#[test]
fn the_wheel_belongs_to_the_panel_below_the_pointer() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    let wheel = ViewportEvent::Input(ViewportInput::Wheel {
        notches: 1,
        position: [640, 400],
    });
    let before = rt.current_camera();
    rt.frame.navigation.gui_has_pointer = true;
    rt.route_viewport_events(std::slice::from_ref(&wheel));
    assert_eq!(rt.current_camera(), before);
    rt.frame.navigation.gui_has_pointer = false;
    rt.route_viewport_events(&[wheel]);
    assert!(rt.current_camera().scale < before.scale);
}

#[test]
fn cube_faces_and_view_commands_look_from_the_same_side() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    rt.handle_shell_action(&GuiShellAction::OrientView {
        command: GuiOrientCommand::Face(GuiCubeFace::Top),
        fit: true,
        animate: false,
    });
    assert_eq!(eye_direction(&rt), [0.0, 1.0, 0.0]);
    for (command, direction) in [
        ("View.Front", [0.0, 0.0, 1.0]),
        ("View.Orient.Back", [0.0, 0.0, -1.0]),
        ("View.Orient.Left", [-1.0, 0.0, 0.0]),
        ("View.Right", [1.0, 0.0, 0.0]),
        ("View.Orient.Bottom", [0.0, -1.0, 0.0]),
    ] {
        rt.start_command(command).unwrap();
        assert_eq!(eye_direction(&rt), direction, "{command}");
    }
    let axes = rt.build_frame_commands().view_axes.unwrap();
    assert_eq!(axes.toward.map(f32::round), [0.0, -1.0, 0.0]);
}

#[test]
fn zoom_all_centres_the_model() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    rt.start_command("View.ZoomAll").unwrap();
    let target = rt.current_camera().target;
    for (actual, centre) in target.into_iter().zip([1.0, 0.5, 1.0]) {
        assert!((actual - centre).abs() < 1e-6, "target {target:?}");
    }
    rt.start_command("View.Home").unwrap();
    assert_eq!(eye_direction(&rt), [0.57735; 3]);
}

#[test]
fn the_navigation_bar_moves_marks_and_restores_the_view() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    rt.handle_shell_action(&view(GuiViewCommand::RestoreMarkedView));
    assert!(rt.status_message().contains("no view is marked"));
    rt.handle_shell_action(&view(GuiViewCommand::MarkView));
    let marked = rt.current_camera();
    for command in [
        GuiViewCommand::Pan([5, 5]),
        GuiViewCommand::Zoom(0.5),
        GuiViewCommand::Orbit {
            yaw: 0.1,
            pitch: 0.1,
        },
        GuiViewCommand::Roll(0.2),
    ] {
        let before = rt.current_camera();
        rt.handle_shell_action(&view(command.clone()));
        assert_ne!(rt.current_camera(), before, "{command:?}");
    }
    rt.handle_shell_action(&view(GuiViewCommand::RestoreMarkedView));
    assert_eq!(rt.current_camera(), marked);
}

#[test]
fn zoom_window_needs_an_area() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    let before = rt.current_camera();
    let window = |corners| {
        view(GuiViewCommand::ZoomWindow {
            corners,
            extent: [1280, 800],
        })
    };
    rt.handle_shell_action(&window([[5, 5], [5, 5]]));
    assert!(rt.status_message().contains("has an area"));
    assert_eq!(rt.current_camera(), before);
    rt.handle_shell_action(&window([[320, 200], [960, 600]]));
    let ratio = rt.current_camera().scale / before.scale;
    assert!((ratio - 0.5).abs() < 1e-6, "scale ratio {ratio}");
}

#[test]
fn the_projection_menu_changes_the_camera() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    rt.handle_shell_action(&GuiShellAction::SetViewProjection(
        GuiViewProjection::Orthographic,
    ));
    assert!(!rt.current_camera().perspective);
    rt.handle_shell_action(&GuiShellAction::SetViewProjection(
        GuiViewProjection::Perspective,
    ));
    assert!(rt.current_camera().perspective);
}
