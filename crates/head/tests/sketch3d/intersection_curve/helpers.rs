// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Intersection Curve canonical BDD scenarios (`sketch3d/intersection-curve`).
use super::super::*;
use oblikovati_gui::{
    GuiOriginPlaneKind, GuiSpatialIntersectionSelector, GuiSpatialLineState, GuiSpatialSketchAction,
};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const INTERSECTION_DIALOG: &str = "3D Intersection Curve";
pub(super) const INTERSECTION_ERROR_DIALOG: &str = "Create Intersection Curve";
// Front end face center of centered-block-candidate.opd (40x25mm centered on XY, extruded +20mm in Z -> cm).
pub(super) const FRONT_FACE_CENTER: [f64; 3] = [0.0, 0.0, 2.0];

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state")
}

pub(super) fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

pub(super) fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

pub(super) fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

pub(super) fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: pixel,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn click_intersection_ribbon_button(world: &mut ApplicationWorld) {
    let squeezed = super::super::world::squeezed("Intersection Curve");
    let center = world
        .run_in_window("##application-ribbon", &squeezed)
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_solid_front_face(world: &mut ApplicationWorld) {
    let px = project_model_pixel(world, FRONT_FACE_CENTER);
    click_pixel(world, px);
}

pub(super) fn expand_origin_in_browser(world: &mut ApplicationWorld) {
    if !world.shows("YZ Plane") {
        world.press_disclosure("Origin");
        world.pump(Vec::new());
    }
    world.expect_text("XY Plane");
    world.expect_text("YZ Plane");
}

pub(super) fn click_origin_plane_in_browser(world: &mut ApplicationWorld, label: &str) {
    expand_origin_in_browser(world);
    let squeezed = super::super::world::squeezed(label);
    let center = world.run_in_window("Model", &squeezed).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_dialog_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn assert_dialog_open_with_selector1(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(INTERSECTION_DIALOG).is_some(),
        "expected {INTERSECTION_DIALOG} dialog to be open"
    );
    let ic = spatial_state(world).intersection_curve;
    assert!(ic.active, "expected Intersection Curve tool to be active");
    assert!(
        !ic.error_open,
        "expected no Intersection Curve error dialog"
    );
    assert_eq!(
        ic.active_selector,
        GuiSpatialIntersectionSelector::First,
        "expected selector 1 to be active"
    );
}

pub(super) fn assert_dialog_closed_and_command_ended(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(INTERSECTION_DIALOG).is_none(),
        "expected {INTERSECTION_DIALOG} dialog to be closed"
    );
    assert!(
        diagnostics::window_geometry(INTERSECTION_ERROR_DIALOG).is_none(),
        "expected {INTERSECTION_ERROR_DIALOG} dialog to be closed"
    );
    let ic = spatial_state(world).intersection_curve;
    assert!(!ic.active, "expected Intersection Curve command ended");
    assert!(!ic.error_open, "expected error state cleared");
}

pub(super) fn assert_plane_selected(world: &mut ApplicationWorld, expected: GuiOriginPlaneKind) {
    assert_eq!(
        spatial_state(world).intersection_curve.second_plane,
        Some(expected),
        "expected origin plane {expected:?} to be selected in selector 2"
    );
}
