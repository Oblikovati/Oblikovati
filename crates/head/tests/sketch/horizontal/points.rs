// SPDX-License-Identifier: GPL-2.0-only
//! Point-pair Horizontal alignment, Measure verification, and Undo/Redo scenarios (03–06).
use super::horizontal_fixtures::{
    invoke_horizontal, open_fixture_with_sketch, sketch_pixel, synthetic_click,
};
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

#[given(
    "a copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_points(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/measured-points.opd");
}

// horizontal-03
#[given("the user invokes Horizontal and selects point P")]
fn given_horizontal_select_p(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let [p, _] = point_ids(world);
    click_point(world, p);
}

#[given("Horizontal is active and a first point has been selected")]
fn verify_horizontal_first_point(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Horizontal)
    );
    assert_eq!(world.state().sketch_selection.entities.len(), 1);
}

#[when("the user press Escape before selecting a second point")]
fn escape_before_second_point(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("Ready returns without a visible new point-pair relation")]
fn ready_without_point_pair(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().geometric_constraints().count(), 0);
    world.expect_no_annotation("H");
    world.expect_no_annotation("V");
}

// horizontal-04
#[given("the user applies Horizontal to P then Q in this session")]
fn given_apply_horizontal_p_q(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let [p, q] = point_ids(world);
    click_point(world, p);
    click_point(world, q);
    world.escape();
    world.pump(Vec::new());
}

#[given("the Horizontal constraint on P and Q is committed")]
fn verify_horizontal_p_q_committed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Horizontal { .. }))
    );
}

#[when("the user undo and measure P and Q")]
fn undo_and_measure_p_q(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[then("their displayed distance is 12.366 millimeters")]
fn distance_baseline_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("Minimumdistance12.366mm") || text.contains("Minimumdistance12.367mm"),
        "expected baseline distance ~12.366 mm in Measure {text:?}"
    );
}

#[when("the user close Measure and redo the constraint and measure again")]
fn close_redo_measure(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[then("their displayed distance is 7.908 millimeters")]
#[then("the displayed distance is 7.908 millimeters")]
fn distance_committed_mm(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 7.908 mm");
}

#[then("both displayed global Z coordinates are -48.052 millimeters")]
fn both_z_committed(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -26.793 Z -48.052 mm");
    world.expect_measure("Position X 0.000 Y -34.701 Z -48.052 mm");
}

// horizontal-05
#[given("P and Q have their baseline global positions")]
#[given(
    "separate points P and Q at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_baseline_p_q(world: &mut ApplicationWorld) {
    let [p, q] = point_ids(world);
    let p_pos = point_position(world, p);
    let q_pos = point_position(world, q);
    assert!((p_pos[0] - (-2.6793)).abs() < 1e-4 && (p_pos[1] - (-3.8544)).abs() < 1e-4);
    assert!((q_pos[0] - (-3.4701)).abs() < 1e-4 && (q_pos[1] - (-4.8052)).abs() < 1e-4);
}

#[when("the user apply Horizontal to P followed by Q and leave the command")]
fn apply_horizontal_p_q_and_leave(world: &mut ApplicationWorld) {
    given_apply_horizontal_p_q(world);
}

#[when("the user measure the pair")]
fn measure_pair(world: &mut ApplicationWorld) {
    open_measure_and_pick_pair(world);
}

#[then("P is X 0.000, Y -26.793, Z -48.052 millimeters")]
fn p_committed_position(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -26.793 Z -48.052 mm");
}

#[then("Q is X 0.000, Y -34.701, Z -48.052 millimeters")]
fn q_committed_position(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -34.701 Z -48.052 mm");
}

// horizontal-06
#[when("the user invoke Horizontal and select only the first point")]
fn invoke_horizontal_first_point(world: &mut ApplicationWorld) {
    given_horizontal_select_p(world);
}

#[then("the command prompts for a second point")]
#[then("it requests a second point")]
fn prompts_for_second_point(world: &mut ApplicationWorld) {
    world.expect_status("Horizontal: Select second point");
}

#[then("no point-pair constraint is committed and neither point moves")]
fn no_constraint_and_neither_moves(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().geometric_constraints().count(), 0);
    verify_baseline_p_q(world);
}

#[when("the user invoke Horizontal and select the first and second points")]
fn invoke_horizontal_both_points(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let [p, q] = point_ids(world);
    click_point(world, p);
    click_point(world, q);
}

#[then("P and Q appear in the same screen column in the RIGHT view")]
fn p_and_q_aligned_in_right_view(world: &mut ApplicationWorld) {
    let [p, q] = point_ids(world);
    let p_pos = point_position(world, p);
    let q_pos = point_position(world, q);
    assert!(
        (p_pos[1] - q_pos[1]).abs() < 1e-6,
        "expected equal sketch-Y (global Z) after Horizontal: p={p_pos:?}, q={q_pos:?}"
    );
}

#[then("the command resets to first selection")]
fn command_resets_to_first(world: &mut ApplicationWorld) {
    world.expect_status("Horizontal: Select a line or two points");
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[when("the user exit Horizontal and measure the pair")]
fn exit_horizontal_and_measure(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_measure_and_pick_pair(world);
}

#[then("P is (0.000, -26.793, -48.052) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_committed_positions(world: &mut ApplicationWorld) {
    p_committed_position(world);
    q_committed_position(world);
}

#[when("the user close Measure and press Ctrl+Z once")]
fn close_measure_and_ctrl_z(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[when("the user open Measure and select P and Q")]
#[when("the user open Measure and select P and Q again")]
fn open_measure_select_p_q(world: &mut ApplicationWorld) {
    open_measure_and_pick_pair(world);
}

#[then("their displayed global positions match the baseline and their distance is 12.366 mm")]
fn baseline_measure_matches(world: &mut ApplicationWorld) {
    world.expect_measure("Position X 0.000 Y -26.793 Z -38.544 mm");
    world.expect_measure("Position X 0.000 Y -34.701 Z -48.052 mm");
    distance_baseline_mm(world);
}

#[when("the user close Measure and press Ctrl+Y once")]
fn close_measure_and_ctrl_y(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
}

#[then("their displayed global positions match the committed state and their distance is 7.908 mm")]
fn committed_measure_matches(world: &mut ApplicationWorld) {
    p_committed_position(world);
    q_committed_position(world);
    world.expect_measure("Minimum distance 7.908 mm");
}
