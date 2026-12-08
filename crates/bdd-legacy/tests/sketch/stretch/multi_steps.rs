// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenario 20 (two curves + connected propagation).
use super::ApplicationWorld;
use super::stretch_helpers as h;
use super::stretch_policy_steps::prior_rect_returns;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchStretchAction, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy,
    GuiSketchStretchStage,
};

#[given(
    "the viewport shows both curves, the rectangle and an empty target 50 pixels right of the diagonal lower endpoint"
)]
fn frame_two_curves(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    world.pump(Vec::new());
    h::snapshot_baseline(world);
}

#[given(
    "the user opens Stretch, turns off Optimize for Single Selection and Precise Input, and sets the geometric constraint policy to Prompt"
)]
fn open_stretch_multi_prompt(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[when("the diagonal and horizontal curves are clicked in succession")]
fn click_diag_and_horiz(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag_id, _) = h::find_diagonal(&sketch);
    let horiz_id = sketch
        .lines()
        .iter()
        .find(|l| {
            let pts = h::line_endpoints(&sketch, l.id);
            (pts[1][1] - pts[0][1]).abs() < 1e-3 && pts[0][1] > 2.5
        })
        .expect("upper horizontal curve")
        .id;
    h::click_sketch_line(world, diag_id);
    h::click_sketch_line(world, horiz_id);
}

#[then("both are selected and geometry selection remains active")]
fn both_selected_geom_active(world: &mut ApplicationWorld) {
    let st = world.state().sketch_stretch.expect("Stretch");
    assert_eq!(st.stage, GuiSketchStretchStage::Geometry);
    assert_eq!(st.selection_count, 2);
}

#[when("Base Point and the diagonal lower endpoint are chosen")]
fn base_and_diag_lower(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, base);
}

#[when("the user answers No to the geometric-constraint question")]
fn answer_no_geom_q(world: &mut ApplicationWorld) {
    h::respond_geom_remove(world, false);
}

#[when("the target 50 screen pixels to the right of the base is clicked")]
fn click_50px_right(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    let px = world.sketch_pixel_of(base);
    world.click([px[0] + 50, px[1]]);
}

#[then("geometry selection returns with both curves displaced right")]
fn both_curves_displaced_right(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let (diag_id, pts) = h::find_diagonal(&sketch);
    let before = h::STRETCH_MEM.with(|m| {
        m.borrow()
            .lines_before
            .iter()
            .find(|(id, _)| *id == diag_id)
            .expect("before diag")
            .1
    });
    assert!(
        pts[0][0] > before[0][0] + 0.05,
        "diagonal should move right"
    );
}

#[then("the rectangle right boundary moves right while its left stays visibly fixed")]
fn rect_right_moves_left_fixed(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [_, right, _, left] = h::find_rectangle_edges(&sketch);
    let left_x = h::line_endpoints(&sketch, left)[0][0];
    let right_x = h::line_endpoints(&sketch, right)[0][0];
    h::assert_close(left_x, 0.0, 0.05, "left edge fixed");
    assert!(right_x > 2.05, "right edge moved right, got {right_x}");
}

#[when("Done, Undo, Redo and Undo are invoked")]
fn done_undo_redo_undo(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
    h::invoke_undo(world);
    prior_rect_returns(world);
    h::invoke_redo(world);
    rect_right_moves_left_fixed(world);
    h::invoke_undo(world);
}

#[then("accepted and baseline states alternate")]
fn accepted_and_baseline_alternate(world: &mut ApplicationWorld) {
    prior_rect_returns(world);
}
