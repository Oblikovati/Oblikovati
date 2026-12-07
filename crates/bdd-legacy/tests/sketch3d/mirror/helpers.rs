// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Mirror canonical BDD scenarios (`sketch3d/mirror`).
use super::super::*;
use oblikovati_gui::{GuiOriginPlaneKind, GuiSpatialLineState, GuiSpatialMirrorPickMode};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

// FreeLines coordinates in cm (10 mm = 1 cm).
pub(super) const LINE_ONE_MID: [f64; 3] = [-3.5, -2.0, 8.0];
pub(super) const LINE_TWO_MID: [f64; 3] = [3.0, -0.5, 8.5];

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

pub(super) fn right_click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position: pixel,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    let modifiers = ViewportModifiers::default();
    let key = ViewportPhysicalKey::Escape;
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            pressed: true,
            command: None,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            pressed: false,
            command: None,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn click_mirror_ribbon_button(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "Mirror")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn click_mirror_palette_button(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world.run_in_window("Mirror", &squeezed).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn expand_origin_in_browser(world: &mut ApplicationWorld) {
    if !world.shows("YZ Plane") {
        world.press_disclosure("Origin");
        world.pump(Vec::new());
    }
    world.expect_text("YZ Plane");
}

pub(super) fn click_origin_plane_in_browser(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world.run_in_window("Model", &squeezed).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn assert_mirror_open(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Mirror").is_some(),
        "expected floating Mirror dialog to be visible"
    );
    assert!(
        spatial_state(world).mirror.active,
        "expected Mirror tool to be active"
    );
}

pub(super) fn assert_mirror_closed(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Mirror").is_none(),
        "expected Mirror dialog to be closed"
    );
    assert!(
        !spatial_state(world).mirror.active,
        "expected Mirror tool to be inactive"
    );
}

pub(super) fn assert_plane_selected(world: &mut ApplicationWorld, expected: GuiOriginPlaneKind) {
    let st = spatial_state(world);
    if st.parallel_active && st.parallel_highlighted_plane == Some(expected) {
        return;
    }
    assert_eq!(
        st.mirror.selected_plane,
        Some(expected),
        "expected selected mirror plane {expected:?}"
    );
    assert_eq!(
        st.mirror.pick_mode,
        GuiSpatialMirrorPickMode::MirrorPlane,
        "expected Mirror Plane pick mode active"
    );
}

pub(super) fn has_blue_mirror_plane_cue(world: &mut ApplicationWorld) -> bool {
    let overlay = world.app().owner.datum_overlay_for_test();
    overlay
        .planes
        .iter()
        .any(|p| p.fill.b > 0.8 && p.fill.a > 0.1 && p.fill.a < 0.8)
}

pub(super) fn blue_spatial_line_count(world: &mut ApplicationWorld) -> usize {
    let overlay = world.app().owner.datum_overlay_for_test();
    overlay
        .axes
        .iter()
        .filter(|a| a.selected && a.color.b > 0.9 && a.color.r < 0.3)
        .count()
}

pub(super) fn purple_spatial_line_count(world: &mut ApplicationWorld) -> usize {
    let overlay = world.app().owner.datum_overlay_for_test();
    overlay
        .axes
        .iter()
        .filter(|a| a.color.r > 0.6 && a.color.b > 0.85 && a.color.g < 0.4)
        .count()
}
