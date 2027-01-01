// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, frame, runtime_over_box};
use oblikovati_api::types::PERSPECTIVE_PROJECTION;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const ITEM: &str = "camera/Camera#1";

/// The camera keeps the first view, and then the window looks from another side.
fn runtime_beside_camera() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("View.NewCamera").unwrap();
    assert!(shown(&rt).is_empty(), "the eye of the view is in the icon");
    let camera = rt.workspace.camera().clone();
    let away = length(minus(camera.target, camera.eye));
    let view = rt.workspace.camera_mut();
    view.target = camera.eye;
    view.eye = [camera.eye[0] + away, camera.eye[1], camera.eye[2] + away];
    view.up = [0.0, 1.0, 0.0];
    rt.sync_camera_from_workspace();
    frame(&mut rt);
    rt
}

fn shown(rt: &Runtime) -> Segments {
    rt.camera_lines_in(rt.front_window_id().unwrap())
}

fn middle_pixel(rt: &Runtime) -> [i32; 2] {
    let [from, to] = shown(rt)[0];
    let middle = std::array::from_fn(|axis| (from[axis] + to[axis]) / 2.0);
    rt.badge_pixel(middle).expect("the icon is in the view")
}

#[test]
fn an_icon_has_its_frame_in_front_of_the_eye_and_a_mark_above() {
    let camera = NamedViewCamera {
        eye: [0.0, 0.0, 10.0],
        target: [0.0; 3],
        up: [0.0, 1.0, 0.0],
        fov: 0.5,
        projection: PERSPECTIVE_PROJECTION,
    };
    let lines = icon_lines(&camera);
    assert_eq!(lines.len(), 10);
    let half = 0.25_f64.tan();
    for (at, expected) in lines[0][0].into_iter().zip([-half * ASPECT, -half, 9.0]) {
        assert!((at - expected).abs() < 1e-12, "{at} {expected}");
    }
    assert!(lines[4][1][1] > half, "the mark is above the frame");
    let along_up = NamedViewCamera {
        up: [0.0, 0.0, 1.0],
        ..camera
    };
    assert!(icon_lines(&along_up).is_empty());
}

#[test]
fn a_click_on_the_icon_picks_the_camera_and_delete_is_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_beside_camera();
    assert_eq!(rt.camera_at([0, 0]), None);
    assert_eq!(rt.camera_at(middle_pixel(&rt)).as_deref(), Some(ITEM));
    rt.select_items(vec![ITEM.into()]);
    assert_eq!(rt.outline_of(ITEM).unwrap().len(), 10);
    assert_eq!(rt.delete_picked_cameras(), Ok(true));
    assert!(rt.selected_model_items().is_empty() && shown(&rt).is_empty());
    assert_eq!(rt.delete_picked_cameras(), Ok(false));
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(rt.workspace.camera_names(), ["Camera#1"]);
    rt.start_command("Edit.Undo").unwrap();
    assert!(rt.workspace.camera_names().is_empty());
}

#[test]
fn a_window_without_cameras_shows_and_picks_no_icon() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_beside_camera();
    let at = middle_pixel(&rt);
    rt.select_items(vec![ITEM.into()]);
    rt.start_command("View.Toggles").unwrap();
    change(&mut rt, "Cameras", PanelValue::Toggle(false));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(&mut rt);
    assert!(rt.selected_model_items().is_empty());
    assert_eq!((shown(&rt).len(), rt.camera_at(at)), (0, None));
}
