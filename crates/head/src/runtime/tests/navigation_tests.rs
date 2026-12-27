// SPDX-License-Identifier: GPL-2.0-only
//! Mouse navigation, the orientation control, and the navigation bar on `DesktopRuntime`.

use super::{author_extruded_part, call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_gui::{
    GuiCubeFace, GuiOrientCommand, GuiShellAction, GuiViewCommand, GuiViewProjection,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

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

/// The row of an open list did not change, but the view behind it turned (#4403).
#[test]
fn an_arrow_key_belongs_to_the_open_list_or_the_chosen_row() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::DownArrow,
        layout_key: ViewportPhysicalKey::DownArrow,
        command: None,
        pressed: true,
        modifiers: ViewportModifiers::default(),
    });
    let before = rt.current_camera();
    for [list, row] in [[true, false], [false, true]] {
        rt.frame.popup_open = list;
        rt.frame.browser_has_arrows = row;
        let to_gui = rt.route_viewport_events(std::slice::from_ref(&down));
        assert_eq!(rt.current_camera(), before, "list {list}, row {row}");
        assert!(!to_gui.is_empty());
    }
    rt.frame.browser_has_arrows = false;
    rt.route_viewport_events(&[down]);
    assert_ne!(rt.current_camera(), before);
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

/// The contract gives these units, also when the document shows millimeters (#4378).
#[test]
fn the_camera_of_the_wire_is_in_centimeters_and_radians() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    rt.start_command("View.ZoomAll").unwrap();
    let camera = super::call_wire(&mut rt, "view.getCamera", serde_json::json!({}));
    let numbers =
        |name: &str| -> [f64; 3] { serde_json::from_value(camera[name].clone()).unwrap() };
    let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6);
    // The box is 20 x 10 x 20 mm.
    assert!(near(numbers("target"), [1., 0.5, 1.]), "{camera}");
    assert!(near(numbers("eye"), rt.current_camera().eye), "{camera}");
    let default = oblikovati_workspace::CameraState::default().fov_degrees;
    let fov = camera["fov"].as_f64().unwrap();
    assert!((fov - default.to_radians()).abs() < 1e-9, "{camera}");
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

fn key(key: ViewportPhysicalKey, pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed,
        modifiers: ViewportModifiers::default(),
    })
}

fn left(pressed: bool, position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

/// Send the events and draw one frame.
fn frame(rt: &mut Runtime, events: &[ViewportEvent]) {
    rt.frame.pending_events.extend(events.iter().cloned());
    rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
}

#[test]
fn a_drag_pans_only_while_the_user_holds_f2() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    frame(&mut rt, &[]);
    frame(&mut rt, &[key(ViewportPhysicalKey::F2, true)]);
    assert!(
        rt.status_message.starts_with("Pan"),
        "{}",
        rt.status_message
    );
    let before = rt.current_camera();

    frame(&mut rt, &[motion([800, 450])]);
    frame(&mut rt, &[left(true, [800, 450])]);
    frame(&mut rt, &[key(ViewportPhysicalKey::F2, true)]);
    frame(&mut rt, &[motion([860, 450])]);
    let panned = rt.current_camera();
    assert_ne!(panned.target, before.target);

    frame(&mut rt, &[key(ViewportPhysicalKey::F2, false)]);
    frame(&mut rt, &[motion([900, 450])]);
    frame(&mut rt, &[left(false, [900, 450])]);
    assert_eq!(rt.current_camera().target, panned.target);
}

#[test]
fn a_window_that_loses_the_focus_ends_the_held_command() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime_with_box();
    frame(&mut rt, &[]);
    frame(&mut rt, &[key(ViewportPhysicalKey::F4, true)]);
    frame(&mut rt, &[ViewportEvent::Focus(false)]);
    assert_eq!(rt.status_message, "Ready");
}

#[test]
fn a_view_command_needs_a_model_view() {
    let _gui = lock_gui_runtime();
    let mut rt: Runtime = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let refusal = rt.start_command("View.Pan").unwrap_err();
    assert!(refusal.contains("expected an open document"), "{refusal}");
    let args = serde_json::json!({"type": "drawing"});
    super::call_wire(&mut rt, "documents.create", args);
    let refusal = rt.start_command("View.Orbit").unwrap_err();
    assert!(refusal.contains("got a drawing"), "{refusal}");
}

/// Scenario ellipse-19: the camera looked at the origin of the plane, and the ellipse was outside
/// of the window.
#[test]
fn a_sketch_that_opens_is_visible_also_far_from_its_origin() {
    let _lease = crate::test_context::acquire();
    let mut rt = super::sketch_tool_input_tests::open_sketch();
    let ends = [[80.0, 30.0], [90.0, 35.0]];
    let line = json!({"sketchIndex": 0, "kind": "line", "points": ends});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    super::sketch_tool_input_tests::frame(&mut rt);
    let open = rt.frame.edited_sketch.expect("open sketch");
    rt.leave_edited_sketch().expect("leave the sketch");
    let document = open.document.raw();
    rt.edit_sketch(document, open.sketch)
        .expect("open it again");
    let extent = rt.view_extent();
    for [x, y] in ends {
        let pixel = rt.current_camera().model_pixel([x, y, 0.0], extent);
        let pixel = pixel
            .expect("camera")
            .expect("a place in front of the camera");
        let is_inside = |axis: usize| (0..extent[axis] as i32).contains(&pixel[axis]);
        assert!(is_inside(0) && is_inside(1), "{pixel:?} in {extent:?}");
    }
}
