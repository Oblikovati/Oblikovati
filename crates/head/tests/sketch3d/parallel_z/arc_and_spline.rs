// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch Parallel with Z Axis arc rejection and spline handle scenarios.
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

const ARC_START: [f64; 3] = [-1.5, 0.0, 0.0];
const ARC_END: [f64; 3] = [1.5, 0.0, 0.0];
const ARC_THROUGH: [f64; 3] = [0.0, 1.8, 0.0];

const SPLINE_P0: [f64; 3] = [0.0, 0.0, 0.0];
const SPLINE_P1: [f64; 3] = [1.8, 1.6, 0.4];
const SPLINE_P2: [f64; 3] = [3.6, 0.2, 1.2];

fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

fn right_click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

fn frame_oblique(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [1.0, 0.8, 0.5];
    cam.eye = [2.5, 5.5, 13.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

fn project(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

fn arc_mid_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let sketch = active_spatial_sketch(world);
    let arc = &sketch.arcs()[0];
    let (center, start, _) = sketch.arc_points(arc).expect("arc points");
    arc.point_at_fraction(center, start, 0.5)
}

fn active_handle_tip(world: &mut ApplicationWorld) -> ([f64; 3], [f64; 3]) {
    let overlay = world.app().owner.datum_overlay_for_test();
    overlay
        .axes
        .iter()
        .find(|ax| ax.color.r < 0.25 && ax.color.g > 0.75 && ax.color.b > 0.65)
        .map(|ax| (ax.endpoints[0], ax.endpoints[1]))
        .expect("expected active teal spline endpoint handle in overlay")
}

#[given("the user creates and edits a 3D sketch containing a separately visible arc")]
fn create_3d_sketch_with_arc(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_oblique(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    for pt in [ARC_START, ARC_END, ARC_THROUGH] {
        let px = project(world, pt);
        click_pixel(world, px);
    }
    while spatial_state(world).arc_mode.is_some() {
        press_key(world, ViewportPhysicalKey::Escape);
    }
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1, "expected 1 spatial arc");
}

#[given("the user starts Z Parallel and the prompt reads \"Select line\"")]
fn start_z_parallel_prompt_select_line(world: &mut ApplicationWorld) {
    click_z_parallel_in_ribbon(world);
    assert_eq!(
        spatial_state(world).status_prompt.as_deref(),
        Some("Select line")
    );
}

#[when("the user clicks the body of the arc")]
fn click_body_of_arc(world: &mut ApplicationWorld) {
    let mid = arc_mid_point(world);
    world.observed_counts = mid.iter().map(|v| v.to_bits() as usize).collect();
    let px = project(world, mid);
    click_pixel(world, px);
}

#[then("the arc remains visibly unchanged")]
fn arc_remains_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    assert!(
        sketch.axis_constraints().is_empty(),
        "expected no axis constraints on arc"
    );
    let mid = arc_mid_point(world);
    let after: Vec<usize> = mid.iter().map(|v| v.to_bits() as usize).collect();
    assert_eq!(
        after, world.observed_counts,
        "expected arc midpoint unchanged after Z Parallel click"
    );
}

#[then("the prompt still reads \"Select line\"")]
#[then("the prompt still reads \"Select line\" for another operand")]
fn prompt_still_reads_select_line(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.parallel_active && st.parallel_axis == Some(SpatialAxis::Z));
    assert_eq!(st.status_prompt.as_deref(), Some("Select line"));
}

#[then("no new constraint glyph appears on the arc")]
fn no_new_constraint_glyph_on_arc(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.visible_axis_glyphs.is_empty());
    assert!(st.visible_parallel_glyphs.is_empty());
}

#[when("the user presses Escape and clicks the same arc body")]
fn escape_and_click_arc_body(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
    let mid = arc_mid_point(world);
    let px = project(world, mid);
    click_pixel(world, px);
}

#[then("the arc can be selected in the ready state")]
fn arc_selected_in_ready_state(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.parallel_active, "expected ready state after Escape");
    assert!(st.selected_arc.is_some(), "expected spatial arc selected");
}

#[given("the user creates and edits a 3D sketch containing a three-point interpolation spline")]
fn create_3d_sketch_with_three_point_spline(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_oblique(world);
    let doc = active_doc(world);
    world.app().owner.add_spatial_control_vertex_spline_for_test(
        doc,
        &[SPLINE_P0, SPLINE_P1, SPLINE_P2],
        false,
    );
    world.pump(Vec::new());
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.splines().len(), 1, "expected 1 spatial spline");
}

#[given("the user right-clicks an endpoint and chooses Activate Handle")]
fn right_click_endpoint_activate_handle(world: &mut ApplicationWorld) {
    let px = project(world, SPLINE_P0);
    right_click_pixel(world, px);
    let center = world.run("ActivateHandle").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[given("the endpoint handle is visible and separately pickable")]
fn endpoint_handle_visible_and_pickable(world: &mut ApplicationWorld) {
    let (ep, tip) = active_handle_tip(world);
    assert!(
        dist3(ep, SPLINE_P0) < 1e-6 && dist3(ep, tip) > 0.5,
        "expected visible endpoint handle from {SPLINE_P0:?}, got ({ep:?}, {tip:?})"
    );
    let pe = project(world, ep);
    let pt = project(world, tip);
    assert!(
        (pt[0] - pe[0]).abs() + (pt[1] - pe[1]).abs() > 10,
        "expected separately pickable handle span in viewport"
    );
}

#[when("the user starts Z Parallel and clicks the endpoint handle")]
fn start_z_parallel_and_click_handle(world: &mut ApplicationWorld) {
    let (ep, tip) = active_handle_tip(world);
    click_z_parallel_in_ribbon(world);
    let mid = midpoint(ep, tip);
    let px = project(world, mid);
    click_pixel(world, px);
}

#[then("the spline changes shape and the handle changes direction")]
fn spline_changes_shape_and_handle_direction(world: &mut ApplicationWorld) {
    let (ep, tip) = active_handle_tip(world);
    assert!(
        (tip[0] - ep[0]).abs() < 1e-6
            && (tip[1] - ep[1]).abs() < 1e-6
            && (tip[2] - ep[2]).abs() > 0.5,
        "expected handle aligned with Z axis, got ({ep:?}, {tip:?})"
    );
    let sketch = active_spatial_sketch(world);
    let positions = sketch
        .spline_control_positions(&sketch.splines()[0])
        .expect("spline control positions");
    assert!(
        dist3(positions[1], SPLINE_P1) > 0.2,
        "expected spline interior vertex to move from {SPLINE_P1:?}, got {:?}",
        positions[1]
    );
}

#[when("the user presses Escape and shows all constraints")]
fn escape_and_show_all_constraints(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
}

#[then("a Z-axis constraint glyph is visible beside the spline handle")]
fn z_axis_glyph_visible_beside_handle(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.visible_axis_glyphs.is_empty(),
        "expected visible Z-axis constraint glyph on spline handle"
    );
    let (ep, tip) = active_handle_tip(world);
    let mid = midpoint(ep, tip);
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
        "expected Z-axis constraint glyph beside spline handle near {expected:?}, saw {glyph_segs}"
    );
}
