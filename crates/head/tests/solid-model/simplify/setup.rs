// SPDX-License-Identifier: GPL-2.0-only
//! Shared live Wayland desktop BDD helpers for Part Simplify scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiSimplifyPreview;
use oblikovati_model::feature::simplify::{
    SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyRemovalMode,
};
use oblikovati_viewport::{ViewportCamera, ViewportNavigation, ViewportPhysicalKey};

pub(super) const SIMPLIFY_WINDOW: &str = "Simplify";

pub(super) fn wait_for_simplify_preview(world: &mut ApplicationWorld) {
    for _ in 0..8 {
        if world.state().simplify_preview.is_some() {
            return;
        }
        world.pump(Vec::new());
    }
}

pub(super) fn open_simplify_ribbon(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Simplify") {
        let center = world.run("Simplify").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        let group = world.run("Simplification").center();
        world.click(super::super::super::diagnostics::pointer_pixels(group));
        world.pump(Vec::new());
        let center = world.run("Simplify").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    wait_for_simplify_preview(world);
    assert!(
        super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_some(),
        "expected Simplify panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_simplify_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(SIMPLIFY_WINDOW, &squeezed).center();
    let pixel = super::super::super::diagnostics::pointer_pixels(center);
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_combo_under_label(world: &mut ApplicationWorld, label: &str, option: &str) {
    let squeezed_label = super::super::super::world::squeezed(label);
    let anchor = world
        .run_in_window(SIMPLIFY_WINDOW, &squeezed_label)
        .clone();
    let (origin, size) =
        super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).unwrap();
    // Combo sits on the same row to the right of its label inside the Simplify panel.
    let combo_pt = [origin[0] + size[0] * 0.72, anchor.center()[1]];
    world.click(super::super::super::diagnostics::pointer_pixels(combo_pt));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let squeezed_opt = super::super::super::world::squeezed(option);
    let choice = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == squeezed_opt && run.list > anchor.list)
        .or_else(|| {
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| run.text == squeezed_opt)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected combo option {option:?} under {label:?}, saw {:?}",
                world.frame.runs
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(choice));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn enter_field_under_label(world: &mut ApplicationWorld, label: &str, value: &str) {
    let squeezed_label = super::super::super::world::squeezed(label);
    let anchor = world
        .run_in_window(SIMPLIFY_WINDOW, &squeezed_label)
        .clone();
    let (origin, size) =
        super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).unwrap();
    let field_pt = [origin[0] + size[0] * 0.72, anchor.center()[1]];
    world.click(super::super::super::diagnostics::pointer_pixels(field_pt));
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn set_exclude_by_size(world: &mut ApplicationWorld, want: bool) {
    wait_for_simplify_preview(world);
    for _ in 0..3 {
        let current = world
            .state()
            .simplify_preview
            .as_ref()
            .is_some_and(|p| p.request.exclude_by_size);
        if current == want {
            return;
        }
        click_simplify_control(world, "Exclude Bodies by size");
    }
}

pub(super) fn set_advanced_option(world: &mut ApplicationWorld, label: &str, want: bool) {
    let current = world.state().simplify_preview.as_ref().is_some_and(|p| {
        if label.contains("voids") {
            p.request.fill_internal_voids
        } else {
            p.request.remove_internal_bodies
        }
    });
    if current != want {
        click_simplify_control(world, label);
    }
}

pub(super) fn create_simplify1_without_size_exclusion(world: &mut ApplicationWorld) {
    open_simplify_ribbon(world);
    set_exclude_by_size(world, false);
    click_simplify_control(world, "OK");
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Simplify1" && f.kind == "Simplify"),
        "expected Simplify1 in browser, saw {:?}",
        browser.features
    );
}

pub(super) fn double_click_simplify1(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Simplify1").center();
    let pixel = super::super::super::diagnostics::pointer_pixels(center);
    world.double_click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    if super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none() {
        let row = world.run_in_window("Model", "Simplify1").center();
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
                    "expected EditFeature popup item for Simplify1, saw {}",
                    world.text()
                )
            })
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(edit));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    wait_for_simplify_preview(world);
    assert!(
        super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_some(),
        "expected Simplify panel to reopen on Simplify1 double-click"
    );
}

pub(super) fn simplify_panel_text(world: &ApplicationWorld) -> String {
    super::super::super::world::squeezed(&world.window_text(SIMPLIFY_WINDOW))
}

pub(super) fn simplify_preview_ready(world: &mut ApplicationWorld) -> bool {
    world
        .state()
        .simplify_preview
        .as_ref()
        .is_some_and(|p| matches!(p.result, GuiSimplifyPreview::Ready))
}

pub(super) fn frame_point_clear_of_panel(
    world: &mut ApplicationWorld,
    target: [f64; 3],
    eye: [f64; 3],
    scale: f64,
) {
    let camera = ViewportCamera {
        eye,
        target,
        up: [0.0, 1.0, 0.0],
        scale,
        near: 0.1,
        far: 5000.0,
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
        .unwrap_or_else(|e| panic!("expected model point {point:?} to project into viewport: {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn revolve_sketch9_as_new_solid(world: &mut ApplicationWorld) {
    // Frame Sketch9 (circle at (900, 30) mm, centerline (850..950, 0) mm) clear of the Revolution panel.
    frame_point_clear_of_panel(world, [90.0, 1.5, 0.0], [90.0, 1.5, 60.0], 14.0);
    world.click_text("Revolve");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry("Revolution").is_some(),
        "expected Revolution panel to open"
    );
    // Pick Sketch9's centerline midpoint (900, 0) mm = (90.0, 0.0, 0.0) cm as the revolution axis.
    click_model_point(world, [90.0, 0.0, 0.0]);
    let text = super::super::super::world::squeezed(&world.window_text("Revolution"));
    if text.contains("NewSolid") {
        let ns = world.run_in_window("Revolution", "NewSolid").center();
        world.click(super::super::super::diagnostics::pointer_pixels(ns));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let ok = world.run_in_window("Revolution", "OK").center();
    world.click(super::super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn current_solid_count(world: &mut ApplicationWorld) -> usize {
    world.state().browser.as_ref().map_or(0, |b| b.bodies.len())
}

pub(super) fn current_preview_request(
    world: &mut ApplicationWorld,
) -> oblikovati_gui::GuiSimplifyRequest {
    world
        .state()
        .simplify_preview
        .as_ref()
        .expect("expected active simplify preview")
        .request
        .clone()
}

pub(super) fn assert_body_mode_and_envelope(
    world: &mut ApplicationWorld,
    mode: SimplifyBodyMode,
    env_mode: SimplifyEnvelopeMode,
    env_type: SimplifyEnvelopeType,
) {
    let req = current_preview_request(world);
    assert_eq!(req.body_mode, mode);
    assert_eq!(req.envelope_mode, env_mode);
    assert_eq!(req.envelope_type, env_type);
}

pub(super) fn assert_removal_modes(
    world: &mut ApplicationWorld,
    hole: SimplifyRemovalMode,
    fillet: SimplifyRemovalMode,
    chamfer: SimplifyRemovalMode,
) {
    let req = current_preview_request(world);
    assert_eq!(req.remove_holes.mode, hole);
    assert_eq!(req.remove_fillets.mode, fillet);
    assert_eq!(req.remove_chamfers.mode, chamfer);
}
