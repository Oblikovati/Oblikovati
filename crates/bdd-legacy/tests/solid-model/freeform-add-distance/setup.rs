// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Freeform Add Distance scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformAddDistancePreview, GuiFreeformBoxPreview};

pub(super) const ADD_DISTANCE_WINDOW: &str = "Add Distance";
pub(super) const BOX_WINDOW: &str = "Box";
pub(super) const TEAL_ANNOTATION: [f32; 4] = [0.18, 0.83, 0.75, 1.0];

pub(super) fn create_and_accept_default_box_on_xy(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Box") {
        let center = world.run("Box").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Box").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Box or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(BOX_WINDOW).is_some(),
        "expected Box dialog to open, saw {}",
        world.text()
    );
    expand_origin_and_click_plane(world, "XYPlane");
    let center = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(center);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected freeform_box_preview");
    assert_eq!(preview.result, GuiFreeformBoxPreview::Ready);
    click_control_in_window(world, BOX_WINDOW, "OK");
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment after accepting Box"
    );
}

pub(super) fn expand_origin_and_click_plane(world: &mut ApplicationWorld, plane_squeezed: &str) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(plane_squeezed) {
        let center = world.run_in_window("Model", "Origin").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(plane_squeezed) {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let plane = world.run_in_window("Model", plane_squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(plane));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_add_distance_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "AddDistance") {
        let center = world.run("AddDistance").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Tools") {
        let panel = world.run("Tools").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("AddDistance").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Add Distance or Tools in Freeform ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(ADD_DISTANCE_WINDOW).is_some(),
        "expected Add Distance dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn select_box_point_and_yz_plane(world: &mut ApplicationWorld) {
    // Default Box on XY is 75mm x 50mm x 25mm centered near origin; pick a corner away from YZ (x = 0)
    // that projects cleanly inside the viewport.
    let candidates = [
        [3.75, -2.5, 2.5],
        [-3.75, -2.5, 2.5],
        [3.75, 0.0, 2.5],
        [3.75, 2.5, 0.0],
        [-3.75, 2.5, 2.5],
    ];
    let mut picked = false;
    for pt in candidates {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .freeform_add_distance_pick
            .as_ref()
            .and_then(|pick| pick.entity.as_ref())
            .is_some_and(|(p, _)| p[0].abs() > 1.0)
        {
            picked = true;
            break;
        }
    }
    assert!(
        picked,
        "expected to pick a freeform box point away from YZ plane, last pick={:?}, pixels={:?}",
        world.state().freeform_add_distance_pick,
        candidates
            .iter()
            .map(|&p| (
                p,
                crate::HeadWindow::model_pixel(&world.app().window.native, p)
            ))
            .collect::<Vec<_>>()
    );
    click_control_in_window(world, ADD_DISTANCE_WINDOW, "Plane");
    expand_origin_and_click_plane(world, "YZPlane");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_add_distance_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_add_distance_preview
        .expect("expected freeform_add_distance_preview");
    assert!(
        matches!(
            preview.result,
            GuiFreeformAddDistancePreview::Ready { distance_cm } if distance_cm > 0.1
        ),
        "expected Ready Add Distance preview with positive distance, got {:?}",
        preview.result
    );
}

pub(super) fn click_control_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn count_color_triangles(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - target[0]).abs() < 0.04
                && (tri.color[1] - target[1]).abs() < 0.04
                && (tri.color[2] - target[2]).abs() < 0.04
        })
        .count()
}

pub(super) fn reopen_form1(world: &mut ApplicationWorld) {
    let row = world.run_in_window("Model", "Form1").center();
    world.right_click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let edit = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| world.frame.is_popup_row(run) && run.text == "EditFeature")
        .unwrap_or_else(|| panic!("expected EditFeature for Form1, saw {}", world.text()))
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(edit));
    world.pump(Vec::new());
    world.pump(Vec::new());
}
