// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Surface Sculpt scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiSculptPreview;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const SCULPT_WINDOW: &str = "Sculpt";

pub(super) fn click_freeform_command(world: &mut ApplicationWorld, name: &str) {
    if world.frame.runs.iter().any(|r| r.text == name) {
        let center = world.run(name).center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run(name).center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected {name} or CreateFreeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(name).is_some(),
        "expected {name} dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn expand_origin_and_click_xy(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains("XYPlane") {
        let center = world.run_in_window("Model", "Origin").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains("XYPlane") {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let xy = world.run_in_window("Model", "XYPlane").center();
    world.click(super::super::super::diagnostics::pointer_pixels(xy));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_origin_in_viewport(world: &mut ApplicationWorld) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_dialog_field(
    world: &mut ApplicationWorld,
    window: &str,
    label: &str,
    value: &str,
) {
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

pub(super) fn click_window_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn finish_freeform(world: &mut ApplicationWorld) {
    let center = world.run("FinishFreeform").center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_sculpt_command(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|r| r.text == "Sculpt") {
        let panel = world.run("Surface").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let center = world.run("Sculpt").center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(SCULPT_WINDOW).is_some(),
        "expected Sculpt dialog to open, saw {}",
        world.text()
    );
}

fn find_model_row_prefix(world: &ApplicationWorld, prefix: &str) -> [f32; 2] {
    let (origin, size) = super::super::super::diagnostics::window_geometry("Model")
        .expect("expected Model browser window");
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let p = run.center();
            run.text.starts_with(prefix)
                && p[0] >= origin[0]
                && p[0] <= origin[0] + size[0]
                && p[1] >= origin[1]
                && p[1] <= origin[1] + size[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "expected row starting with {:?} in window \"Model\", which shows {:?}",
                prefix,
                world.window_text("Model")
            )
        })
        .center()
}

pub(super) fn expand_browser_folder_and_click_body(
    world: &mut ApplicationWorld,
    folder_squeezed: &str,
    body_squeezed: &str,
) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(body_squeezed) {
        let folder = find_model_row_prefix(world, folder_squeezed);
        world.click(super::super::super::diagnostics::pointer_pixels(folder));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(body_squeezed) {
            let folder = find_model_row_prefix(world, folder_squeezed);
            world.double_click(super::super::super::diagnostics::pointer_pixels(folder));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let row = world.run_in_window("Model", body_squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_form3_surface(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    let srf = browser
        .surface_bodies
        .first()
        .expect("expected Form3 surface body under Surface Bodies");
    let squeezed = super::super::super::world::squeezed(&srf.name);
    expand_browser_folder_and_click_body(world, "SurfaceBodies", &squeezed);
}

pub(super) fn select_spherical_solid(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    let form2_id = browser
        .features
        .iter()
        .find(|f| f.name == "Form2")
        .expect("expected Form2 feature in browser")
        .id;
    let solid = browser
        .bodies
        .iter()
        .find(|b| b.feature == form2_id)
        .expect("expected spherical solid body for Form2");
    let squeezed = super::super::super::world::squeezed(&solid.name);
    expand_browser_folder_and_click_body(world, "SolidBodies", &squeezed);
}

pub(super) fn expand_side_selection(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text(SCULPT_WINDOW));
    if text.contains(">>SideSelection") {
        click_window_control(world, SCULPT_WINDOW, ">> Side Selection");
    }
}

pub(super) fn assert_sculpt_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .sculpt_preview
        .expect("expected sculpt_preview");
    assert_eq!(
        preview.result,
        GuiSculptPreview::Ready,
        "expected Ready sculpt preview, got {:?}",
        preview.result
    );
}

pub(super) fn count_red_preview_triangles(world: &mut ApplicationWorld) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| tri.color[0] > 0.85 && tri.color[1] < 0.25 && tri.color[2] < 0.25)
        .count()
}
