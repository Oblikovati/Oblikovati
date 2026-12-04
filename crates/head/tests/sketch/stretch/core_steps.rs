// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 01 and 06-13.
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy, GuiSketchStretchStage,
};

const BAR: &str = "Precise Input";

#[given("constraint-removal policy is set to Prompt")]
fn geom_policy_prompt(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[given("the rectangle has a vertical right edge joined to horizontal edges")]
fn rect_has_right_edge(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    let sketch = h::current_sketch(world);
    let _ = h::find_rectangle_edges(&sketch);
}

#[when("Stretch selects the right edge and its lower-right junction as base")]
fn select_right_edge_and_base(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [_, right, _, _] = h::find_rectangle_edges(&sketch);
    let pts = h::line_endpoints(&sketch, right);
    let base = if pts[0][1] <= pts[1][1] {
        pts[0]
    } else {
        pts[1]
    };
    h::click_sketch_line(world, right);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, base);
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::ConfirmGeomRemove
    );
}

#[when("No is chosen for removing geometric constraints")]
fn choose_no_geom(world: &mut ApplicationWorld) {
    h::respond_geom_remove(world, false);
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("a point 5 mm to the right of the base is clicked")]
fn click_5mm_right_of_base(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [_, right, _, _] = h::find_rectangle_edges(&sketch);
    let pts = h::line_endpoints(&sketch, right);
    let base = if pts[0][1] <= pts[1][1] {
        pts[0]
    } else {
        pts[1]
    };
    h::click_sketch_point(world, [base[0] + 0.5, base[1]]);
}

#[then("geometry selection returns with the vertical boundary farther right")]
fn geom_returns_right_boundary_farther(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let [_, right, _, _] = h::find_rectangle_edges(&sketch);
    let after_x = h::line_endpoints(&sketch, right)[0][0];
    let before_x = h::STRETCH_MEM.with(|m| {
        m.borrow()
            .lines_before
            .iter()
            .find(|(id, _)| *id == right)
            .expect("before right")
            .1[0][0]
    });
    assert!(
        after_x > before_x + 0.4,
        "expected right edge farther right"
    );
}

#[then("the connected horizontal segment is visibly longer")]
fn connected_horiz_longer(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [bottom, _, _, _] = h::find_rectangle_edges(&sketch);
    let after_len = h::line_length(h::line_endpoints(&sketch, bottom));
    let before_len = h::STRETCH_MEM.with(|m| {
        h::line_length(
            m.borrow()
                .lines_before
                .iter()
                .find(|(id, _)| *id == bottom)
                .expect("before bottom")
                .1,
        )
    });
    assert!(
        after_len > before_len + 0.4,
        "expected horizontal edge longer"
    );
}

#[then("the accepted geometry remains")]
fn accepted_geometry_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[given("Stretch is selecting geometry with Precise Input enabled")]
fn stretch_selecting_precise(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
}

#[then("coordinate fields are not yet displayed")]
fn coord_fields_not_displayed(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_none());
}

#[when("the standalone diagonal and its lower-left endpoint as base are selected")]
fn select_diag_and_lower_left_base(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (id, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    h::click_sketch_line(world, id);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, base);
}

#[then("the endpoint prompt, triad, X and Y toolbar and reset controls appear")]
fn endpoint_prompt_and_toolbar_appear(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
    assert!(diagnostics::window_geometry(BAR).is_some());
    let text = world.window_text(BAR);
    assert!(text.contains('X') && text.contains('Y'), "{text:?}");
    assert!(text.contains("ResettoOrigin"), "{text:?}");
}

#[when("X=5 and Y=0 are entered and Escape is pressed")]
fn enter_x5_y0_escape(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.type_text("5");
    h::press_tab(world);
    world.type_text("0");
    h::press_escape(world);
}

#[then("the preview is discarded")]
fn preview_discarded(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[given(
    "the user opens Stretch, enables Precise Input, disables optimization and cancels the command"
)]
fn open_precise_no_opt_cancel(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    h::press_escape(world);
    assert!(world.state().sketch_stretch.is_none());
}

#[given("the standalone line starts at its lower location")]
fn standalone_line_lower(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
}

#[when("Stretch reopens")]
fn stretch_reopens(world: &mut ApplicationWorld) {
    h::open_stretch(world);
}

#[then("Precise Input is retained checked and optimization unchecked")]
fn precise_retained_opt_unchecked(world: &mut ApplicationWorld) {
    let p = world.run_in_window("Stretch", "PreciseInput");
    let o = world.run_in_window("Stretch", "OptimizeforSingleSelection");
    assert!(world.checked_run(p), "Precise Input should be checked");
    assert!(!world.checked_run(o), "Optimize should be unchecked");
}

#[when(
    "the same line and its lower-left endpoint at the sketch origin are selected as geometry and base"
)]
fn select_same_line_origin_base(world: &mut ApplicationWorld) {
    select_diag_and_lower_left_base(world);
}

#[when("X=5 and Y=0 are entered and Return pressed")]
fn enter_x5_y0_return(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.type_text("5");
    h::press_tab(world);
    world.type_text("0");
    h::press_return(world);
}

#[then("Stretch returns to geometry selection with the line displaced upward")]
fn stretch_returns_displaced(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[then("the accepted displacement remains")]
fn accepted_displacement_remains(world: &mut ApplicationWorld) {
    accepted_geometry_remains(world);
}

#[when("Undo and immediate Redo are invoked")]
fn undo_and_immediate_redo(world: &mut ApplicationWorld) {
    let after_points: Vec<_> = h::current_sketch(world)
        .points()
        .iter()
        .map(|p| p.position)
        .collect();
    h::invoke_undo(world);
    let undone: Vec<_> = h::current_sketch(world)
        .points()
        .iter()
        .map(|p| p.position)
        .collect();
    h::STRETCH_MEM.with(|m| {
        let mut mem = m.borrow_mut();
        mem.points_after = after_points;
        mem.undone_points = Some(undone);
    });
    h::invoke_redo(world);
}

#[then("the lower and upper positions respectively return")]
fn lower_and_upper_return(world: &mut ApplicationWorld) {
    let (before, after, undone) = h::STRETCH_MEM.with(|m| {
        let mem = m.borrow();
        (
            mem.points_before.clone(),
            mem.points_after.clone(),
            mem.undone_points
                .clone()
                .expect("expected Undo snapshot before Redo"),
        )
    });
    assert_eq!(undone, before, "Undo should restore lower location");
    let redone: Vec<_> = h::current_sketch(world)
        .points()
        .iter()
        .map(|p| p.position)
        .collect();
    assert_eq!(redone, after, "Redo should restore upper location");
    assert_ne!(before, after, "upper position should differ from lower");
}

#[given("Stretch is open with Precise Input and Optimize for Single Selection unchecked")]
fn stretch_open_both_unchecked(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
}

#[when(
    "the user drags a right-to-left crossing box around only the isolated line's right endpoint"
)]
fn drag_crossing_around_right_endpoint(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let line = sketch.lines().first().expect("line");
    let pts = h::line_endpoints(&sketch, line.id);
    let right = if pts[0][0] >= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    let px = world.sketch_pixel_of(right);
    world.drag([px[0] + 15, px[1] - 15], [px[0] - 15, px[1] + 15]);
}

#[when("the settled state is observed")]
fn settled_state_observed(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("no selected highlight appears")]
#[then("no selection highlight appears")]
fn no_selection_highlight(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .sketch_stretch
            .expect("Stretch")
            .selection_count,
        0
    );
}

#[when(
    "the user clicks empty canvas above and right of that endpoint, then clicks the opposite empty-canvas corner"
)]
fn click_empty_corners(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let line = sketch.lines().first().expect("line");
    let pts = h::line_endpoints(&sketch, line.id);
    let right = if pts[0][0] >= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    let px = world.sketch_pixel_of(right);
    world.click([px[0] + 40, px[1] - 40]);
    world.click([px[0] - 40, px[1] + 40]);
}
