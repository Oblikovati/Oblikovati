// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Freeform Cylinder scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiFreeformCylinderPreview;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const CYLINDER_WINDOW: &str = "Cylinder";

pub(super) fn open_blank_metric_part(world: &mut ApplicationWorld) {
    let source = super::super::super::scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let path = world.scratch_folder().join("blank-metric-part.opd");
    std::fs::copy(&source, &path).unwrap_or_else(|e| panic!("copy {}: {e}", source.display()));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn open_cylinder_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Cylinder") {
        let center = world.run("Cylinder").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Cylinder").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Cylinder or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(CYLINDER_WINDOW).is_some(),
        "expected Cylinder dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn expand_origin_and_click_plane(world: &mut ApplicationWorld, squeezed_plane: &str) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(squeezed_plane) {
        let center = world.run_in_window("Model", "Origin").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(squeezed_plane) {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let plane_pos = world.run_in_window("Model", squeezed_plane).center();
    world.click(super::super::super::diagnostics::pointer_pixels(plane_pos));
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

pub(super) fn assert_cylinder_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected freeform_cylinder_preview");
    assert_eq!(
        preview.result,
        GuiFreeformCylinderPreview::Ready,
        "expected Ready freeform cylinder preview, got {:?}",
        preview.result
    );
}

pub(super) fn replace_cylinder_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let lbl = world.run_in_window(CYLINDER_WINDOW, &squeezed).clone();
    let (origin, size) =
        super::super::super::diagnostics::window_geometry(CYLINDER_WINDOW).unwrap();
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

pub(super) fn click_cylinder_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(CYLINDER_WINDOW, &squeezed).center();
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

pub(super) fn purple_radial_span(world: &mut ApplicationWorld) -> f32 {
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
