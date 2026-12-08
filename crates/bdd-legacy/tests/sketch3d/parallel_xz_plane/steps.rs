// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel with XZ Plane (`sketch3d/parallel-xz-plane`).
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

fn press_escape(world: &mut ApplicationWorld) {
    let modifiers = ViewportModifiers::default();
    let key = ViewportPhysicalKey::Escape;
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

fn open_constrain_gallery_if_needed(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    if !world
        .window_text("##application-ribbon")
        .contains("XZParallel")
    {
        let center = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(center));
    }
}

#[when("the user clicks \"XZ Parallel\" in the gallery")]
fn click_xz_parallel_in_gallery(world: &mut ApplicationWorld) {
    open_constrain_gallery_if_needed(world);
    let center = world
        .run_in_window("##application-ribbon", "XZParallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Xz),
        "expected Parallel with XZ Plane command active"
    );
}

#[then("a translucent green plane highlight appears")]
fn translucent_green_plane_highlight_appears(world: &mut ApplicationWorld) {
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.planes.iter().any(|p| p.fill.g > 0.7
            && p.fill.r < 0.3
            && p.fill.b < 0.5
            && p.fill.a > 0.1
            && p.fill.a < 0.8),
        "expected translucent green plane highlight in viewport overlay, saw {:?}",
        overlay.planes
    );
}

#[then("the command asks to select a line, arc, or spline again")]
fn command_asks_select_line_arc_or_spline_again(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(
        st.status_prompt.as_deref(),
        Some("Select line, arc or spline"),
        "expected repeated plane-parallel status prompt"
    );
    world.expect_text("Select line, arc or spline");
}

#[then("XZ Parallel remains active for another selection")]
fn xz_parallel_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Xz),
        "expected Parallel with XZ Plane command to remain active"
    );
}

#[then("the line's visible projection remains unchanged")]
fn line_visible_projection_remains_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = &sketch.lines()[0];
    assert!(
        sketch
            .axis_constraints()
            .iter()
            .any(|c| c.line == line.id && c.axis == SpatialAxis::Xz),
        "expected XZ plane parallel constraint on line {:?}",
        line.id
    );
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    assert!(
        (b[1] - a[1]).abs() < 1e-6,
        "expected line parallel to XZ plane (constant Y), got ({a:?}, {b:?})"
    );
    assert!(
        dist3(midpoint(a, b), midpoint(DIAG_START, DIAG_END)) < 1e-6,
        "expected line midpoint preserved"
    );
    assert!(
        (dist3(a, b) - dist3(DIAG_START, DIAG_END)).abs() < 1e-6,
        "expected line length preserved"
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
    let span = (pb[0] - pa[0]).abs() + (pb[1] - pa[1]).abs();
    assert!(
        span > 20,
        "expected constrained line to remain visibly projected (span={span})"
    );
}

#[when("types \"XZ Parallel\"")]
fn type_xz_parallel(world: &mut ApplicationWorld) {
    let events: Vec<_> = "XZ Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("one command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn one_result_xz_parallel(world: &mut ApplicationWorld) {
    let matching: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("3DSketch>Constrain>"))
        .map(|run| run.text.as_str())
        .collect();
    assert!(
        matching
            .iter()
            .any(|text| text.contains("3DSketch>Constrain>XZParallel")),
        "expected 3D Sketch > Constrain > XZ Parallel in {matching:?}"
    );
    assert_eq!(
        matching.len(),
        1,
        "expected exactly one 3D Sketch > Constrain result, saw {matching:?}"
    );
}

#[given("the user applies XZ Parallel to the line and exits the command")]
fn apply_xz_parallel_and_exit(world: &mut ApplicationWorld) {
    click_xz_parallel_in_gallery(world);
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
    press_escape(world);
    line_is_constrained_parallel_xz(world);
}

#[given("the line is constrained parallel with the XZ plane")]
fn line_is_constrained_parallel_xz(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = &sketch.lines()[0];
    assert!(
        sketch
            .axis_constraints()
            .iter()
            .any(|c| c.line == line.id && c.axis == SpatialAxis::Xz),
        "expected XZ plane parallel constraint on line {:?}",
        line.id
    );
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    assert!(
        (b[1] - a[1]).abs() < 1e-6,
        "expected line parallel to XZ plane (constant Y), got ({a:?}, {b:?})"
    );
}

#[when("the user clicks the constrained line")]
fn click_constrained_line(world: &mut ApplicationWorld) {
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
        .expect("project constrained line midpoint");
    click_pixel(world, pixel);
}

#[then("a constraint glyph appears beside the line")]
fn constraint_glyph_appears_beside_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let st = spatial_state(world);
    assert!(
        !st.visible_axis_glyphs.is_empty(),
        "expected visible XZ-plane constraint glyph"
    );
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    let mid = midpoint(a, b);
    let expected = [mid[0], mid[1] + 0.35, mid[2]];
    let overlay = world.app().owner.datum_overlay_for_test();
    let glyph_segs = overlay
        .axes
        .iter()
        .filter(|ax| {
            let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
            dist3(m, expected) < 0.35
        })
        .count();
    assert!(
        glyph_segs >= 2,
        "expected constraint glyph beside line near {expected:?}, saw {glyph_segs}"
    );
}

#[then("a \"1. Constraint\" cue remains beside the line")]
fn one_constraint_cue_remains_beside_line(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(
        st.pick_cue.as_deref(),
        Some("1. Constraint"),
        "expected 1. Constraint pick cue"
    );
    world.expect_text("1. Constraint");
}
