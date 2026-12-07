// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Surface Fit Mesh Face scenarios (01..16, #3918).
use super::super::super::*;
use oblikovati_gui::GuiFitMeshFacePreview;
use oblikovati_viewport::{ViewportCamera, ViewportNavigation, ViewportPhysicalKey};

pub(super) const FIT_WINDOW: &str = "Fit Mesh Face";
pub(super) const REDEFINE_WINDOW: &str = "Redefine";
pub(super) const SLIDER_WIDTH: f32 = 200.0;

pub(super) fn open_fixture_copy(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world
        .scratch_folder()
        .join(source.file_name().expect("expected fixture filename"));
    std::fs::copy(&source, &copy).unwrap_or_else(|e| {
        panic!(
            "copy fixture {} -> {}: {e}",
            source.display(),
            copy.display()
        )
    });
    open_part_file(world, &copy);
}

pub(super) fn open_part_file(world: &mut ApplicationWorld, path: &std::path::Path) {
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(path, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn click_fit_mesh_face_ribbon(world: &mut ApplicationWorld) {
    if !world.shows("Surface") && !world.shows("Fit Mesh Face") {
        world.click_text("3D Model");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    if let Some(run) = world.frame.runs.iter().find(|r| r.text == "FitMeshFace") {
        let center = run.center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        let surface = world.run("Surface").center();
        world.click(super::super::super::diagnostics::pointer_pixels(surface));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let center = world.run("FitMeshFace").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_fit_mesh_face_dialog(world: &mut ApplicationWorld) {
    click_fit_mesh_face_ribbon(world);
    assert!(
        super::super::super::diagnostics::window_geometry(FIT_WINDOW).is_some(),
        "expected Fit Mesh Face panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_fit_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(FIT_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn frame_tetrahedron_front_facet(world: &mut ApplicationWorld) {
    let camera = ViewportCamera {
        eye: [300.0, 300.0, 300.0],
        target: [0.667, 0.667, 0.667],
        up: [0.0, 0.0, 1.0],
        scale: 3.5,
        near: 1.0,
        far: 1200.0,
        perspective: false,
    };
    world.app().window.set_view_camera(camera).unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([260, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn frame_tetrahedron_side_facet(world: &mut ApplicationWorld) {
    let camera = ViewportCamera {
        eye: [0.667, -300.0, 0.667],
        target: [0.667, 0.0, 0.667],
        up: [0.0, 0.0, 1.0],
        scale: 3.5,
        near: 1.0,
        far: 1200.0,
        perspective: false,
    };
    world.app().window.set_view_camera(camera).unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([260, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|e| panic!("project model point {point:?}: {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_front_mesh_facet(world: &mut ApplicationWorld) {
    frame_tetrahedron_front_facet(world);
    click_model_point(world, [0.6667, 0.6667, 0.6667]);
}

pub(super) fn click_side_mesh_facet(world: &mut ApplicationWorld) {
    frame_tetrahedron_side_facet(world);
    click_model_point(world, [0.6667, 0.0, 0.6667]);
}

pub(super) fn focus_field_under_label(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let run = world.run_in_window(FIT_WINDOW, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(FIT_WINDOW)
        .expect("expected Fit Mesh Face window geometry");
    let pt = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.62,
        run.center()[1],
    ]);
    world.click(pt);
    world.pump(Vec::new());
}

pub(super) fn replace_field_under_label(world: &mut ApplicationWorld, label: &str, value: &str) {
    focus_field_under_label(world, label);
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

pub(super) fn click_slider_under_label(world: &mut ApplicationWorld, label: &str, fraction: f32) {
    let squeezed = super::super::super::world::squeezed(label);
    let run = world.run_in_window(FIT_WINDOW, &squeezed).clone();
    let (origin, _) = super::super::super::diagnostics::window_geometry(FIT_WINDOW)
        .expect("expected Fit Mesh Face window geometry");
    let x = origin[0] + 11.0 + fraction * SLIDER_WIDTH;
    let y = run.maximum[1] + 20.0;
    world.click(super::super::super::diagnostics::pointer_pixels([x, y]));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_tolerance_menu(world: &mut ApplicationWorld) {
    let run = world.run_in_window(FIT_WINDOW, "Tolerance").clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(FIT_WINDOW).unwrap();
    let btn = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] - 22.0,
        run.center()[1],
    ]);
    world.click(btn);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn right_click_surface1_in_browser(world: &mut ApplicationWorld) {
    let (pos, size) = super::super::super::diagnostics::window_geometry("Model")
        .expect("expected Model browser window");
    let row = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let squeezed = super::super::super::world::squeezed(&run.text);
            squeezed == "Surface1"
                && run.center()[0] >= pos[0]
                && run.center()[0] <= pos[0] + size[0]
                && run.center()[1] >= pos[1]
                && run.center()[1] <= pos[1] + size[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "expected Surface1 row in Model browser, saw {}",
                world.window_text("Model")
            )
        })
        .center();
    world.right_click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_popup_item(world: &mut ApplicationWorld, label: &str) {
    let target = super::super::super::world::squeezed(label);
    let item = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            world.frame.is_popup_row(run)
                && super::super::super::world::squeezed(&run.text) == target
        })
        .unwrap_or_else(|| panic!("expected popup item {label:?}, saw {}", world.text()))
        .center();
    let pos = super::super::super::diagnostics::pointer_pixels(item);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Button {
            button: oblikovati_viewport::ViewportButton::Left,
            pressed: true,
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Button {
            button: oblikovati_viewport::ViewportButton::Left,
            pressed: false,
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    world.pump(Vec::new());
}

pub(super) fn has_ready_preview(world: &mut ApplicationWorld) -> bool {
    world
        .state()
        .fit_mesh_face_preview
        .as_ref()
        .is_some_and(|p| matches!(p.result, GuiFitMeshFacePreview::Ready))
}

pub(super) fn has_warm_amber_preview_triangles(world: &mut ApplicationWorld) -> bool {
    world.app().window.scene_triangles.iter().any(|tri| {
        tri.color[0] > 0.85 && tri.color[1] > 0.50 && tri.color[2] < 0.20 && tri.color[3] < 0.60
    })
}

pub(super) fn fit_mesh_face_feature_count(world: &mut ApplicationWorld) -> usize {
    world
        .state()
        .browser
        .expect("expected Model browser")
        .features
        .iter()
        .filter(|f| f.kind == "Fit Mesh Face")
        .count()
}
