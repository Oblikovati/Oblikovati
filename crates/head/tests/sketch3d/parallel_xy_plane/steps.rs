// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel with XY Plane (`sketch3d/parallel-xy-plane`).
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

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
}

fn frame_inclined_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.5, 1.0, 1.5];
    cam.eye = [8.5, 7.0, 9.5];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

#[given("the line is framed in an inclined view")]
fn frame_line_in_inclined_view(world: &mut ApplicationWorld) {
    frame_inclined_view(world);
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
    let span = (pb[0] - pa[0]).abs() + (pb[1] - pa[1]).abs();
    assert!(
        span > 20,
        "expected visible inclined projection span > 20px, got {span}"
    );
}

#[when("the user clicks \"XY Parallel\" in the gallery")]
fn click_xy_parallel_in_gallery(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "XYParallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Xy),
        "expected Parallel with XY Plane command active"
    );
}

#[then("the status prompt reads \"Select line, arc or spline\"")]
fn status_prompt_select_line_arc_or_spline(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(
        st.status_prompt.as_deref(),
        Some("Select line, arc or spline"),
        "expected XY Parallel status prompt"
    );
    world.expect_text("Select line, arc or spline");
}

#[then("the visible projection of the segment changes")]
fn visible_projection_changes(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = &sketch.lines()[0];
    assert!(
        sketch
            .axis_constraints()
            .iter()
            .any(|c| c.line == line.id && c.axis == SpatialAxis::Xy),
        "expected XY plane parallel constraint on line {:?}",
        line.id
    );
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    assert!(
        dist3(a, DIAG_START) > 0.1 && dist3(b, DIAG_END) > 0.1,
        "expected line endpoints to move from ({DIAG_START:?}, {DIAG_END:?}), got ({a:?}, {b:?})"
    );
    assert!(
        (b[2] - a[2]).abs() < 1e-6,
        "expected line parallel to XY plane (constant Z), got ({a:?}, {b:?})"
    );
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
    let na = world
        .app()
        .window
        .native
        .view
        .model_pixel(a)
        .expect("project new a");
    let nb = world
        .app()
        .window
        .native
        .view
        .model_pixel(b)
        .expect("project new b");
    let shift =
        (na[0] - oa[0]).abs() + (na[1] - oa[1]).abs() + (nb[0] - ob[0]).abs() + (nb[1] - ob[1]).abs();
    assert!(
        shift > 10,
        "expected visible projected segment endpoints to shift > 10px, got {shift}"
    );
}

#[when("types \"XY Parallel\"")]
fn type_xy_parallel(world: &mut ApplicationWorld) {
    let events: Vec<_> = "XY Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("one command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn one_result_xy_parallel(world: &mut ApplicationWorld) {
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
            .any(|text| text.contains("3DSketch>Constrain>XYParallel")),
        "expected 3D Sketch > Constrain > XY Parallel in {matching:?}"
    );
    assert_eq!(
        matching.len(),
        1,
        "expected exactly one 3D Sketch > Constrain result, saw {matching:?}"
    );
}
