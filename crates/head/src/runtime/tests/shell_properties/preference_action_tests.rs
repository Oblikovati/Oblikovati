// SPDX-License-Identifier: GPL-2.0-only
//! Application Options and Object Visibility change what the window does (#4308).

use super::*;
use oblikovati_api::{
    types::{WORK_PLANE_OFFSET, WORK_REF_XY_PLANE},
    wire::*,
};
use oblikovati_command_core::PartApplicationOptions;
use oblikovati_foundation::{UiScaleOptions, WorkPlaneOrigin};
use oblikovati_gui::{GuiOverlayCategory, GuiShellAction};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap()
}

fn show(rt: &mut Runtime, category: GuiOverlayCategory, shown: bool) {
    rt.handle_shell_action(&GuiShellAction::SetOverlayVisibility(category, shown));
    rt.sync_display_from_workspace().unwrap();
}

#[test]
fn the_text_and_icon_scales_are_kept_apart() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let scale = UiScaleOptions::new(1.5, 1.25).unwrap();
    rt.handle_shell_action(&GuiShellAction::SetUiScale(scale));
    assert_eq!(rt.build_frame_commands().ui_scale, Some(scale));
}

#[test]
fn part_options_reach_the_api_and_the_next_frame() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let options = PartApplicationOptions {
        look_at_sketch_plane: false,
        chamfer_flat_corners: false,
        startup_sketch_plane: Some(WorkPlaneOrigin::XZ),
    };
    rt.handle_shell_action(&GuiShellAction::SetPartOptions(options));
    assert_eq!(rt.build_frame_commands().part_options, Some(options));
    let group = call_wire(&mut rt, METHOD_OPTIONS_GET_GROUP, json!({"group": "part"}));
    assert_eq!(group["part"]["startupSketchPlane"], "xz", "{group}");
}

#[test]
fn a_new_part_opens_a_sketch_only_when_the_options_name_a_plane() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    rt.handle_shell_action(&GuiShellAction::NewPart);
    assert!(!rt.frame.in_sketch, "{}", rt.status_message());
    let options = PartApplicationOptions {
        startup_sketch_plane: Some(WorkPlaneOrigin::YZ),
        chamfer_flat_corners: false,
        ..Default::default()
    };
    rt.handle_shell_action(&GuiShellAction::SetPartOptions(options));
    rt.handle_shell_action(&GuiShellAction::NewPart);
    assert!(rt.frame.in_sketch, "{}", rt.status_message());
}

#[test]
fn object_visibility_hides_the_work_planes_in_the_window() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    author_extruded_part(&mut rt, "Block", "20 mm");
    let plane = json!({
        "kind": WORK_PLANE_OFFSET.0, "refs": [WORK_REF_XY_PLANE], "offset": "15 mm"
    });
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    rt.refresh_theme();
    rt.sync_display_from_workspace().unwrap();
    assert!(!rt.take_work_overlay().expect("overlay").planes.is_empty());
    show(&mut rt, GuiOverlayCategory::UserWorkPlanes, false);
    assert!(rt.take_work_overlay().expect("hidden").planes.is_empty());
    let stored = rt.build_frame_commands().object_visibility.unwrap();
    assert!(!stored.work_planes && stored.work_axes && stored.work_points);
    show(&mut rt, GuiOverlayCategory::UserWorkPlanes, true);
    assert!(!rt.take_work_overlay().expect("shown").planes.is_empty());
}

#[test]
fn object_visibility_hides_the_sketches_but_not_the_open_one() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    author_extruded_part(&mut rt, "Block", "20 mm");
    rt.sync_display_from_workspace().unwrap();
    let _ = rt.take_sketch_overlay();
    rt.handle_shell_action(&GuiShellAction::SetOverlayVisibility(
        GuiOverlayCategory::Sketches2D,
        false,
    ));
    assert!(rt.take_sketch_overlay().expect("cleared").is_none());
    assert!(rt.take_sketch_overlay().is_none(), "nothing changed");
    rt.start_sketch_on_plane("XY").unwrap();
    assert!(rt.take_sketch_overlay().flatten().is_some());
}
