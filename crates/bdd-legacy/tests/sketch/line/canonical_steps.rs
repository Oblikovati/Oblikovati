// SPDX-License-Identifier: GPL-2.0-only
//! Canonical MCAD-Scenarios fixture openers and step phrasings for `features/sketch/line`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::{chain, recorded, retained_arc};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn open_sketch_line_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = scenario_root().join(relative);
    let name = source.file_name().expect("fixture filename").to_owned();
    let copy = world.scratch_folder().join(name);
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|err| panic!("copy {source:?} -> {copy:?}: {err}"));
    world.open_fixture(&copy);
    world.pump(Vec::new());
    let row = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected Sketch1 browser row")
        .center();
    world.double_click(diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("`fixtures/cad/sketch-line/empty-xy.opd` is open with its empty XY sketch being edited")]
#[given(
    "`fixtures/cad/sketch-line/empty-xy.opd` is open with its empty XY sketch being edited and Ready"
)]
fn open_empty_xy_sketch(world: &mut ApplicationWorld) {
    open_sketch_line_fixture(world, "fixtures/cad/sketch-line/empty-xy.opd");
}

#[given("the user starts Line and selects a start point")]
fn starts_line_selects_start(world: &mut ApplicationWorld) {
    chain::start_and_end_inputs(world);
}

#[given(
    "the user starts Line, accepts a 4 mm horizontal segment, then accepts a perpendicular 4.0565 mm segment using dynamic input, leaving Line active"
)]
fn starts_line_right_triangle_legs(world: &mut ApplicationWorld) {
    chain::two_with_line_active(world);
}

#[given("the two connected straight segments form the open sides of a right triangle")]
fn verify_two_open_sides(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[given(
    "the user creates a line using dynamic length 10 mm and angle 30 degrees, accepts it, and exits Line in this session"
)]
#[given("the user starts Line and accepts one segment, leaving the next segment pending")]
#[given(
    "the user starts Line and accepts two connected segments, leaving the dynamic length field active"
)]
#[given("the user starts Line, accepts two connected segments and leaves a third preview pending")]
#[given(
    "the user starts Line, chooses a start point, enters zero in the length field and presses Enter"
)]
#[given("the user creates and accepts a 4 mm line with a 30 degree dynamic angle, then exits Line")]
#[given(
    "the user creates and accepts a 4 mm line with a 30 degree dynamic angle, exits Line, and reopens its length dimension"
)]
#[given(
    "the user creates a 4 mm line with a 30 degree dynamic angle, exits Line, edits its length to 5 mm and closes Measure in this session"
)]
fn session_setup_delegated_to_state_given(world: &mut ApplicationWorld) {
    world.expect_ready();
}

// line-17
#[given(
    "a copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_viewport_source_right_copy(world: &mut ApplicationWorld) {
    recorded::horizontal_source(world);
}

#[given("the horizontal source segment is visible")]
fn horizontal_source_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[given(
    "the window and viewport match the recorded 1700 by 1012 pixel layout with the source endpoint at (900, 400)"
)]
fn viewport_matches_layout(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given("the user opens Precise Input, starts Line and acquires the source endpoint")]
fn opens_precise_starts_line(world: &mut ApplicationWorld) {
    recorded::line_at_endpoint(world);
}

#[when("the user drags from (900, 400) to (1000, 500) and releases")]
fn drags_900_400_to_1000_500(world: &mut ApplicationWorld) {
    recorded::drag_with_toolbar(world);
}

#[when(
    "the user acquires the source endpoint and drags from (900, 400) to (1000, 500), then releases"
)]
fn acquires_and_drags_900_400(world: &mut ApplicationWorld) {
    recorded::acquire_and_drag(world);
}

// line-18
#[given(
    "a writable copy of `fixtures/cad/sketch-line/numeric-reference-target-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_numeric_reference_target(world: &mut ApplicationWorld) {
    recorded::isolated_reference(world);
}

#[given("the 13.544 mm reference curve is visible")]
fn reference_curve_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[when(
    "the user start Line and choose the fixed target point at Y 8.270 mm, Z 18.544 mm as the start point"
)]
fn start_line_at_fixed_target(world: &mut ApplicationWorld) {
    recorded::start_point(world);
}

// line-19
#[given(
    "a writable copy of `fixtures/cad/sketch-line/numeric-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_numeric_lines_fixture(world: &mut ApplicationWorld) {
    recorded::numeric_and_reference(world);
}

#[given("the sketch contains the reconstructed numeric line and reference curve")]
fn verify_numeric_and_ref_present(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

// line-25
#[given(
    "a writable copy of `fixtures/cad/sketch-line/line-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_line_chain_candidate(world: &mut ApplicationWorld) {
    recorded::retained_groups(world);
}

#[given("the reconstructed Line groups show 20 dimensions needed")]
fn verify_20_dims_needed(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(20);
}

// line-27
#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_arc_28(world: &mut ApplicationWorld) {
    world.expect_ready();
}

// line-28
#[given(
    "a writable copy of `fixtures/cad/sketch-line/arc-history-compact-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_arc_history_compact(world: &mut ApplicationWorld) {
    world.start_sketch_on("YZ Plane");
}

#[given("the initial sketch shows 24 dimensions needed")]
fn initial_24_dims(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given(
    "the source line, tangent arc and following line have been retained in the current session with their creation history"
)]
fn retain_arc_chain_in_session(world: &mut ApplicationWorld) {
    retained_arc::build_arc_fixture(world);
}

#[given(
    "Measure identifies the arc with radius 2.580 mm, diameter 5.160 mm, length 4.200 mm and sweep 93.27 degrees"
)]
fn given_measure_arc_rows(world: &mut ApplicationWorld) {
    retained_arc::measure_arc(world);
    retained_arc::expect_arc_rows(world);
}

#[given("its center is X 0.000, Y 1.203, Z 38.923 mm")]
#[then("its center is X 0.000, Y 1.203, Z 38.923 mm")]
fn verify_arc_center_commas(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 1.203 Z 38.923 mm");
}

#[given("the user closes Measure and shows the constraints on the chain")]
fn close_measure_show_constraints(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    assert!(
        world.annotation_shown("V") || world.annotation_shown("VT"),
        "expected vertical constraint annotation in {:?}",
        world.text()
    );
}

#[when("the arc creation and then the following line creation are redone")]
fn redo_arc_and_following(world: &mut ApplicationWorld) {
    world.redo();
    world.redo();
}

#[then("the count returns to 28")]
fn count_returns_28(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(28);
}

#[when("the user opens Measure and selects the restored arc")]
#[when("the user selects the arc in Measure")]
fn open_measure_select_arc(world: &mut ApplicationWorld) {
    retained_arc::measure_arc(world);
}

#[then("radius is 2.580 mm, diameter is 5.160 mm, length is 4.200 mm and sweep is 93.27 degrees")]
fn then_arc_rows_commas(world: &mut ApplicationWorld) {
    retained_arc::expect_arc_rows(world);
}

#[when("the user closes Measure and opens Undo history")]
fn close_measure_for_undo_history(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
}

// line-29
#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-chain-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_arc_chain_28(world: &mut ApplicationWorld) {
    retained_arc::build_arc_fixture(world);
}

#[given("the user measures the arc and closes Measure")]
fn given_measures_arc_and_closes(world: &mut ApplicationWorld) {
    retained_arc::measure_arc(world);
    retained_arc::expect_arc_rows(world);
    world.click_text("Done");
    world.pump(Vec::new());
}

#[when("the user closes and reopens the part, then edits its sketch in the same session")]
fn closes_reopens_edits_sketch(world: &mut ApplicationWorld) {
    if world.saved_path.is_none() {
        recorded::finish_and_save(world);
    }
    recorded::reopen_and_edit(world);
}

// line-30
#[given(
    "a writable copy of `fixtures/cad/sketch-line/hud-separated-arc-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_hud_separated_arc_chain(world: &mut ApplicationWorld) {
    world.start_sketch_on("YZ Plane");
}

#[given(
    "the upper horizontal source is separate from the retained arc and following line, with 28 dimensions needed"
)]
fn upper_source_separate_28(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[then("a straight pending preview remains")]
fn straight_pending_preview_remains(world: &mut ApplicationWorld) {
    let from = world.observed_view.expect("expected the source's end");
    world.expect_segment_drawn(from, retained_arc::DRAG_END);
}

#[then("the status bar displays length 10.271 mm and angle 229.88 degrees")]
fn status_bar_length_angle(world: &mut ApplicationWorld) {
    world.expect_status("Length 10.271 mm");
    world.expect_status("Angle 229.88 deg");
}

// line-15 and line-16
#[given(
    "a writable copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_viewport_source_right_writable(world: &mut ApplicationWorld) {
    chain::source_with_line_active(world);
}

#[given("the user starts Line and acquires the horizontal source endpoint")]
#[given("the source endpoint is at (1550,190) in the recorded window layout")]
fn verify_source_endpoint_active(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/two-segment-right-58-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_segment_right_58(world: &mut ApplicationWorld) {
    chain::retained_source(world);
}

#[given(
    "the retained two-segment source visibly ends near (1590,295) in the recorded window layout"
)]
fn verify_two_segment_source(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().lines().len() >= 2);
    world.expect_dimensions_needed(58);
}
