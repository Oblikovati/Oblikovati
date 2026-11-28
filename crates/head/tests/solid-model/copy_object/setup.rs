// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Modify Copy Object scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiCopyObjectPreview;
use oblikovati_viewport::ViewportNavigation;

pub(super) const COPY_OBJECT_WINDOW: &str = "Copy Object";
pub(super) const COMPOSITE1_WINDOW: &str = "Composite1";

pub(super) fn open_copy_object_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world.scratch_folder().join(source.file_name().unwrap());
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|error| panic!("copy-object fixture {source:?}: {error}"));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn open_copy_object_ribbon(world: &mut ApplicationWorld) {
    super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Modify");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let run = world
        .run_in_window("##ribbon-additional-PartModify", "CopyObject")
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(COPY_OBJECT_WINDOW).is_some(),
        "expected Copy Object panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_copy_object_control(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window(COPY_OBJECT_WINDOW, label).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn set_delete_original(world: &mut ApplicationWorld, desired: bool) {
    let current = world
        .state()
        .copy_object_preview
        .as_ref()
        .is_some_and(|preview| preview.request.delete_original);
    if current != desired {
        click_copy_object_control(world, "DeleteOriginal");
    }
    let updated = world
        .state()
        .copy_object_preview
        .as_ref()
        .is_some_and(|preview| preview.request.delete_original);
    assert_eq!(
        updated, desired,
        "expected Delete Original checkbox to be {desired}"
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

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|error| panic!("model pixel for {point:?}: {error}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_visible_solid_centroid(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    let triangles = &world.app().window.scene_triangles;
    assert!(
        !triangles.is_empty(),
        "expected rendered solid triangles in viewport"
    );
    let mut sum = [0.0_f64; 3];
    let mut count = 0usize;
    for tri in triangles {
        for v in tri.positions {
            sum[0] += f64::from(v[0]);
            sum[1] += f64::from(v[1]);
            sum[2] += f64::from(v[2]);
            count += 1;
        }
    }
    let center = [
        sum[0] / count as f64,
        sum[1] / count as f64,
        sum[2] / count as f64,
    ];
    click_model_point(world, center);
}

pub(super) fn select_two_bodies_in_two_bodies_part(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    // Block top face at (2.0, 1.5, 2.0) and cylinder top face at (1.0, 1.5, 3.0).
    click_model_point(world, [2.0, 1.5, 2.0]);
    click_model_point(world, [1.0, 1.5, 3.0]);
    let preview = world
        .state()
        .copy_object_preview
        .expect("expected Copy Object preview after selecting two bodies");
    assert_eq!(
        preview.request.source_bodies.len(),
        2,
        "expected 2 bodies selected, saw {:?}",
        preview.request
    );
}

pub(super) fn expect_ready_preview(world: &mut ApplicationWorld) {
    for _ in 0..8 {
        if let Some(preview) = world.state().copy_object_preview
            && preview.result == GuiCopyObjectPreview::Ready
        {
            return;
        }
        world.pump(Vec::new());
    }
    panic!(
        "expected Ready Copy Object preview, saw {:?}",
        world.state().copy_object_preview
    );
}

pub(super) fn set_cylinder_visibility(world: &mut ApplicationWorld, visible: bool) {
    let doc = world.state().document.expect("expected active document");
    let browser = world.state().browser.expect("expected browser");
    let cyl = browser
        .bodies
        .get(1)
        .expect("expected Solid2 (cylindrical solid) in two-bodies.opd");
    let key = cyl.key.clone();
    world
        .app()
        .owner
        .browser_choice_from_gui(
            doc,
            &oblikovati_gui::GuiBrowserChoice::BodyVisible { key, visible },
        )
        .expect("expected body visibility toggle");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn create_six_zero_offset_surfaces_from_block(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("expected active document");
    world
        .app()
        .owner
        .create_zero_offset_surfaces_for_first_body(doc)
        .expect("expected six zero-offset surface bodies from block faces");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn right_click_feature_and_choose_redefine(
    world: &mut ApplicationWorld,
    feature_name: &str,
) {
    let squeezed = feature_name.replace(' ', "");
    let center = world.run_in_window("Model", &squeezed).center();
    world.right_click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.click_text("Redefine");
    world.pump(Vec::new());
    world.pump(Vec::new());
}
