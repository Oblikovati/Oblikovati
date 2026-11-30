// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel with X Axis (`sketch3d/parallel-x`).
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

fn hover_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![motion]);
    world.pump(Vec::new());
}

fn frame_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.5, 1.0, 1.5];
    cam.eye = [2.0, 6.0, 14.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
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

#[when("the user clicks Command Search")]
fn click_command_search(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        let sketch = active_spatial_sketch(world);
        world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
    }
    let (pos, size) = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ##application-ribbon geometry");
    let title_y = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Oblikovati"))
        .map(|run| run.center()[1])
        .unwrap_or(pos[1] + 14.0);
    let button = diagnostics::pointer_pixels([pos[0] + size[0] - 168.0, title_y]);
    click_pixel(world, button);
}

#[when("types \"X Parallel\"")]
fn type_x_parallel(world: &mut ApplicationWorld) {
    let events: Vec<_> = "X Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first command result appears under \"3D Sketch > Constrain > X Parallel\"")]
fn first_result_x_parallel(world: &mut ApplicationWorld) {
    let y_x = result_y(world, "3DSketch>Constrain>XParallel");
    let y_xy = result_y(world, "3DSketch>Constrain>XYParallel");
    assert!(
        y_x < y_xy,
        "expected X Parallel above XY Parallel ({y_x} < {y_xy})"
    );
}

#[then("the next command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn second_result_xy_parallel(world: &mut ApplicationWorld) {
    let y_xy = result_y(world, "3DSketch>Constrain>XYParallel");
    if world
        .frame
        .runs
        .iter()
        .any(|run| run.text.contains("3DSketch>Constrain>XParallel"))
    {
        let y_x = result_y(world, "3DSketch>Constrain>XParallel");
        let y_xz = result_y(world, "3DSketch>Constrain>XZParallel");
        assert!(
            y_x < y_xy && y_xy < y_xz,
            "expected XY Parallel between X Parallel and XZ Parallel ({y_x} < {y_xy} < {y_xz})"
        );
    } else {
        let y_y = result_y(world, "3DSketch>Constrain>YParallel");
        let y_yz = result_y(world, "3DSketch>Constrain>YZParallel");
        assert!(
            y_y < y_xy && y_xy < y_yz,
            "expected XY Parallel between Y Parallel and YZ Parallel ({y_y} < {y_xy} < {y_yz})"
        );
    }
}

#[then("the third command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn third_result_xz_parallel(world: &mut ApplicationWorld) {
    let y_xy = result_y(world, "3DSketch>Constrain>XYParallel");
    let y_xz = result_y(world, "3DSketch>Constrain>XZParallel");
    assert!(
        y_xy < y_xz,
        "expected XZ Parallel after XY Parallel ({y_xy} < {y_xz})"
    );
}

#[when("the user hovers over X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_x_parallel_in_ribbon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "XParallel")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says selected linear geometry is constrained parallel to the X axis")]
fn tooltip_describes_x_parallel(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("parallel") && run.text.contains("Xaxis")),
        "expected X axis parallel description in tooltip {:?}",
        world.frame.runs
    );
}

#[then("the tooltip lists sketch geometry and spline handles as possible inputs")]
fn tooltip_lists_inputs(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("sketchgeometry") && run.text.contains("splinehandles")),
        "expected sketch geometry and spline handles in tooltip {:?}",
        world.frame.runs
    );
}

#[given(
    "the user creates a free 3D line from (0, 0, 0) mm to (10, 20, 30) mm without geometric constraints"
)]
fn create_free_diagonal_3d_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, DIAG_START, DIAG_END);
    frame_view(world);
}

#[given("its free 3D line segment has nonzero X, Y, and Z direction components and no geometric constraints")]
fn verify_free_diagonal_3d_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1, "expected 1 3D line segment");
    assert!(
        sketch.axis_constraints().is_empty() && sketch.parallel_constraints().is_empty(),
        "expected no geometric constraints initially"
    );
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    assert!((b[0] - a[0]).abs() > 0.1, "expected nonzero X component");
    assert!((b[1] - a[1]).abs() > 0.1, "expected nonzero Y component");
    assert!((b[2] - a[2]).abs() > 0.1, "expected nonzero Z component");
}

#[when("the user clicks X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_x_parallel_in_ribbon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "XParallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::X),
        "expected Parallel with X Axis command active"
    );
}

#[then("the line changes position and apparent direction in the viewport")]
fn line_changes_position_and_direction(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    assert!(
        dist3(a, DIAG_START) > 0.1 && dist3(b, DIAG_END) > 0.1,
        "expected line endpoints to move from ({DIAG_START:?}, {DIAG_END:?}), got ({a:?}, {b:?})"
    );
    assert!(
        (b[1] - a[1]).abs() < 1e-6 && (b[2] - a[2]).abs() < 1e-6 && (b[0] - a[0]).abs() > 0.1,
        "expected line aligned with X axis, got ({a:?}, {b:?})"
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
    let new_dir = [(pb[0] - pa[0]) as f64, (pb[1] - pa[1]) as f64];
    let old_dir = [(ob[0] - oa[0]) as f64, (ob[1] - oa[1]) as f64];
    let cross = (new_dir[0] * old_dir[1] - new_dir[1] * old_dir[0]).abs();
    assert!(
        cross > 1.0,
        "expected apparent viewport direction to change (cross={cross})"
    );
}

#[then("the Parallel with X Axis command remains active for another selection")]
fn parallel_x_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::X),
        "expected Parallel with X Axis command to remain active"
    );
}

#[then("the parallel relation remains applied to the line")]
fn parallel_axis_relation_remains_applied(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = &sketch.lines()[0];
    let constraint = sketch
        .axis_constraints()
        .iter()
        .find(|c| c.line == line.id)
        .unwrap_or_else(|| panic!("expected axis-parallel constraint on line {:?}", line.id));
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    match constraint.axis {
        SpatialAxis::X => assert!(
            (b[1] - a[1]).abs() < 1e-6 && (b[2] - a[2]).abs() < 1e-6,
            "expected line to remain parallel to X axis"
        ),
        SpatialAxis::Y => assert!(
            (b[0] - a[0]).abs() < 1e-6 && (b[2] - a[2]).abs() < 1e-6,
            "expected line to remain parallel to Y axis"
        ),
        SpatialAxis::Z => assert!(
            (b[0] - a[0]).abs() < 1e-6 && (b[1] - a[1]).abs() < 1e-6,
            "expected line to remain parallel to Z axis"
        ),
        SpatialAxis::Xy => assert!(
            (b[2] - a[2]).abs() < 1e-6,
            "expected line to remain parallel to XY plane"
        ),
        SpatialAxis::Yz => assert!(
            (b[0] - a[0]).abs() < 1e-6,
            "expected line to remain parallel to YZ plane"
        ),
        SpatialAxis::Xz => assert!(
            (b[1] - a[1]).abs() < 1e-6,
            "expected line to remain parallel to XZ plane"
        ),
    }
}
