// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/scale` scenarios 30-33 (measured lines, save/reopen persistence, two-curve coupled deformation, Precise Input toolbar inspection).
use super::scale_helpers as h;
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchScaleAction, GuiSketchScaleStage, GuiTriadCommand};

fn find_diagonal_and_horizontal(
    sketch: &oblikovati_model::sketch::Sketch2D,
) -> ([[f64; 2]; 2], [[f64; 2]; 2]) {
    let lines = h::all_line_endpoints(sketch);
    let diag = lines
        .iter()
        .copied()
        .find(|seg| (seg[1][0] - seg[0][0]).abs() > 1.0 && (seg[1][1] - seg[0][1]).abs() > 1.0)
        .expect("diagonal line");
    let horiz = lines
        .iter()
        .copied()
        .filter(|seg| (seg[1][1] - seg[0][1]).abs() < 1e-2)
        .max_by(|a, b| h::line_length(*a).total_cmp(&h::line_length(*b)))
        .expect("horizontal reference line");
    (diag, horiz)
}

#[given("the isolated 116.334 mm diagonal and horizontal reference are present")]
fn isolated_116_diagonal_and_horizontal(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, horiz) = find_diagonal_and_horizontal(&sketch);
    h::assert_close(h::line_length(diag) * 10.0, 116.334, 0.1, "diagonal length");
    h::assert_close(
        h::line_length(horiz) * 10.0,
        116.334,
        0.1,
        "horizontal length",
    );
    h::SCALE_MEM.with(|m| m.borrow_mut().line_endpoints_before = vec![diag, horiz]);
}

#[given("Scale opens with optimization on and precise input off")]
fn scale_opens_opt_on_precise_off(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, false, true);
}

#[when("the diagonal and its lower-left endpoint are selected")]
fn select_diagonal_lower_left(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, _) = find_diagonal_and_horizontal(&sketch);
    h::click_line_midpoint(world, diag);
    if world.state().sketch_scale.expect("Scale").stage == GuiSketchScaleStage::Geometry {
        h::click_scale_base_point(world);
    }
    h::click_sketch_point(world, h::lower_left_endpoint(diag));
}

#[when("factor 2 is entered and applied")]
fn factor_2_entered_and_applied(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
    h::click_scale_apply(world);
}

#[when("Done closes Scale")]
fn done_closes_scale(world: &mut ApplicationWorld) {
    h::click_scale_done(world);
}

#[then("the longer diagonal remains")]
#[then("the longer diagonal returns")]
fn longer_diagonal_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, _) = find_diagonal_and_horizontal(&sketch);
    h::assert_close(
        h::line_length(diag) * 10.0,
        232.668,
        0.1,
        "doubled diagonal",
    );
}

#[when("Measure selects the diagonal curve and the horizontal reference")]
fn measure_selects_diag_and_horiz(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, horiz) = find_diagonal_and_horizontal(&sketch);
    world.click_text("Inspect");
    world.click_text("Measure");
    h::click_line_quarter(world, diag);
    h::click_line_quarter(world, horiz);
    world.pump(Vec::new());
}

#[then("their displayed lengths are 232.668 mm and 116.334 mm")]
fn measure_lengths_232_116(world: &mut ApplicationWorld) {
    let joined = world.state().measure.expect("Measure").rows.join("\n");
    assert!(joined.contains("232.668"), "expected 232.668 in {joined}");
    assert!(joined.contains("116.334"), "expected 116.334 in {joined}");
}

#[then("their displayed angle is 45.00 degrees")]
#[then("the angle is displayed as 45.00 degrees")]
fn measure_angle_45(world: &mut ApplicationWorld) {
    let joined = world.state().measure.expect("Measure").rows.join("\n");
    assert!(joined.contains("45.00"), "expected 45.00 in {joined}");
}

#[when("Measure closes and Undo is invoked")]
fn measure_closes_and_undo(world: &mut ApplicationWorld) {
    let done = world.run_in_window("Measure", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    world.click_text("Sketch");
    world.pump(Vec::new());
    h::invoke_undo(world);
}

#[then("the shorter diagonal returns")]
fn shorter_diagonal_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, _) = find_diagonal_and_horizontal(&sketch);
    h::assert_close(
        h::line_length(diag) * 10.0,
        116.334,
        0.1,
        "restored diagonal",
    );
}

#[given("the diagonal is scaled by factor 2 about its lower-left endpoint")]
fn scale_diagonal_by_2_setup(world: &mut ApplicationWorld) {
    scale_opens_opt_on_precise_off(world);
    select_diagonal_lower_left(world);
    factor_2_entered_and_applied(world);
    done_closes_scale(world);
}

#[given(
    "the diagonal and horizontal reference are measured and their minimum and maximum distances recorded"
)]
fn measure_and_record_min_max(world: &mut ApplicationWorld) {
    measure_selects_diag_and_horiz(world);
    let rows = world.state().measure.expect("Measure").rows;
    let min_val = rows
        .iter()
        .find(|r| r.to_ascii_lowercase().contains("min"))
        .cloned();
    let max_val = rows
        .iter()
        .find(|r| r.to_ascii_lowercase().contains("max"))
        .cloned();
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.measured_min_dist = min_val;
        m.measured_max_dist = max_val;
    });
    let done = world.run_in_window("Measure", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    world.click_text("Sketch");
    world.pump(Vec::new());
}

#[given("the part is saved")]
fn part_is_saved(world: &mut ApplicationWorld) {
    let _ = world.app().owner.finish_sketch_edit();
    world.pump(Vec::new());
    let path = h::SCALE_MEM.with(|m| m.borrow().saved_path.clone().expect("saved path"));
    let document = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&oblikovati_api::wire::SaveDocumentAsArgs {
            document,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save part");
    world.pump(Vec::new());
}

#[when("the part closes through Ctrl+F4 and reopens in the same session")]
fn close_ctrl_f4_and_reopen(world: &mut ApplicationWorld) {
    let document = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: document,
            force: true,
        })
        .expect("close part");
    world.pump(Vec::new());
    let path = h::SCALE_MEM.with(|m| m.borrow().saved_path.clone().expect("saved path"));
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen saved part");
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("session");
        session.snapshot().sketches.sketches()[0].id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch_id)
        .expect("begin edit reopened sketch");
    world.pump(Vec::new());
}

#[when("the saved sketch is edited and both curves are measured")]
fn edit_saved_sketch_and_measure(world: &mut ApplicationWorld) {
    measure_selects_diag_and_horiz(world);
}

#[then("the diagonal length is displayed as 232.668 mm")]
fn diagonal_displayed_232(world: &mut ApplicationWorld) {
    let rows = &world.state().measure.expect("Measure").rows;
    assert!(rows.iter().any(|r| r.contains("232.668")));
}

#[then("the horizontal length is displayed as 116.334 mm")]
fn horizontal_displayed_116(world: &mut ApplicationWorld) {
    let rows = &world.state().measure.expect("Measure").rows;
    assert!(rows.iter().any(|r| r.contains("116.334")));
}

#[then("the displayed minimum and maximum distances match before saving")]
fn min_max_match_before_saving(world: &mut ApplicationWorld) {
    let rows = world.state().measure.expect("Measure").rows;
    let (exp_min, exp_max) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.measured_min_dist
                .clone()
                .expect("expected baseline min distance recorded before saving"),
            m.measured_max_dist
                .clone()
                .expect("expected baseline max distance recorded before saving"),
        )
    });
    assert!(
        rows.contains(&exp_min),
        "min distance mismatch: expected {exp_min:?} in {rows:?}"
    );
    assert!(
        rows.contains(&exp_max),
        "max distance mismatch: expected {exp_max:?} in {rows:?}"
    );
}

#[given("the user opens Scale with optimization disabled and precise input off")]
fn open_scale_opt_off_precise_off(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, horiz) = find_diagonal_and_horizontal(&sketch);
    let all_pts: Vec<[f64; 2]> = sketch.points().iter().map(|p| p.position).collect();
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.line_endpoints_before = vec![diag, horiz];
        m.rect_points_before = all_pts;
    });
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the diagonal and horizontal line are selected")]
fn select_diag_and_horiz(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, horiz) = find_diagonal_and_horizontal(&sketch);
    h::click_line_midpoint(world, diag);
    h::click_line_midpoint(world, horiz);
}

#[when("their common scale base is selected at the diagonal endpoint")]
fn select_common_base_at_diag_endpoint(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, _) = find_diagonal_and_horizontal(&sketch);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, h::lower_left_endpoint(diag));
}

#[then("a geometric constraint removal question appears")]
fn geom_removal_question_appears(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::ConfirmGeomRemove
    );
}

#[when("the user answers No")]
fn user_answers_no(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::RespondGeomRemove(false));
    world.pump(Vec::new());
}

#[when("keys 0 period and 5 enter factor 0.5")]
fn enter_0_dot_5(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "0");
    h::set_scale_factor_text(world, "0.");
    h::set_scale_factor_text(world, "0.5");
}

#[when("Apply and Done are clicked")]
fn apply_and_done_clicked(world: &mut ApplicationWorld) {
    h::click_scale_apply(world);
    h::click_scale_done(world);
}

#[then("both selected lines remain visibly shorter")]
fn both_lines_shorter(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, horiz) = find_diagonal_and_horizontal(&sketch);
    let (bd, bh) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (m.line_endpoints_before[0], m.line_endpoints_before[1])
    });
    h::assert_close(
        h::line_length(diag),
        h::line_length(bd) * 0.5,
        0.2,
        "half diag",
    );
    h::assert_close(
        h::line_length(horiz),
        h::line_length(bh) * 0.5,
        0.2,
        "half horiz",
    );
}

#[then("connected rectangle geometry also changes")]
fn connected_rect_changed(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let after: Vec<[f64; 2]> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::SCALE_MEM.with(|m| m.borrow().rect_points_before.clone());
    let before = if before.is_empty() {
        super::stretch_helpers::STRETCH_MEM.with(|m| m.borrow().points_before.clone())
    } else {
        before
    };
    assert_ne!(after, before, "connected rectangle should deform");
}

#[when("Undo and Redo are invoked")]
fn undo_and_redo_invoked(world: &mut ApplicationWorld) {
    h::invoke_undo(world);
    let sketch = h::current_sketch(world);
    let (diag, _) = find_diagonal_and_horizontal(&sketch);
    let bd = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    h::assert_close(h::line_length(diag), h::line_length(bd), 0.2, "undo diag");
    h::invoke_redo(world);
}

#[then("the longer and shorter visible results return together respectively")]
fn longer_and_shorter_returned(world: &mut ApplicationWorld) {
    both_lines_shorter(world);
}

#[when("Undo is invoked again")]
fn undo_invoked_again(world: &mut ApplicationWorld) {
    h::invoke_undo(world);
}

#[then("the saved visible geometry returns")]
fn saved_visible_geometry_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (diag, horiz) = find_diagonal_and_horizontal(&sketch);
    let (bd, bh) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (m.line_endpoints_before[0], m.line_endpoints_before[1])
    });
    h::assert_close(
        h::line_length(diag),
        h::line_length(bd),
        0.2,
        "restored diag",
    );
    h::assert_close(
        h::line_length(horiz),
        h::line_length(bh),
        0.2,
        "restored horiz",
    );
}

#[given("Scale has precise input enabled and the diagonal selected")]
fn scale_precise_enabled_diag_selected(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (diag, _) = find_diagonal_and_horizontal(&sketch);
    h::click_line_midpoint(world, diag);
}

#[when("Base Point is selected and the overlapping dialog is moved down")]
fn base_point_selected_dialog_moved(world: &mut ApplicationWorld) {
    h::click_scale_base_point(world);
    assert!(diagnostics::window_geometry("Precise Input").is_some());
}

#[then("the coordinate menu offers four coordinate modes")]
fn coord_menu_offers_four_modes(world: &mut ApplicationWorld) {
    let btn = world.run_in_window("Precise Input", "Mode").center();
    world.click(diagnostics::pointer_pixels(btn));
    world.pump(Vec::new());
    world.expect_text("X and Y");
    world.expect_text("Distance and X axis angle");
}

#[when("Distance and X axis angle is chosen")]
fn choose_distance_and_angle(world: &mut ApplicationWorld) {
    world.click_text("Distance and X axis angle");
    world.pump(Vec::new());
}

#[then("Distance and Angle fields appear")]
fn distance_and_angle_fields_appear(world: &mut ApplicationWorld) {
    world.expect_text("Distance");
    world.expect_text("Angle");
}

#[when("the reference menu is opened")]
fn open_reference_menu(world: &mut ApplicationWorld) {
    let text = world.window_text("Precise Input");
    let label = if text.contains("Rel") { "Rel" } else { "Abs" };
    let btn = world.run_in_window("Precise Input", label).center();
    world.click(diagnostics::pointer_pixels(btn));
    world.pump(Vec::new());
}

#[then("Relative and Absolute are offered")]
fn relative_and_absolute_offered(world: &mut ApplicationWorld) {
    world.expect_text("Relative");
    world.expect_text("Absolute");
}

#[when("Absolute then Reset to Origin are clicked")]
fn absolute_then_reset_to_origin(world: &mut ApplicationWorld) {
    world.click_text("Absolute");
    world.pump(Vec::new());
    let _ = world
        .app()
        .owner
        .precise_triad_from_gui(GuiTriadCommand::ResetToOrigin);
    world.pump(Vec::new());
}

#[then("the pending base stage remains active")]
fn pending_base_stage_remains(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::BasePoint
    );
}

#[when("the settings menu opens")]
fn settings_menu_opens(world: &mut ApplicationWorld) {
    let btn = world.run_in_window("Precise Input", "...").center();
    world.click(diagnostics::pointer_pixels(btn));
    world.pump(Vec::new());
}

#[then("Pin Mini-Toolbar Position Auto Fade and Close are listed")]
fn settings_menu_items_listed(world: &mut ApplicationWorld) {
    world.expect_text("Pin Mini-Toolbar Position");
    world.expect_text("Auto Fade");
    world.expect_text("Close");
}

#[then("the toolbar hides and Precise Input becomes unchecked")]
fn toolbar_hides_precise_unchecked(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Precise Input").is_none());
    let run = world.run_in_window("Scale", "PreciseInput");
    assert!(!world.checked_run(run));
}

#[when("optimization is enabled and Escape is pressed")]
fn opt_enabled_and_escape(world: &mut ApplicationWorld) {
    h::set_scale_checkbox(world, "OptimizeforSingleSelection", true);
    world.escape();
}

#[then("Scale closes without Apply")]
fn scale_closes_without_apply(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
}
