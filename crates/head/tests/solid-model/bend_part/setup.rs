// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Modify Bend Part scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiBendPartPreview;
use oblikovati_viewport::ViewportNavigation;

pub(super) const BEND_WINDOW: &str = "Bend Part";

pub(super) fn open_disposable_bend_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world
        .scratch_folder()
        .join(source.file_name().unwrap().to_str().unwrap());
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|error| panic!("bend part fixture {source:?}: {error}"));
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

pub(super) fn open_bend_part_from_ribbon(world: &mut ApplicationWorld) {
    super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Modify");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let run = world
        .run_in_window("##ribbon-additional-PartModify", "BendPart")
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(BEND_WINDOW).is_some(),
        "expected Bend Part panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_bend_control(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window(BEND_WINDOW, label).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([380, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn scene_bounds(world: &mut ApplicationWorld) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for tri in &world.app().window.scene_triangles {
        for vertex in tri.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(vertex[axis]);
                max[axis] = max[axis].max(vertex[axis]);
            }
        }
    }
    (min, max)
}

pub(super) fn scene_centroid(world: &mut ApplicationWorld) -> [f64; 3] {
    let mut sum = [0.0f64; 3];
    let mut count = 0usize;
    for tri in &world.app().window.scene_triangles {
        for vertex in tri.positions {
            sum[0] += f64::from(vertex[0]);
            sum[1] += f64::from(vertex[1]);
            sum[2] += f64::from(vertex[2]);
            count += 1;
        }
    }
    assert!(count > 0, "expected non-empty scene triangles");
    [
        sum[0] / count as f64,
        sum[1] / count as f64,
        sum[2] / count as f64,
    ]
}

pub(super) fn click_crossing_sketch_line(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    let (min, max) = scene_bounds(world);
    let cx = f64::from((min[0] + max[0]) * 0.5);
    let cy = f64::from((min[1] + max[1]) * 0.5);
    let z_top = f64::from(max[2]);
    let candidates = [
        [cx, cy, z_top],
        [cx, f64::from(min[1]) - 0.15, z_top],
        [cx, f64::from(max[1]) + 0.15, z_top],
        [cx, f64::from(min[1]) + 0.3, z_top],
        [cx, f64::from(max[1]) - 0.3, z_top],
    ];
    for point in candidates {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .bend_part_preview
            .as_ref()
            .is_some_and(|preview| preview.request.sketch.is_some())
        {
            return;
        }
    }
    panic!(
        "expected viewport click on crossing sketch line to populate Bend Line; preview={:?}",
        world.state().bend_part_preview
    );
}

pub(super) fn click_solid_in_viewport(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    let (min, max) = scene_bounds(world);
    let cx = f64::from((min[0] + max[0]) * 0.5);
    let cy = f64::from((min[1] + max[1]) * 0.5);
    let cz = f64::from((min[2] + max[2]) * 0.5);
    let candidates = [
        [cx, cy, f64::from(max[2])],
        [cx, cy, cz],
        [cx + 0.15, cy + 0.15, f64::from(max[2])],
    ];
    for point in candidates {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .bend_part_preview
            .as_ref()
            .is_some_and(|preview| preview.request.body.is_some())
        {
            return;
        }
    }
    panic!(
        "expected viewport click on solid to populate Bend Part Solid; preview={:?}",
        world.state().bend_part_preview
    );
}

pub(super) fn wait_for_ready_preview(world: &mut ApplicationWorld) {
    for _ in 0..6 {
        if world
            .state()
            .bend_part_preview
            .as_ref()
            .is_some_and(|p| p.result == GuiBendPartPreview::Ready)
        {
            return;
        }
        world.pump(Vec::new());
    }
    panic!(
        "expected Ready Bend Part preview, saw {:?}",
        world.state().bend_part_preview
    );
}

pub(super) fn double_click_browser_feature(world: &mut ApplicationWorld, squeezed_label: &str) {
    let center = world.run_in_window("Model", squeezed_label).center();
    let pixel = super::super::super::diagnostics::pointer_pixels(center);
    world.double_click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}
