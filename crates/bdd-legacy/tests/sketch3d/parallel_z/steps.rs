// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel with Z Axis (`sketch3d/parallel-z`).
#[path = "arc_and_spline.rs"]
mod arc_and_spline;

use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialLineState;
use oblikovati_model::spatial_sketch::{SpatialAxis, SpatialSketch};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

const DIAG_START: [f64; 3] = [0.0, 0.0, 0.0];
const DIAG_END: [f64; 3] = [1.0, 2.0, 3.0];

fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state")
}

fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

fn hover_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![motion]);
    world.pump(Vec::new());
}

fn press_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    let modifiers = ViewportModifiers::default();
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        command: None,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        command: None,
        modifiers,
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
}

fn result_y(world: &ApplicationWorld, needle: &str) -> f32 {
    world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains(needle))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| panic!("expected {needle:?} in {:?}", world.frame.runs))
}

fn frame_front_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.5, 1.0, 1.5];
    cam.eye = [0.5, 1.0, 14.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

#[when("types \"Z Parallel\"")]
fn type_z_parallel(world: &mut ApplicationWorld) {
    let events: Vec<_> = "Z Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first command result appears under \"3D Sketch > Constrain > Z Parallel\"")]
fn first_result_z_parallel(world: &mut ApplicationWorld) {
    let y_z = result_y(world, "3DSketch>Constrain>ZParallel");
    let y_xz = result_y(world, "3DSketch>Constrain>XZParallel");
    assert!(
        y_z < y_xz,
        "expected Z Parallel above XZ Parallel ({y_z} < {y_xz})"
    );
}

#[then("the next command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn second_result_xz_parallel(world: &mut ApplicationWorld) {
    let y_z = result_y(world, "3DSketch>Constrain>ZParallel");
    let y_xz = result_y(world, "3DSketch>Constrain>XZParallel");
    let y_yz = result_y(world, "3DSketch>Constrain>YZParallel");
    assert!(
        y_z < y_xz && y_xz < y_yz,
        "expected XZ Parallel between Z Parallel and YZ Parallel ({y_z} < {y_xz} < {y_yz})"
    );
}

#[when("the user hovers over Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_z_parallel_in_ribbon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "ZParallel")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Z axis")]
fn tooltip_describes_z_parallel(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("parallel") && run.text.contains("Zaxis")),
        "expected Z axis parallel description in tooltip {:?}",
        world.frame.runs
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Z reference")]
fn verify_free_3d_line_not_parallel_to_z(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1, "expected 1 3D line segment");
    assert!(
        sketch.axis_constraints().is_empty() && sketch.parallel_constraints().is_empty(),
        "expected no geometric constraints initially"
    );
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    assert!(
        (b[0] - a[0]).abs() > 0.1 || (b[1] - a[1]).abs() > 0.1,
        "expected line not parallel to Z axis, got ({a:?}, {b:?})"
    );
}

#[when("the user clicks Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_z_parallel_in_ribbon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "ZParallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Z),
        "expected Parallel with Z Axis command active"
    );
}

#[then("the line is no longer visible in its previous projected span")]
fn line_no_longer_visible_in_previous_span(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    assert!(
        dist3(a, DIAG_START) > 0.1 && dist3(b, DIAG_END) > 0.1,
        "expected line endpoints to move from ({DIAG_START:?}, {DIAG_END:?}), got ({a:?}, {b:?})"
    );
    assert!(
        (b[0] - a[0]).abs() < 1e-6 && (b[1] - a[1]).abs() < 1e-6 && (b[2] - a[2]).abs() > 0.1,
        "expected line aligned with Z axis, got ({a:?}, {b:?})"
    );
    let pa = world
        .app()
        .window
        .native
        .view
        .model_pixel(a)
        .expect("project a");
    let pb = world
        .app()
        .window
        .native
        .view
        .model_pixel(b)
        .expect("project b");
    let oa = world
        .app()
        .window
        .native
        .view
        .model_pixel(DIAG_START)
        .expect("project orig a");
    let ob = world
        .app()
        .window
        .native
        .view
        .model_pixel(DIAG_END)
        .expect("project orig b");
    let dx = (pb[0] - pa[0]).abs();
    let dy = (pb[1] - pa[1]).abs();
    let orig_span = (ob[0] - oa[0]).abs() + (ob[1] - oa[1]).abs();
    assert!(
        orig_span > 10 && dx <= 2 && dy <= 2,
        "expected Z-aligned line to collapse in Front view (orig_span={orig_span}, dx={dx}, dy={dy})"
    );
}

#[then("the Parallel with Z Axis command remains active for another selection")]
fn parallel_z_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Z),
        "expected Parallel with Z Axis command to remain active"
    );
}

#[then("the Z-axis relation remains applied to the line")]
fn z_axis_relation_remains_applied(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = &sketch.lines()[0];
    let constraint = sketch
        .axis_constraints()
        .iter()
        .find(|c| c.line == line.id && c.axis == SpatialAxis::Z)
        .unwrap_or_else(|| panic!("expected Z-axis constraint on line {:?}", line.id));
    assert_eq!(constraint.axis, SpatialAxis::Z);
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    assert!(
        (b[0] - a[0]).abs() < 1e-6 && (b[1] - a[1]).abs() < 1e-6 && (b[2] - a[2]).abs() > 0.1,
        "expected line to remain parallel to Z axis, got ({a:?}, {b:?})"
    );
}

#[given("the user applies Z Parallel to the line and exits the command")]
fn apply_z_parallel_and_exit(world: &mut ApplicationWorld) {
    click_z_parallel_in_ribbon(world);
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel(midpoint(a, b))
        .expect("project line midpoint");
    click_pixel(world, pixel);
    press_key(world, ViewportPhysicalKey::Escape);
    z_axis_relation_remains_applied(world);
}

#[given("the viewport is in the Front view")]
fn viewport_in_front_view(world: &mut ApplicationWorld) {
    frame_front_view(world);
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    let pa = world
        .app()
        .window
        .native
        .view
        .model_pixel(a)
        .expect("project a");
    let pb = world
        .app()
        .window
        .native
        .view
        .model_pixel(b)
        .expect("project b");
    assert!(
        (pb[0] - pa[0]).abs() <= 2 && (pb[1] - pa[1]).abs() <= 2,
        "expected point-like projection in Front view (pa={pa:?}, pb={pb:?})"
    );
}

#[when("the user clicks the isolated point-like projection of the constrained line")]
fn click_point_like_projection_of_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel(midpoint(a, b))
        .expect("project constrained line");
    click_pixel(world, pixel);
}

#[then("a small red Z-axis relation glyph appears at the pointer")]
fn red_z_axis_glyph_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let st = spatial_state(world);
    assert!(
        !st.visible_axis_glyphs.is_empty(),
        "expected visible Z-axis constraint glyph"
    );
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    let mid = midpoint(a, b);
    let expected = [mid[0] + 0.55, mid[1], mid[2]];
    let overlay = world.app().owner.datum_overlay_for_test();
    let red_segs = overlay
        .axes
        .iter()
        .filter(|ax| {
            let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
            ax.color.r > 0.85 && ax.color.g < 0.35 && ax.color.b < 0.35 && dist3(m, expected) < 0.35
        })
        .count();
    assert!(
        red_segs >= 2,
        "expected red Z-axis relation glyph near {expected:?}, saw {red_segs}"
    );
}

#[then("a \"1. Constraint\" cue remains beside the point-like projection")]
fn one_constraint_cue_remains(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(
        st.pick_cue.as_deref(),
        Some("1. Constraint"),
        "expected 1. Constraint pick cue"
    );
    world.expect_text("1. Constraint");
}

#[then("the Z-axis relation glyph remains visible")]
fn z_axis_glyph_remains_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let st = spatial_state(world);
    assert!(
        !st.visible_axis_glyphs.is_empty(),
        "expected Z-axis constraint glyph to remain visible after Escape"
    );
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    let mid = midpoint(a, b);
    let expected = [mid[0] + 0.55, mid[1], mid[2]];
    let overlay = world.app().owner.datum_overlay_for_test();
    let glyph_segs = overlay
        .axes
        .iter()
        .filter(|ax| {
            let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
            ax.color.r > 0.85 && ax.color.g > 0.70 && dist3(m, expected) < 0.35
        })
        .count();
    assert!(
        glyph_segs >= 2,
        "expected Z-axis relation glyph to remain visible near {expected:?}, saw {glyph_segs}"
    );
}
