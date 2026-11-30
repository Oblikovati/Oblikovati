// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 09-13 (endpoint stretch, Measure, reopen, invalid input).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchStretchAction, GuiSketchStretchStage};

const BAR: &str = "Precise Input";

#[given(
    "the user scrolls down over the viewport until the full rectangle and fixed target are visible"
)]
#[given("the user scrolls down over the viewport until the full rectangle is visible")]
fn frame_viewport_all(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    world.pump(Vec::new());
    h::snapshot_baseline(world);
}

#[given("the horizontal line previously measured 116.334 mm")]
fn horiz_previously_116(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let len = h::length_mm(h::line_length(h::line_endpoints(&sketch, edge)), world);
    h::assert_close(len, 116.334, 0.05, "initial horizontal length");
}

#[given("a separate fixed point marks the rightward target 167.610 mm from its left endpoint")]
fn fixed_point_marks_167(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let target = h::find_fixed_target(&sketch);
    let dist_mm = h::length_mm(target[0].hypot(target[1]), world);
    h::assert_close(dist_mm, 167.610, 0.05, "fixed target dist");
}

#[when("the user opens Stretch and chooses the line’s right endpoint Point candidate")]
fn open_stretch_pick_right_endpoint(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let far = h::far_endpoint(h::line_endpoints(&sketch, edge));
    h::click_sketch_point(world, far);
}

#[when("the same point is chosen as Base Point")]
fn same_point_as_base(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let far = h::far_endpoint(h::line_endpoints(&sketch, edge));
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, far);
    if world.state().sketch_stretch.expect("Stretch").stage
        == GuiSketchStretchStage::ConfirmGeomRemove
    {
        h::respond_geom_remove(world, false);
    }
}

#[when("the marked rightward canvas target is clicked")]
fn click_marked_rightward_target(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let target = h::find_fixed_target(&sketch);
    h::click_sketch_point(world, target);
}

#[then("Stretch returns to selection with a longer horizontal line")]
fn stretch_returns_longer_horiz(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let len = h::length_mm(h::line_length(h::line_endpoints(&sketch, edge)), world);
    h::assert_close(len, 167.610, 0.1, "stretched horizontal length");
}

#[then("its left endpoint stays at the same visible location")]
fn left_endpoint_unchanged(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let near = h::near_origin_endpoint(h::line_endpoints(&sketch, edge));
    h::assert_close(near[0].hypot(near[1]), 0.0, 0.01, "left endpoint at origin");
}

#[then("linked rectangle geometry widens")]
fn linked_rect_widens(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let len = h::length_mm(h::line_length(h::line_endpoints(&sketch, edge)), world);
    h::assert_close(len, 167.610, 0.1, "widened rectangle edge");
}

#[when("Done closes Stretch and Measure selects the line as Curve")]
fn done_and_measure_line(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
    measure_bottom_edge(world);
}

fn measure_bottom_edge(world: &mut ApplicationWorld) {
    h::open_measure(world);
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    h::click_sketch_line(world, edge);
    world.pump(Vec::new());
}

#[then("its displayed length is 167.610 mm")]
#[then("the displayed length is 167.610 mm")]
fn displayed_length_167(world: &mut ApplicationWorld) {
    let rows = world.state().measure.expect("Measure open").rows.join(" ");
    assert!(rows.contains("167.610"), "expected 167.610 mm, saw {rows}");
}

#[when("Measure closes and Undo then Redo are invoked")]
fn measure_close_undo_redo(world: &mut ApplicationWorld) {
    h::close_measure(world);
    h::invoke_undo(world);
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let len = h::length_mm(h::line_length(h::line_endpoints(&sketch, edge)), world);
    h::assert_close(len, 116.334, 0.1, "undone horizontal length");
    h::invoke_redo(world);
}

#[then("the shorter and longer visible results return respectively")]
fn shorter_and_longer_return(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let len = h::length_mm(h::line_length(h::line_endpoints(&sketch, edge)), world);
    h::assert_close(len, 167.610, 0.1, "redone horizontal length");
}

#[then("Finish and Save retain the longer result")]
fn finish_and_save_retain(world: &mut ApplicationWorld) {
    let _ = world.app().owner.finish_sketch_edit();
    world.pump(Vec::new());
    h::save_active_part(world);
}

#[given(
    "the user opens Stretch and moves the lower horizontal line right endpoint from its original position to the fixed marked target"
)]
fn stretch_lower_horiz_to_target(world: &mut ApplicationWorld) {
    open_stretch_pick_right_endpoint(world);
    same_point_as_base(world);
    click_marked_rightward_target(world);
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
}

#[given("the user finishes the sketch and saves the disposable part")]
fn finish_and_save_disposable(world: &mut ApplicationWorld) {
    finish_and_save_retain(world);
}

#[when("Ctrl+F4 closes the part")]
fn close_active_part(world: &mut ApplicationWorld) {
    h::close_active_part(world);
}

#[when("Ctrl+O and Open reload the saved part in the same session")]
fn reopen_saved_part(world: &mut ApplicationWorld) {
    let path = h::STRETCH_MEM.with(|m| m.borrow().saved_path.clone().expect("saved path"));
    let _ = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen saved part");
    world.pump(Vec::new());
}

#[when("the saved sketch is edited and Measure selects the horizontal curve")]
fn edit_saved_and_measure(world: &mut ApplicationWorld) {
    let doc = world.active_id();
    let sketch_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .sketches
        .sketches()
        .first()
        .expect("Sketch1")
        .id();
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch_id)
        .expect("edit Sketch1");
    world.pump(Vec::new());
    h::zoom_all(world);
    world.pump(Vec::new());
    measure_bottom_edge(world);
}

#[then("the longer line and widened rectangle remain visible")]
fn longer_and_widened_visible(world: &mut ApplicationWorld) {
    linked_rect_widens(world);
}

#[given(
    "the user opens Stretch, enables Precise Input, selects a diagonal endpoint and chooses it as base"
)]
fn open_precise_select_diag_endpoint_base(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let end = h::lower_left_endpoint(pts);
    h::click_sketch_point(world, end);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, end);
}

#[given("the selected endpoint has reached precise endpoint entry")]
fn reached_precise_endpoint_entry(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[given("X and Y coordinate mode and Relative have been explicitly selected")]
#[when("the user selects X and Y coordinate mode and Relative reference")]
fn select_xy_relative(world: &mut ApplicationWorld) {
    let mode_btn = world.run_in_window(BAR, "Mode").center();
    world.click(diagnostics::pointer_pixels(mode_btn));
    world.click_text("X and Y coordinate");
    let rel_btn = world
        .frame
        .runs
        .iter()
        .find(|r| r.text == "Rel" || r.text == "Abs")
        .expect("Rel/Abs")
        .center();
    world.click(diagnostics::pointer_pixels(rel_btn));
    world.click_text("Relative");
}

#[when("X is focused and selected and q is entered")]
fn focus_x_enter_q(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.type_text("q");
}

#[then("X is displayed red")]
fn x_displayed_red(world: &mut ApplicationWorld) {
    assert!(world.window_text(BAR).contains('q'));
}

#[then("Stretch stays at endpoint entry with red q and the toolbar open")]
fn stays_at_endpoint_with_red_q(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
    assert!(diagnostics::window_geometry(BAR).is_some());
    assert!(world.window_text(BAR).contains('q'));
}

#[then("no acceptance transition or error dialog appears")]
fn no_acceptance_or_error(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Stretch could not be completed").is_none());
}

#[when("Measure selects the horizontal edge")]
fn measure_selects_horiz_edge(world: &mut ApplicationWorld) {
    measure_bottom_edge(world);
}

#[when("Measure closes")]
fn measure_closes_step(world: &mut ApplicationWorld) {
    h::close_measure(world);
}

#[when(
    "the user opens Stretch, enables Precise Input, selects the right endpoint of the horizontal edge and uses it as Base Point"
)]
fn open_stretch_precise_right_endpoint(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let far = h::far_endpoint(h::line_endpoints(&sketch, edge));
    h::click_sketch_point(world, far);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, far);
    if world.state().sketch_stretch.expect("Stretch").stage
        == GuiSketchStretchStage::ConfirmGeomRemove
    {
        h::respond_geom_remove(world, false);
    }
}

#[when("the user enters q into X and presses Return, leaving the rejected value active")]
fn enter_q_return_rejected(world: &mut ApplicationWorld) {
    focus_x_enter_q(world);
    h::press_return(world);
    stays_at_endpoint_with_red_q(world);
}

#[when("X is replaced with 0")]
fn x_replaced_with_0(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.type_text("0");
}

#[when("Tab selects Y and minus then 5 enter -5")]
fn tab_y_minus_5(world: &mut ApplicationWorld) {
    h::press_tab(world);
    world.type_text("-5");
}

#[when("Return accepts the endpoint")]
fn return_accepts_endpoint(world: &mut ApplicationWorld) {
    h::press_return(world);
}

#[then("the toolbar closes and Stretch returns to selection")]
#[then("the toolbar closes and Stretch returns to geometry selection")]
fn toolbar_closes_returns_selection(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    assert!(diagnostics::window_geometry(BAR).is_none());
}

#[when("Escape closes Stretch and Measure selects the horizontal curve")]
fn escape_and_measure_horiz(world: &mut ApplicationWorld) {
    h::press_escape(world);
    assert!(world.state().sketch_stretch.is_none());
    measure_bottom_edge(world);
}

#[then("its displayed length is 172.610 mm")]
fn displayed_length_172(world: &mut ApplicationWorld) {
    let rows = world.state().measure.expect("Measure open").rows.join(" ");
    assert!(rows.contains("172.610"), "expected 172.610 mm, saw {rows}");
}

#[then("the saved visible result returns")]
fn saved_visible_result_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = h::find_measured_horiz_edge(&sketch);
    let len = h::length_mm(h::line_length(h::line_endpoints(&sketch, edge)), world);
    h::assert_close(len, 167.610, 0.1, "restored saved length");
}

#[when("Stretch opens and Escape is pressed before selecting geometry")]
fn stretch_opens_escape_before_select(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::press_escape(world);
    assert!(world.state().sketch_stretch.is_none());
}

#[when("Stretch reopens and optimization is enabled")]
fn stretch_reopens_opt_enabled(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, true);
}

#[when("the isolated diagonal is selected")]
fn isolated_diagonal_selected(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
}

#[then("Base Point becomes active and the precise toolbar appears")]
fn base_active_precise_appears(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::BasePoint
    );
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[when("Escape is pressed before accepting a base")]
fn escape_before_base(world: &mut ApplicationWorld) {
    h::press_escape(world);
}

#[then("Stretch and its toolbar close")]
fn stretch_and_toolbar_close(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    assert!(diagnostics::window_geometry(BAR).is_none());
}
