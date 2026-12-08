// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel with YZ Plane (`sketch3d/parallel-yz-plane`).
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialLineState;
use oblikovati_model::spatial_sketch::{SpatialAxis, SpatialSketch};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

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
        .contains("YZParallel")
    {
        let center = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(center));
    }
}

#[given("the viewport is oriented so the line initially appears horizontal")]
fn orient_viewport_horizontal(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = midpoint(DIAG_START, DIAG_END);
    cam.eye = [5.5, 11.0, 6.5];
    cam.up = [-4.0, 2.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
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
    let dx = (pb[0] - pa[0]).abs();
    let dy = (pb[1] - pa[1]).abs();
    assert!(
        dx > 30 && dy <= 2,
        "expected line to initially appear horizontal (dx={dx}, dy={dy})"
    );
}

#[when("the user clicks \"YZ Parallel\" in the gallery")]
fn click_yz_parallel_in_gallery(world: &mut ApplicationWorld) {
    open_constrain_gallery_if_needed(world);
    let center = world
        .run_in_window("##application-ribbon", "YZParallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Yz),
        "expected Parallel with YZ Plane command active"
    );
}

#[then("the visible projection changes from horizontal to diagonal")]
fn visible_projection_changes_horizontal_to_diagonal(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = &sketch.lines()[0];
    assert!(
        sketch
            .axis_constraints()
            .iter()
            .any(|c| c.line == line.id && c.axis == SpatialAxis::Yz),
        "expected YZ plane parallel constraint on line {:?}",
        line.id
    );
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    assert!(
        (b[0] - a[0]).abs() < 1e-6,
        "expected line parallel to YZ plane (constant X), got ({a:?}, {b:?})"
    );
    assert!(
        dist3(midpoint(a, b), midpoint(DIAG_START, DIAG_END)) < 1e-6,
        "expected line midpoint preserved"
    );
    assert!(
        (dist3(a, b) - dist3(DIAG_START, DIAG_END)).abs() < 1e-6,
        "expected line length preserved"
    );
    let na = world
        .app()
        .window
        .native
        .view
        .model_pixel(a)
        .expect("project constrained a");
    let nb = world
        .app()
        .window
        .native
        .view
        .model_pixel(b)
        .expect("project constrained b");
    let dx = (nb[0] - na[0]).abs();
    let dy = (nb[1] - na[1]).abs();
    assert!(
        dx > 20 && dy > 15 && (dy as f64 / dx as f64) > 0.25,
        "expected visible projection to become diagonal (dx={dx}, dy={dy})"
    );
}

#[when("types \"YZ Parallel\"")]
fn type_yz_parallel(world: &mut ApplicationWorld) {
    let events: Vec<_> = "YZ Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("one command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn one_result_yz_parallel(world: &mut ApplicationWorld) {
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
            .any(|text| text.contains("3DSketch>Constrain>YZParallel")),
        "expected 3D Sketch > Constrain > YZ Parallel in {matching:?}"
    );
    assert_eq!(
        matching.len(),
        1,
        "expected exactly one 3D Sketch > Constrain result, saw {matching:?}"
    );
}
