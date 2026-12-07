// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch `3D Transform` canonical BDD scenarios (`sketch3d/3d-transform`).
use super::super::*;
use oblikovati_gui::GuiSpatialLineState;
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const TOOLBAR_WINDOW: &str = "3D Transform";
pub(super) const INLINE_WINDOW: &str = "##spatial-transform-inline";
pub(super) const GIZMO_ARC_RADIUS: f64 = 1.25;
pub(super) const GIZMO_SQUARE_MID: f64 = 0.70;

pub(super) const BASELINE_POINTS_CM: [[f64; 3]; 5] = [
    [-2.0, 0.0, 0.0],
    [0.0, 0.0, 0.0],
    [0.0, 2.0, 1.0],
    [2.0, 2.0, 0.0],
    [2.0, 0.0, 1.0],
];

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

pub(super) fn seed_connected_segments(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let l1 = world
        .app()
        .owner
        .add_spatial_line_for_test(doc, BASELINE_POINTS_CM[0], BASELINE_POINTS_CM[1]);
    let end1 = active_spatial_sketch(world)
        .line(l1)
        .expect("first line")
        .endpoints[1];
    let l2 = world
        .app()
        .owner
        .add_spatial_connected_line_for_test(doc, end1, BASELINE_POINTS_CM[2]);
    let end2 = active_spatial_sketch(world)
        .line(l2)
        .expect("second line")
        .endpoints[1];
    let _ = world
        .app()
        .owner
        .add_spatial_connected_line_for_test(doc, end2, BASELINE_POINTS_CM[3]);
    world.pump(Vec::new());
}

pub(super) fn seed_standalone_point(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let _ = world
        .app()
        .owner
        .add_spatial_free_point_for_test(doc, BASELINE_POINTS_CM[4], false);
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

pub(super) fn drag_pixel(world: &mut ApplicationWorld, from: [i32; 2], to: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: from,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: from,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Motion {
            position: to,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: to,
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

pub(super) fn click_transform_ribbon_button(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "3DTransform")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn click_toolbar_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world.run_in_window(TOOLBAR_WINDOW, &squeezed).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn click_first_segment(world: &mut ApplicationWorld) {
    let mid = first_segment_mid(world);
    let px = project_model_pixel(world, mid);
    click_pixel(world, px);
}

pub(super) fn right_click_first_segment(world: &mut ApplicationWorld) {
    let mid = first_segment_mid(world);
    let px = project_model_pixel(world, mid);
    right_click_pixel(world, px);
}

fn first_segment_mid(world: &mut ApplicationWorld) -> [f64; 3] {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .lines()
        .first()
        .and_then(|l| sketch.line_endpoints(l))
        .expect("expected first straight segment");
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5]
}

pub(super) fn rotation_y_handle_world(origin: [f64; 3], axes: [[f64; 3]; 3]) -> [f64; 3] {
    let (s, c) = std::f64::consts::FRAC_PI_4.sin_cos();
    [
        origin[0] + axes[0][0] * GIZMO_ARC_RADIUS * c + axes[2][0] * GIZMO_ARC_RADIUS * s,
        origin[1] + axes[0][1] * GIZMO_ARC_RADIUS * c + axes[2][1] * GIZMO_ARC_RADIUS * s,
        origin[2] + axes[0][2] * GIZMO_ARC_RADIUS * c + axes[2][2] * GIZMO_ARC_RADIUS * s,
    ]
}

pub(super) fn plane_xy_handle_world(origin: [f64; 3], axes: [[f64; 3]; 3]) -> [f64; 3] {
    [
        origin[0] + (axes[0][0] + axes[1][0]) * GIZMO_SQUARE_MID,
        origin[1] + (axes[0][1] + axes[1][1]) * GIZMO_SQUARE_MID,
        origin[2] + (axes[0][2] + axes[1][2]) * GIZMO_SQUARE_MID,
    ]
}

pub(super) fn assert_geometry_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 3, "expected 3 connected segments");
    assert_eq!(sketch.points().len(), 5, "expected 5 sketch points");
    for (idx, expected) in BASELINE_POINTS_CM.iter().enumerate() {
        let actual = sketch.points()[idx].position;
        for c in 0..3 {
            assert!(
                (actual[c] - expected[c]).abs() < 1e-6,
                "point {idx} changed: expected {expected:?}, got {actual:?}"
            );
        }
    }
}

pub(super) fn has_three_axis_gizmo(world: &mut ApplicationWorld) -> bool {
    let overlay = world.app().owner.datum_overlay_for_test();
    let has_red = overlay
        .axes
        .iter()
        .any(|a| a.color.r > 0.85 && a.color.g < 0.35 && a.color.b < 0.35);
    let has_green = overlay
        .axes
        .iter()
        .any(|a| a.color.g > 0.75 && a.color.r < 0.35 && a.color.b < 0.40);
    let has_blue = overlay
        .axes
        .iter()
        .any(|a| a.color.b > 0.85 && a.color.r < 0.35 && a.color.g < 0.60);
    has_red && has_green && has_blue && overlay.planes.len() >= 3
}

pub(super) fn has_blue_selected_segment(world: &mut ApplicationWorld) -> bool {
    let overlay = world.app().owner.datum_overlay_for_test();
    overlay
        .axes
        .iter()
        .any(|a| a.selected && a.color.b > 0.9 && a.color.r < 0.3)
}

pub(super) fn assert_status_prompt(world: &mut ApplicationWorld, expected: &str) {
    let prompt = spatial_state(world)
        .status_prompt
        .expect("expected active 3D Transform status prompt");
    assert_eq!(prompt, expected);
    assert!(
        world.shows(expected),
        "expected status bar to display {expected:?}"
    );
}

pub(super) fn has_purple_unselected_segments(world: &mut ApplicationWorld) -> bool {
    let overlay = world.app().owner.datum_overlay_for_test();
    overlay
        .axes
        .iter()
        .filter(|a| !a.selected && a.color.r > 0.6 && a.color.b > 0.85 && a.color.g < 0.4)
        .count()
        >= 3
}
