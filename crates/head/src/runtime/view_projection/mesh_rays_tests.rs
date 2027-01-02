// SPDX-License-Identifier: GPL-2.0-only
//! The mesh curves take the view of the camera at OK, and the eye in perspective (#4405).
use crate::runtime::{DesktopRuntime, tests::part_panel_picks_tests::runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;

fn view_of(rt: &DesktopRuntime<MemoryDocumentFiles>) -> Option<PanelValue> {
    let tool = rt.workspace.repl().active_tool().expect("tool");
    tool.commit_values().get("viewDirection").cloned()
}

fn look_from(rt: &mut DesktopRuntime<MemoryDocumentFiles>, eye: [f64; 3], orthographic: bool) {
    let camera = rt.workspace.camera_mut();
    (camera.eye, camera.target, camera.orthographic) = (eye, [0.0, 0.0, 1.0], orthographic);
}

#[test]
fn a_mesh_projection_takes_the_view_at_accept() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    let mut rt = runtime_over_box();
    look_from(&mut rt, [0.0, 0.0, 9.0], true);
    rt.start_command("Surface.MeshProjectCurve").unwrap();
    assert_eq!(view_of(&rt), Some(PanelValue::Text("0,0,8".into())));
    look_from(&mut rt, [5.0, 0.0, 1.0], true);
    // The panel has no selection, thus it stays open with the view of the camera.
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::Ok);
    assert_eq!(view_of(&rt), Some(PanelValue::Text("5,0,0".into())));
    look_from(&mut rt, [5.0, 0.0, 3.0], false);
    assert!(rt.commit_part_panel(false).is_err());
    assert_eq!(view_of(&rt), Some(PanelValue::Text("eye 5,0,3".into())));
}

/// Project keeps the view that it had when the user chose it.
#[test]
fn a_projection_on_a_surface_does_not_follow_the_camera() {
    let _guard = crate::runtime::tests::lock_gui_runtime();
    let mut rt = runtime_over_box();
    look_from(&mut rt, [0.0, 0.0, 9.0], false);
    rt.start_command("Surface.ProjectCos").unwrap();
    look_from(&mut rt, [5.0, 0.0, 1.0], false);
    assert!(rt.commit_part_panel(false).is_err());
    assert_eq!(view_of(&rt), Some(PanelValue::Text("0,0,8".into())));
}
