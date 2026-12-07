// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Extend (`sketch3d/extend`).
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialLineState;
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

// Coordinates in cm (10 mm = 1 cm).
const NO_BOUNDARY_START: [f64; 3] = [-5.0, 0.0, 6.0];
const NO_BOUNDARY_END: [f64; 3] = [0.0, 0.0, 6.0];
const NO_BOUNDARY_PICK: [f64; 3] = [-2.5, 0.0, 6.0];

const HORIZ_START: [f64; 3] = [-5.0, -3.0, 5.0];
const HORIZ_END: [f64; 3] = [0.0, -3.0, 5.0];
const EXTENDED_END: [f64; 3] = [2.0, -3.0, 5.0];
const BOUNDARY_START: [f64; 3] = [2.0, -5.0, 5.0];
const BOUNDARY_END: [f64; 3] = [2.0, -1.0, 5.0];
const RIGHT_END_PICK: [f64; 3] = [-0.8, -3.0, 5.0];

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

fn frame_front_view(world: &mut ApplicationWorld, target: [f64; 3]) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = target;
    cam.eye = [target[0], target[1], target[2] + 20.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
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
    world.pump(vec![motion]);
}

fn approx3(a: [f64; 3], b: [f64; 3]) -> bool {
    (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4 && (a[2] - b[2]).abs() < 1e-4
}

fn line_matches(
    endpoints: ([f64; 3], [f64; 3]),
    expected_a: [f64; 3],
    expected_b: [f64; 3],
) -> bool {
    (approx3(endpoints.0, expected_a) && approx3(endpoints.1, expected_b))
        || (approx3(endpoints.0, expected_b) && approx3(endpoints.1, expected_a))
}

fn has_segment(sketch: &SpatialSketch, a: [f64; 3], b: [f64; 3]) -> bool {
    sketch
        .lines()
        .iter()
        .filter_map(|l| sketch.line_endpoints(l))
        .any(|ep| line_matches(ep, a, b))
}

#[given("the user creates one line from (-50, 0, 60) to (0, 0, 60) mm without boundary geometry")]
fn create_no_boundary_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, NO_BOUNDARY_START, NO_BOUNDARY_END);
    frame_front_view(world, NO_BOUNDARY_PICK);
}

#[given(
    "the user creates a line from (-50, -30, 50) to (0, -30, 50) mm and a separate boundary from (20, -50, 50) to (20, -10, 50) mm"
)]
fn create_extend_to_boundary_lines(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, HORIZ_START, HORIZ_END);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, BOUNDARY_START, BOUNDARY_END);
    frame_front_view(world, [-1.5, -3.0, 5.0]);
}

#[given("the vertical segment crosses the horizontal segment's projected extension")]
fn vertical_crosses_projected_extension(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    assert!(has_segment(&sketch, HORIZ_START, HORIZ_END));
    assert!(has_segment(&sketch, BOUNDARY_START, BOUNDARY_END));
}

#[when("the user clicks Extend in the 3D Sketch ribbon's Modify panel")]
fn click_extend_in_modify_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Extend")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when("the user hovers over Extend in the 3D Sketch ribbon's Modify panel")]
fn hover_extend_in_modify_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Extend")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the status prompt reads \"Select curve to extend\"")]
#[then("the status prompt still reads \"Select curve to extend\"")]
fn status_prompt_extend(world: &mut ApplicationWorld) {
    let state = spatial_state(world);
    assert!(state.extend_active, "expected Extend command to be active");
    assert_eq!(
        state.status_prompt.as_deref(),
        Some("Select curve to extend")
    );
    world.expect_text("Select curve to extend");
}

#[when("the user clicks a displayed straight curve")]
fn click_displayed_straight_curve(world: &mut ApplicationWorld) {
    let pixel = project_model_pixel(world, NO_BOUNDARY_PICK);
    click_pixel(world, pixel);
}

#[then("the curve is highlighted green beneath the pointer")]
fn curve_highlighted_green(world: &mut ApplicationWorld) {
    let overlay = world.app().owner.datum_overlay_for_test();
    let has_green = overlay.axes.iter().any(|axis| {
        axis.color.g > 0.75
            && axis.color.r < 0.35
            && axis.color.b < 0.55
            && line_matches(
                (axis.endpoints[0], axis.endpoints[1]),
                NO_BOUNDARY_START,
                NO_BOUNDARY_END,
            )
    });
    assert!(
        has_green,
        "expected straight curve highlighted green beneath the pointer"
    );
}

#[then("no extension is visibly confirmed")]
#[then("the straight curve remains unchanged")]
fn straight_curve_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    assert!(has_segment(&sketch, NO_BOUNDARY_START, NO_BOUNDARY_END));
}

#[then("the curve pick cue clears")]
fn curve_pick_cue_clears(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).pick_cue.is_none(),
        "expected curve pick cue to clear after clicking empty viewport space"
    );
}

#[then(
    "the tooltip says a curve extends to the nearest intersecting curve or selected boundary geometry"
)]
fn tooltip_says_nearest_boundary(world: &mut ApplicationWorld) {
    world.expect_text("nearest intersecting curve or selected boundary geometry");
}

#[then("the tooltip says pausing over a curve previews the extension and clicking applies it")]
fn tooltip_says_preview_and_apply(world: &mut ApplicationWorld) {
    world.expect_text("Pausing over a curve previews the extension and clicking applies it.");
}

#[then(
    "the tooltip says the operation creates a coincident constraint between the extended endpoint and boundary curve"
)]
fn tooltip_says_coincident_constraint(world: &mut ApplicationWorld) {
    world.expect_text("coincident constraint between the extended endpoint and boundary curve");
}

#[when("the user clicks the horizontal segment near its right endpoint")]
#[when("the user clicks the same curve pick location again")]
fn click_horizontal_near_right_end(world: &mut ApplicationWorld) {
    let pixel = project_model_pixel(world, RIGHT_END_PICK);
    click_pixel(world, pixel);
}

#[when("the user clicks the horizontal segment near its right endpoint twice")]
fn click_horizontal_near_right_end_twice(world: &mut ApplicationWorld) {
    let pixel = project_model_pixel(world, RIGHT_END_PICK);
    click_pixel(world, pixel);
    click_pixel(world, pixel);
}

#[then("the horizontal segment extends to meet the vertical boundary")]
#[then("the extended horizontal segment remains joined to the vertical boundary")]
#[then("the accepted extension remains unchanged")]
fn horizontal_extended_to_boundary(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    assert!(
        has_segment(&sketch, HORIZ_START, EXTENDED_END),
        "expected extended horizontal segment (-50,-30,50)-(20,-30,50) mm"
    );
    assert!(
        has_segment(&sketch, BOUNDARY_START, BOUNDARY_END),
        "expected vertical boundary segment to remain"
    );
}

#[then("Extend remains active for another selection")]
fn extend_remains_active(world: &mut ApplicationWorld) {
    let state = spatial_state(world);
    assert!(
        state.extend_active,
        "expected Extend to remain active after accepting extension"
    );
    assert_eq!(
        state.status_prompt.as_deref(),
        Some("Select curve to extend")
    );
}

#[then("Extend ends and the status returns to Ready")]
fn extend_ends_status_ready(world: &mut ApplicationWorld) {
    let state = spatial_state(world);
    assert!(
        !state.extend_active,
        "expected Extend command to have ended"
    );
    assert!(
        state.status_prompt.is_none(),
        "expected no active status prompt after Escape"
    );
    world.expect_text("Ready");
}

#[then("the extension is undone")]
#[then("the horizontal segment returns to its original endpoint")]
fn extension_undone_original_endpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        has_segment(&sketch, HORIZ_START, HORIZ_END),
        "expected horizontal segment restored to (-50,-30,50)-(0,-30,50) mm"
    );
    assert!(
        !has_segment(&sketch, HORIZ_START, EXTENDED_END),
        "extended horizontal segment should be undone"
    );
}

#[then("the vertical boundary remains visible")]
fn vertical_boundary_remains_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        has_segment(&sketch, BOUNDARY_START, BOUNDARY_END),
        "expected vertical boundary (20,-50,50)-(20,-10,50) mm to remain visible"
    );
}
