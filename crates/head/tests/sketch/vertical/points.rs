// SPDX-License-Identifier: GPL-2.0-only
//! Point-pair Vertical alignment, Measure verification, and Undo/Redo scenarios (04–06).
use super::horizontal_fixtures::{open_fixture_with_sketch, sketch_pixel, synthetic_click};
use super::vertical_fixtures::{expect_vertical_first_prompt, invoke_vertical};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchEntityId};

fn point_ids(world: &mut ApplicationWorld) -> [SketchEntityId; 2] {
    let geometry = world.edited_geometry();
    let points = geometry.points();
    assert!(
        points.len() >= 2,
        "expected at least two points P and Q in measured-points.opd"
    );
    [points[points.len() - 2].id, points[points.len() - 1].id]
}

fn point_position(world: &mut ApplicationWorld, id: SketchEntityId) -> [f64; 2] {
    world.edited_geometry().point(id).unwrap().position
}

fn click_point(world: &mut ApplicationWorld, id: SketchEntityId) {
    let pos = point_position(world, id);
    let pixel = sketch_pixel(world, pos);
    synthetic_click(world, pixel);
}

fn open_measure_and_pick_pair(world: &mut ApplicationWorld) {
    world.click_text("Inspect");
    world.click_text("Measure");
    let [p, q] = point_ids(world);
    click_point(world, p);
    click_point(world, q);
}

fn close_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        let done = world.run_in_window("Measure", "Done").center();
        synthetic_click(world, diagnostics::pointer_pixels(done));
    }
}

fn expect_committed_distance(world: &ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("Minimumdistance9.507mm") || text.contains("Minimumdistance9.508mm"),
        "expected committed vertical distance ~9.507 mm in Measure {text:?}"
    );
}

fn expect_baseline_distance(world: &ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("Minimumdistance12.366mm") || text.contains("Minimumdistance12.367mm"),
        "expected baseline distance ~12.366 mm in Measure {text:?}"
    );
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_measured_points(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/measured-points.opd");
}

#[given(
    "separate points P and Q have the recorded baseline positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[given(
    "separate points P and Q are at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_vertical_baseline_p_q(world: &mut ApplicationWorld) {
    let [p, q] = point_ids(world);
    let p_pos = point_position(world, p);
    let q_pos = point_position(world, q);
    assert!((p_pos[0] - (-2.6793)).abs() < 1e-4 && (p_pos[1] - (-3.8544)).abs() < 1e-4);
    assert!((q_pos[0] - (-3.4701)).abs() < 1e-4 && (q_pos[1] - (-4.8052)).abs() < 1e-4);
}

// vertical-04
#[given("the user applies Vertical to P followed by Q in this session")]
#[when("the user applies Vertical to P followed by Q and leave the command")]
fn apply_vertical_p_q_and_leave(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let [p, q] = point_ids(world);
    click_point(world, p);
    click_point(world, q);
    world.escape();
    world.pump(Vec::new());
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Vertical { .. }))
    );
}

#[when("the user undoes and measure the pair")]
fn undo_and_measure_pair(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[when("the user closes Measure and redo the constraint and measure again")]
fn closes_measure_redo_and_measure(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[then("their displayed distance is 9.507 millimeters")]
#[then("the displayed distance is 9.507 millimeters")]
#[then("their displayed distance is 9.507 mm")]
fn distance_vertical_committed_mm(world: &mut ApplicationWorld) {
    expect_committed_distance(world);
}

#[then("both displayed global Y coordinates are -34.701 millimeters")]
fn both_y_committed(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -34.701 Z -38.544 mm");
    world.expect_measure("Position X 0.000 Y -34.701 Z -48.052 mm");
}

// vertical-05
#[when("the user measures the pair")]
#[when("the user measures both points again")]
fn measures_pair(world: &mut ApplicationWorld) {
    open_measure_and_pick_pair(world);
}

#[then("P is X 0.000, Y -34.701, Z -38.544 millimeters")]
fn p_vertical_committed_position(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -34.701 Z -38.544 mm");
}

// vertical-06
#[when("the user invokes Vertical and select only the first point")]
fn invokes_vertical_first_point(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let [p, _] = point_ids(world);
    click_point(world, p);
}

#[then("the command prompts for the second point")]
fn prompts_for_second_point_vertical(world: &mut ApplicationWorld) {
    world.expect_status("Vertical: Select second point");
}

#[then("no point-pair constraint is committed")]
fn no_point_pair_committed(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().geometric_constraints().count(), 0);
    verify_vertical_baseline_p_q(world);
}

#[when("the user invokes Vertical and select the first and second points")]
fn invokes_vertical_both_points(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let [p, q] = point_ids(world);
    click_point(world, p);
    click_point(world, q);
}

#[then("the command resets to the first-selection prompt")]
fn resets_to_first_selection_prompt(world: &mut ApplicationWorld) {
    if world.state().active_sketch_constraint == Some(oblikovati_gui::GuiSketchConstraint::Equal) {
        super::equal_fixtures::expect_equal_first_prompt(world);
    } else {
        expect_vertical_first_prompt(world);
    }
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[when("the user exits the command and measure both points")]
fn exits_command_and_measure_both(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[then("P is (0.000, -34.701, -38.544) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_vertical_committed(world: &mut ApplicationWorld) {
    both_y_committed(world);
}

#[when("the user closes Measure and undo the relation")]
fn closes_measure_and_undo(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[then("the baseline positions are restored and their displayed distance is 12.366 mm")]
fn baseline_positions_and_distance_restored(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -26.793 Z -38.544 mm");
    world.expect_measure("Position X 0.000 Y -34.701 Z -48.052 mm");
    expect_baseline_distance(world);
}

#[when("the user closes Measure, redo the relation and measure both points")]
fn closes_measure_redo_and_measure_both(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[then("the committed positions are restored and their displayed distance is 9.507 mm")]
fn committed_positions_and_distance_restored(world: &mut ApplicationWorld) {
    both_y_committed(world);
    expect_committed_distance(world);
}
