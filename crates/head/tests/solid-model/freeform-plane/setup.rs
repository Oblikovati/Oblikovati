// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Freeform Plane scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiFreeformPlanePreview;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const PLANE_WINDOW: &str = "Plane";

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

pub(super) fn open_plane_command(world: &mut ApplicationWorld) {
    // In 3D Model, "Plane" also exists in Work Features, so prefer clicking the Create Freeform
    // panel or locating the Plane button beside Box in Create Freeform / Freeform Create.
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
            .unwrap_or_else(|| {
                panic!(
                    "expected Plane in Create Freeform popup, saw {}",
                    world.text()
                )
            })
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(plane));
    } else if let Some(box_run) = world.frame.runs.iter().find(|r| r.text == "Box").cloned() {
        // Pick the Plane button nearest to the Box button (same Freeform panel).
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
            .unwrap_or_else(|| panic!("expected Plane beside Box in ribbon, saw {}", world.text()))
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(plane));
    } else {
        panic!(
            "expected Box or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(PLANE_WINDOW).is_some(),
        "expected Plane dialog to open, saw {}",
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
    let row = world.run_in_window("Model", squeezed_plane).center();
    world.click(super::super::super::diagnostics::pointer_pixels(row));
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

pub(super) fn assert_plane_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_plane_preview
        .expect("expected freeform_plane_preview");
    assert_eq!(
        preview.result,
        GuiFreeformPlanePreview::Ready,
        "expected Ready freeform plane preview, got {:?}",
        preview.result
    );
}

pub(super) fn replace_plane_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let lbl = world.run_in_window(PLANE_WINDOW, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(PLANE_WINDOW).unwrap();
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

pub(super) fn click_plane_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(PLANE_WINDOW, &squeezed).center();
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

pub(super) fn reopen_form_for_editing(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let form_name = browser
        .features
        .iter()
        .find(|f| f.name.starts_with("Form"))
        .unwrap_or_else(|| panic!("expected Form feature in browser: {:?}", browser.features))
        .name
        .clone();
    let row = world.run_in_window("Model", &form_name).center();
    world.right_click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let edit = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| world.frame.is_popup_row(run) && run.text == "EditFeature")
        .unwrap_or_else(|| panic!("expected EditFeature for {form_name}, saw {}", world.text()))
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(edit));
    world.pump(Vec::new());
    world.pump(Vec::new());
}
