// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Pattern Mirror scenarios (mirror-01..07, #3918).
use super::super::super::*;
use oblikovati_gui::{GuiMirrorMode, GuiMirrorOriginPlane, GuiMirrorPlaneRef, GuiMirrorPreview};
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

pub(super) const MIRROR_WINDOW: &str = "Mirror";
pub(super) const FAILURE_WINDOW: &str = "Edit Mirror Pattern Failure";
pub(super) const THICKEN_WINDOW: &str = "Thicken/Offset";

pub(super) fn open_mirror_ribbon(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Mirror") {
        let center = world.run("Mirror").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        let pattern = world.run("Pattern").center();
        world.click(super::super::super::diagnostics::pointer_pixels(pattern));
        world.pump(Vec::new());
        let center = world.run("Mirror").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_some(),
        "expected Mirror panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_mirror_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(MIRROR_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_browser_item(world: &mut ApplicationWorld, name: &str) {
    let squeezed = super::super::super::world::squeezed(name);
    let center = world.run_in_window("Model", &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn reopen_mirror1(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Mirror1").center();
    world.double_click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    if super::super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_none() {
        let row = world.run_in_window("Model", "Mirror1").center();
        world.right_click(super::super::super::diagnostics::pointer_pixels(row));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let edit = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| world.frame.is_popup_row(run) && run.text == "EditFeature")
            .unwrap_or_else(|| panic!("expected EditFeature for Mirror1, saw {}", world.text()))
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(edit));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        super::super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_some(),
        "expected Mirror panel to reopen for Mirror1, saw {}",
        world.text()
    );
}

pub(super) fn accept_mirror_and_wait(world: &mut ApplicationWorld) {
    click_mirror_control(world, "OK");
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_none(),
        "expected Mirror panel to close after OK, preview={:?}",
        world.state().mirror_preview
    );
}

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([360, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|e| panic!("model_pixel({point:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn open_thicken_ribbon(world: &mut ApplicationWorld) {
    super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Modify");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let run = world
        .run_in_window("##ribbon-additional-PartModify", "Thicken/Offset")
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(THICKEN_WINDOW).is_some(),
        "expected Thicken/Offset panel to open, saw {}",
        world.text()
    );
}

fn click_thicken_control(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window(THICKEN_WINDOW, label).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn replace_thicken_distance(world: &mut ApplicationWorld, value: &str) {
    let row = world.run_in_window(THICKEN_WINDOW, "Distance").clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(THICKEN_WINDOW).unwrap();
    let field = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.68,
        row.center()[1],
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

pub(super) fn create_thickened_disk_new_solid(world: &mut ApplicationWorld) {
    open_thicken_ribbon(world);
    pan_clear_of_panel(world);
    // In two-bodies.opd, cylinder extends to z = 3.0 cm centered at (1.0, 1.5).
    click_model_point(world, [1.0, 1.5, 3.0]);
    click_thicken_control(world, "NewSolid");
    replace_thicken_distance(world, "1 mm");
    click_thicken_control(world, "OK");
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(THICKEN_WINDOW).is_none(),
        "expected Thicken/Offset panel to close after creating disk"
    );
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Thicken1"),
        "expected Thicken1 in browser: {:?}",
        browser.features
    );
}

pub(super) fn create_offset_surface_1mm(world: &mut ApplicationWorld) {
    open_thicken_ribbon(world);
    click_thicken_control(world, "Surface");
    pan_clear_of_panel(world);
    // Top planar face of Extrude1 block [0..4, 0..3, 0..2] clear of cylinder at (1.0, 1.5).
    click_model_point(world, [3.0, 1.5, 2.0]);
    replace_thicken_distance(world, "1 mm");
    click_thicken_control(world, "OK");
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(THICKEN_WINDOW).is_none(),
        "expected Thicken/Offset panel to close after OffsetSrf1"
    );
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "OffsetSrf1"),
        "expected OffsetSrf1 in browser: {:?}",
        browser.features
    );
}

pub(super) fn assert_mirror_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview state");
    assert_eq!(
        preview.result,
        GuiMirrorPreview::Ready,
        "expected Ready mirror preview, got {preview:?}"
    );
}

pub(super) fn assert_origin_plane_selected(
    world: &mut ApplicationWorld,
    expected: GuiMirrorOriginPlane,
) {
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview state");
    assert_eq!(
        preview.request.plane_ref,
        Some(GuiMirrorPlaneRef::Origin(expected)),
        "expected origin plane {expected:?}, got {:?}",
        preview.request.plane_ref
    );
}

pub(super) fn assert_mirror_mode(world: &mut ApplicationWorld, expected: GuiMirrorMode) {
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview state");
    assert_eq!(preview.request.mode, expected);
}
