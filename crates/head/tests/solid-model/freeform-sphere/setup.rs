// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Freeform Sphere scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{GuiFreeformBoxPreview, GuiFreeformSpherePreview};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const BOX_WINDOW: &str = "Box";
pub(super) const SPHERE_WINDOW: &str = "Sphere";

pub(super) fn open_box_command(world: &mut ApplicationWorld) {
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
}

pub(super) fn open_sphere_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Sphere") {
        let center = world.run("Sphere").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Sphere").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Sphere or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(SPHERE_WINDOW).is_some(),
        "expected Sphere dialog to open, saw {}",
        world.text()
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

pub(super) fn click_viewport_center(world: &mut ApplicationWorld) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_box_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected freeform_box_preview");
    assert_eq!(preview.result, GuiFreeformBoxPreview::Ready);
}

pub(super) fn assert_sphere_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_sphere_preview
        .expect("expected freeform_sphere_preview");
    assert_eq!(
        preview.result,
        GuiFreeformSpherePreview::Ready,
        "expected Ready freeform sphere preview, got {:?}",
        preview.result
    );
}

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_sphere_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let window = [SPHERE_WINDOW, "Cylinder", "Torus", "Quadball", "Plane"]
        .into_iter()
        .find(|title| super::super::super::diagnostics::window_geometry(title).is_some())
        .unwrap_or(SPHERE_WINDOW);
    let squeezed = super::super::super::world::squeezed(label);
    let lbl = world.run_in_window(window, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(window).unwrap();
    let field = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.56,
        lbl.center()[1],
    ]);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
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
            (tri.color[0] - target[0]).abs() < 0.06
                && (tri.color[1] - target[1]).abs() < 0.06
                && (tri.color[2] - target[2]).abs() < 0.06
        })
        .count()
}

pub(super) fn purple_x_span(world: &mut ApplicationWorld) -> f32 {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    for tri in &world.app().window.scene_triangles {
        if (tri.color[0] - 0.54).abs() < 0.05 && (tri.color[2] - 0.72).abs() < 0.05 {
            for p in tri.positions {
                min_x = min_x.min(p[0]);
                max_x = max_x.max(p[0]);
            }
        }
    }
    if min_x.is_finite() && max_x.is_finite() {
        max_x - min_x
    } else {
        0.0
    }
}

pub(super) fn click_finish_freeform(world: &mut ApplicationWorld) {
    let center = world.run("FinishFreeform").center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn reopen_form1_for_editing(world: &mut ApplicationWorld) {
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
