// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Freeform Quadball scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{GuiFreeformBoxPreview, GuiFreeformQuadballPreview};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const QUADBALL_WINDOW: &str = "Quadball";
const BOX_WINDOW: &str = "Box";

pub(super) fn create_default_box_and_keep_editing(world: &mut ApplicationWorld) {
    open_ribbon_freeform_command(world, "Box", BOX_WINDOW);
    expand_origin_and_click_plane(world, "XYPlane");
    click_model_point(world, [0.0, 0.0, 0.0]);
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected freeform_box_preview");
    assert_eq!(preview.result, GuiFreeformBoxPreview::Ready);
    click_dialog_control(world, BOX_WINDOW, "OK");
    world.pump(Vec::new());
}

pub(super) fn open_quadball_command(world: &mut ApplicationWorld) {
    open_ribbon_freeform_command(world, "Quadball", QUADBALL_WINDOW);
}

fn open_ribbon_freeform_command(world: &mut ApplicationWorld, label: &str, window: &str) {
    if world.frame.runs.iter().any(|r| r.text == label) {
        let center = world.run(label).center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run(label).center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected {label} or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(window).is_some(),
        "expected {window} dialog to open, saw {}",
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
    let row = world.run_in_window("Model", plane_squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, pt: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, pt)
        .unwrap_or_else(|e| panic!("model_pixel({pt:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_quadball_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected freeform_quadball_preview");
    assert_eq!(
        preview.result,
        GuiFreeformQuadballPreview::Ready,
        "expected Ready freeform quadball preview, got {:?}",
        preview.result
    );
}

pub(super) fn place_quadball_preview(world: &mut ApplicationWorld, plane_squeezed: &str) {
    open_quadball_command(world);
    expand_origin_and_click_plane(world, plane_squeezed);
    click_model_point(world, [1.0, 0.0, 0.0]);
    assert_quadball_preview_ready(world);
}

pub(super) fn replace_quadball_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let lbl = world.run_in_window(QUADBALL_WINDOW, &squeezed).clone();
    let (origin, size) =
        super::super::super::diagnostics::window_geometry(QUADBALL_WINDOW).unwrap();
    let field = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.50,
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

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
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
            (tri.color[0] - target[0]).abs() < 0.03
                && (tri.color[1] - target[1]).abs() < 0.03
                && (tri.color[2] - target[2]).abs() < 0.03
        })
        .count()
}

pub(super) fn purple_z_span(world: &mut ApplicationWorld) -> f32 {
    let mut min_z = f32::INFINITY;
    let mut max_z = f32::NEG_INFINITY;
    for tri in &world.app().window.scene_triangles {
        if (tri.color[0] - 0.54).abs() < 0.05 && (tri.color[2] - 0.72).abs() < 0.05 {
            for p in tri.positions {
                min_z = min_z.min(p[2]);
                max_z = max_z.max(p[2]);
            }
        }
    }
    if min_z.is_finite() && max_z.is_finite() {
        max_z - min_z
    } else {
        0.0
    }
}
