// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Pattern Sketch Driven Pattern scenarios (01..08, #3918).
use super::super::super::*;
use oblikovati_gui::{
    GuiSketchDrivenPatternComputeMethod, GuiSketchDrivenPatternOrientation,
    GuiSketchDrivenPatternPreview,
};
use oblikovati_viewport::ViewportNavigation;

pub(super) const SDP_WINDOW: &str = "Sketch Driven Pattern";
pub(super) const FAILURE_WINDOW: &str = "Edit Sketch Driven Pattern Failure";

pub(super) fn open_sdp_ribbon(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "SketchDriven") {
        let center = world.run("SketchDriven").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        let pattern = world.run("Pattern").center();
        world.click(super::super::super::diagnostics::pointer_pixels(pattern));
        world.pump(Vec::new());
        let center = world.run("SketchDriven").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(SDP_WINDOW).is_some(),
        "expected Sketch Driven Pattern panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_sdp_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(SDP_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_sdp_clear_on_row(world: &mut ApplicationWorld, row_label: &str) {
    let squeezed = super::super::super::world::squeezed(row_label);
    let row_y = world.run_in_window(SDP_WINDOW, &squeezed).center()[1];
    let (origin, size) = super::super::super::diagnostics::window_geometry(SDP_WINDOW)
        .expect("expected Sketch Driven Pattern window");
    let clear = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            r.text == "Clear"
                && r.center()[0] >= origin[0]
                && r.center()[0] <= origin[0] + size[0]
                && r.center()[1] >= row_y
                && r.center()[1] <= row_y + 38.0
        })
        .min_by(|a, b| {
            (a.center()[1] - row_y)
                .abs()
                .total_cmp(&(b.center()[1] - row_y).abs())
        })
        .unwrap_or_else(|| {
            panic!(
                "expected Clear button near {row_label} (y={row_y}), saw {}",
                world.window_text(SDP_WINDOW)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(clear));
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

pub(super) fn reopen_sdp1(world: &mut ApplicationWorld) {
    let squeezed = super::super::super::world::squeezed("Sketch Driven Pattern1");
    let center = world.run_in_window("Model", &squeezed).center();
    world.double_click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    if super::super::super::diagnostics::window_geometry(SDP_WINDOW).is_none() {
        let row = world.run_in_window("Model", &squeezed).center();
        world.right_click(super::super::super::diagnostics::pointer_pixels(row));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let edit = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| world.frame.is_popup_row(run) && run.text == "EditFeature")
            .unwrap_or_else(|| {
                panic!(
                    "expected EditFeature for Sketch Driven Pattern1, saw {}",
                    world.text()
                )
            })
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(edit));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        super::super::super::diagnostics::window_geometry(SDP_WINDOW).is_some(),
        "expected Sketch Driven Pattern panel to reopen, saw {}",
        world.text()
    );
}

pub(super) fn accept_sdp_and_wait(world: &mut ApplicationWorld) {
    click_sdp_control(world, "OK");
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(SDP_WINDOW).is_none(),
        "expected Sketch Driven Pattern panel to close after OK, preview={:?}",
        world.state().sketch_driven_pattern_preview
    );
}

pub(super) fn cancel_sdp_modal_or_panel(world: &mut ApplicationWorld) {
    if super::super::super::diagnostics::window_geometry(FAILURE_WINDOW).is_some() {
        let center = world.run_in_window(FAILURE_WINDOW, "Cancel").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        return;
    }
    click_sdp_control(world, "Cancel");
}

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([340, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|e| panic!("model_pixel({point:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_planar_side_face(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    // Block spans X in [-4, 0], Y in [-2.5, 0], Z in [0, 2] cm; click planar +X side face at (0, -1.25, 1.0).
    click_model_point(world, [0.0, -1.25, 1.0]);
    if world
        .state()
        .sketch_driven_pattern_preview
        .as_ref()
        .is_none_or(|p| p.request.reference_face.is_none())
    {
        // Fallback to -Y side face at (-2.0, -2.5, 1.0) if +X is back-facing in current view.
        click_model_point(world, [-2.0, -2.5, 1.0]);
    }
}

pub(super) fn click_top_corner_vertex(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    // Top corner vertex at (0, 0, 20) mm = [0.0, 0.0, 2.0] cm.
    click_model_point(world, [0.0, 0.0, 2.0]);
}

pub(super) fn create_initial_pattern_first_orientation(world: &mut ApplicationWorld) {
    open_sdp_ribbon(world);
    click_browser_item(world, "Emboss1");
    assert_sdp_ready(world);
    accept_sdp_and_wait(world);
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Sketch Driven Pattern1"),
        "expected Sketch Driven Pattern1 in browser: {:?}",
        browser.features
    );
}

pub(super) fn edit_with_second_orientation_side_face_and_corner_base(world: &mut ApplicationWorld) {
    reopen_sdp1(world);
    click_sdp_control(world, "Reference Face");
    click_planar_side_face(world);
    click_sdp_control(world, "Select Base Point");
    click_top_corner_vertex(world);
    assert_sdp_ready(world);
    accept_sdp_and_wait(world);
}

pub(super) fn assert_sdp_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .sketch_driven_pattern_preview
        .expect("expected sketch driven pattern preview state");
    assert_eq!(
        preview.result,
        GuiSketchDrivenPatternPreview::Ready,
        "expected Ready preview, got {preview:?}"
    );
}

pub(super) fn assert_sdp_orientation(
    world: &mut ApplicationWorld,
    expected: GuiSketchDrivenPatternOrientation,
) {
    let preview = world
        .state()
        .sketch_driven_pattern_preview
        .expect("expected sketch driven pattern preview state");
    assert_eq!(preview.request.orientation, expected);
}

pub(super) fn assert_sdp_compute_method(
    world: &mut ApplicationWorld,
    expected: GuiSketchDrivenPatternComputeMethod,
) {
    let preview = world
        .state()
        .sketch_driven_pattern_preview
        .expect("expected sketch driven pattern preview state");
    assert_eq!(preview.request.compute_method, expected);
}

pub(super) fn raised_top_triangle_count(world: &mut ApplicationWorld) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|t| t.positions.iter().any(|p| p[2] > 2.02))
        .count()
}
