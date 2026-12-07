// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel with Y Axis (`sketch3d/parallel-y`).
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

#[when("types \"Y Parallel\"")]
fn type_y_parallel(world: &mut ApplicationWorld) {
    let events: Vec<_> = "Y Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first command result appears under \"3D Sketch > Constrain > Y Parallel\"")]
fn first_result_y_parallel(world: &mut ApplicationWorld) {
    let y_y = result_y(world, "3DSketch>Constrain>YParallel");
    let y_xy = result_y(world, "3DSketch>Constrain>XYParallel");
    assert!(
        y_y < y_xy,
        "expected Y Parallel above XY Parallel ({y_y} < {y_xy})"
    );
}

#[then("the third command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn third_result_yz_parallel(world: &mut ApplicationWorld) {
    let prev = if world
        .frame
        .runs
        .iter()
        .any(|run| run.text.contains("3DSketch>Constrain>XYParallel"))
    {
        "3DSketch>Constrain>XYParallel"
    } else {
        "3DSketch>Constrain>XZParallel"
    };
    let y_prev = result_y(world, prev);
    let y_yz = result_y(world, "3DSketch>Constrain>YZParallel");
    assert!(
        y_prev < y_yz,
        "expected YZ Parallel after {prev} ({y_prev} < {y_yz})"
    );
}

#[when("the user hovers over Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_y_parallel_in_ribbon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "YParallel")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Y axis")]
fn tooltip_describes_y_parallel(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("parallel") && run.text.contains("Yaxis")),
        "expected Y axis parallel description in tooltip {:?}",
        world.frame.runs
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Y reference")]
fn verify_free_3d_line_not_parallel_to_y(world: &mut ApplicationWorld) {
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
        (b[0] - a[0]).abs() > 0.1 || (b[2] - a[2]).abs() > 0.1,
        "expected line not parallel to Y axis, got ({a:?}, {b:?})"
    );
}

#[when("the user clicks Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_y_parallel_in_ribbon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "YParallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Y),
        "expected Parallel with Y Axis command active"
    );
}

#[then("the line appears vertical in the captured view after changing position")]
fn line_appears_vertical_after_moving(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("line endpoints");
    assert!(
        dist3(a, DIAG_START) > 0.1 && dist3(b, DIAG_END) > 0.1,
        "expected line endpoints to move from ({DIAG_START:?}, {DIAG_END:?}), got ({a:?}, {b:?})"
    );
    assert!(
        (b[0] - a[0]).abs() < 1e-6 && (b[2] - a[2]).abs() < 1e-6 && (b[1] - a[1]).abs() > 0.1,
        "expected line aligned with Y axis, got ({a:?}, {b:?})"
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
    let dx = (pb[0] - pa[0]).abs();
    let dy = (pb[1] - pa[1]).abs();
    assert!(
        dx <= 2 && dy > 10,
        "expected vertical projection in Front view (dx={dx}, dy={dy}, pa={pa:?}, pb={pb:?})"
    );
}

#[then("the Parallel with Y Axis command remains active for another selection")]
fn parallel_y_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.parallel_active && st.parallel_axis == Some(SpatialAxis::Y),
        "expected Parallel with Y Axis command to remain active"
    );
}
