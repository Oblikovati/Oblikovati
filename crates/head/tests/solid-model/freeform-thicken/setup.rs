// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Freeform Thicken scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiFreeformThickenPreview;

pub(super) const THICKEN_WINDOW: &str = "Thicken";
pub(super) const PLANE_WINDOW: &str = "Plane";
pub(super) const THICKEN_BLUE: [f32; 4] = [0.20, 0.52, 0.92, 0.84];

pub(super) fn create_default_plane_in_freeform(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let plane = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|r| r.text == "Plane")
            .unwrap_or_else(|| panic!("expected Plane in Create Freeform, saw {}", world.text()))
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(plane));
    } else {
        let box_run = world.run("Box").clone();
        let plane = world
            .frame
            .runs
            .iter()
            .filter(|r| r.text == "Plane")
            .min_by(|a, b| {
                let da = (a.center()[0] - box_run.center()[0]).abs()
                    + (a.center()[1] - box_run.center()[1]).abs();
                let db = (b.center()[0] - box_run.center()[0]).abs()
                    + (b.center()[1] - box_run.center()[1]).abs();
                da.total_cmp(&db)
            })
            .unwrap_or_else(|| panic!("expected Plane beside Box, saw {}", world.text()))
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(plane));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    expand_origin_and_click(world, "XYPlane");
    let center = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(center);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    let ok = world.run_in_window(PLANE_WINDOW, "OK").center();
    world.click(super::super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expand_origin_and_click(world: &mut ApplicationWorld, squeezed_row: &str) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(squeezed_row) {
        let center = world.run_in_window("Model", "Origin").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(squeezed_row) {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let row = world.run_in_window("Model", squeezed_row).center();
    world.click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_thicken_command(world: &mut ApplicationWorld) {
    let center = world.run("Thicken").center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(THICKEN_WINDOW).is_some(),
        "expected Thicken dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn click_thicken_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(THICKEN_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_freeform_plane_body(world: &mut ApplicationWorld) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_thicken_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_thicken_preview
        .expect("expected freeform_thicken_preview");
    assert_eq!(
        preview.result,
        GuiFreeformThickenPreview::Ready,
        "expected Ready freeform thicken preview, got {:?}",
        preview.result
    );
}

pub(super) fn count_blue_preview_triangles(world: &mut ApplicationWorld) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - THICKEN_BLUE[0]).abs() < 0.03
                && (tri.color[1] - THICKEN_BLUE[1]).abs() < 0.03
                && (tri.color[2] - THICKEN_BLUE[2]).abs() < 0.03
        })
        .count()
}
