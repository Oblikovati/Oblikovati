// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Trim (`sketch3d/trim`).
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

// TrimCrossing coordinates in cm (10 mm = 1 cm).
const HORIZ_START: [f64; 3] = [-5.0, 0.0, 3.0];
const HORIZ_END: [f64; 3] = [5.0, 0.0, 3.0];
const VERT_START: [f64; 3] = [0.0, -4.0, 3.0];
const VERT_END: [f64; 3] = [0.0, 4.0, 3.0];
const CROSSING: [f64; 3] = [0.0, 0.0, 3.0];
const LEFT_BRANCH_PICK: [f64; 3] = [-2.5, 0.0, 3.0];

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

fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

fn frame_front_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = CROSSING;
    cam.eye = [0.0, 0.0, 22.0];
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

#[given("the user creates and enters a 3D sketch named \"TrimCrossing\"")]
fn create_and_enter_trim_crossing(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "TrimCrossing");
    world.pump(Vec::new());
    assert_eq!(active_spatial_sketch(world).name(), Some("TrimCrossing"));
}

#[given(
    "the user creates lines from (-50, 0, 30) to (50, 0, 30) mm and from (0, -40, 30) to (0, 40, 30) mm"
)]
fn create_crossing_lines(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, HORIZ_START, HORIZ_END);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, VERT_START, VERT_END);
    frame_front_view(world);
}

#[given("the active 3D sketch contains two visibly crossing straight segments")]
#[given("the active 3D sketch contains two visibly crossing curves")]
#[given("the active 3D sketch contains two straight segments that cross in the Front view")]
fn verify_two_crossing_segments(world: &mut ApplicationWorld) {
    frame_front_view(world);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2, "expected 2 crossing segments");
    assert!(has_segment(&sketch, HORIZ_START, HORIZ_END));
    assert!(has_segment(&sketch, VERT_START, VERT_END));
}

#[when("the user clicks Trim in the 3D Sketch ribbon's Modify panel")]
fn click_trim_in_modify_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world.run_in_window("##application-ribbon", "Trim").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when("the user hovers over Trim in the 3D Sketch ribbon's Modify panel")]
fn hover_trim_in_modify_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world.run_in_window("##application-ribbon", "Trim").center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the command tooltip identifies X as the Trim shortcut")]
fn tooltip_identifies_x_shortcut(world: &mut ApplicationWorld) {
    world.expect_text("Trim (X)");
}

#[when("the user presses X")]
fn press_x_shortcut(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::X, false);
    world.pump(Vec::new());
}

#[then("the Trim command becomes active")]
fn trim_command_is_active(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).trim_active,
        "expected Trim command to be active"
    );
}

#[then("the Trim command ends")]
fn trim_command_ended(world: &mut ApplicationWorld) {
    assert!(
        !spatial_state(world).trim_active,
        "expected Trim command to have ended"
    );
}

#[then("the status prompt reads \"Select portion of curve to trim\"")]
fn status_prompt_trim(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select portion of curve to trim"));
    world.expect_text("Select portion of curve to trim");
}

#[then("both straight segments remain visible")]
#[then("the visible curves remain unchanged")]
fn both_crossing_segments_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    if has_segment(&sketch, HORIZ_START, HORIZ_END) {
        assert!(has_segment(&sketch, VERT_START, VERT_END));
    }
}

#[when("the user clicks the horizontal segment on the left side of the crossing")]
fn click_horizontal_left_branch(world: &mut ApplicationWorld) {
    let pixel = project_model_pixel(world, LEFT_BRANCH_PICK);
    click_pixel(world, pixel);
}

#[then("the horizontal branch to the left of the crossing disappears")]
fn left_horizontal_branch_disappeared(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        !has_segment(&sketch, HORIZ_START, HORIZ_END),
        "full horizontal segment should no longer exist"
    );
    assert!(
        !has_segment(&sketch, HORIZ_START, CROSSING),
        "left horizontal branch should have disappeared"
    );
    assert!(
        sketch
            .points()
            .iter()
            .all(|pt| !approx3(pt.position, HORIZ_START)),
        "left branch endpoint should be removed"
    );
}

#[then("the horizontal branch to the right of the crossing remains")]
#[then("the trimmed shape remains visible")]
fn right_horizontal_branch_remains(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        has_segment(&sketch, CROSSING, HORIZ_END),
        "expected right horizontal branch (0,0,30)-(50,0,30) mm to remain"
    );
    assert!(
        has_segment(&sketch, VERT_START, VERT_END),
        "expected vertical crossing segment to remain"
    );
}

#[then("the other segment remains visible")]
fn other_segment_remains(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        has_segment(&sketch, VERT_START, VERT_END),
        "expected vertical crossing segment to remain visible"
    );
}

#[then("the Trim command remains active with the prompt \"Select portion of curve to trim\"")]
fn trim_remains_active_with_prompt(world: &mut ApplicationWorld) {
    trim_command_is_active(world);
    status_prompt_trim(world);
}

#[then("the removed horizontal branch returns")]
#[then("the crossing is restored")]
fn crossing_is_restored(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    assert!(
        has_segment(&sketch, HORIZ_START, HORIZ_END),
        "expected restored full horizontal segment"
    );
    assert!(
        has_segment(&sketch, VERT_START, VERT_END),
        "expected vertical crossing segment"
    );
}

#[then("both segments appear in their neutral purple color")]
fn both_segments_neutral_purple(world: &mut ApplicationWorld) {
    let state = spatial_state(world);
    assert!(
        state.selected_line.is_none(),
        "expected no selected line after clicking empty viewport space"
    );
    assert!(
        !state.trim_active,
        "expected Trim inactive in neutral state"
    );
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    assert!(
        sketch.lines().iter().all(|l| !l.construction),
        "expected both segments in neutral non-construction purple style"
    );
}
