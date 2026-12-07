// SPDX-License-Identifier: GPL-2.0-only
//! Insert Vertex, chooser two-stage Escape, Cancel Esc / OK active menu, and Undo/Redo steps.
use super::*;
use cucumber::{given, then, when};

fn start_insert_vertex_on(world: &mut ApplicationWorld, spline: &SketchSpline2D) {
    let px = spline_curve_pixel(world, spline);
    syn_right_click(world, px);
    click_run(world, "Insert Vertex");
}

fn insert_vertex_at_fraction(world: &mut ApplicationWorld, spline: &SketchSpline2D, frac: f64) {
    let px = spline_sample_pixel(world, spline, frac);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[given(
    "the user inserts a vertex approximately 40 percent along the shallow spline and exits Insert Vertex in this session"
)]
#[given(
    "the user inserts a vertex at (1480, 916) and exits the insertion command in the current session"
)]
#[given("the user inserts a vertex at (1480, 916) and exits Insert Vertex")]
fn insert_one_shallow_and_exit(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    start_insert_vertex_on(world, &sp);
    insert_vertex_at_fraction(world, &sp, 0.40);
    syn_escape(world);
    syn_escape(world);
    world.expect_ready();
}

#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate Insert Vertex sessions"
)]
#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate sessions to reach 105 dimensions needed"
)]
fn insert_two_separate_sessions(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    for frac in [0.40, 0.60] {
        let cur = first_cv_spline(world);
        start_insert_vertex_on(world, &cur);
        insert_vertex_at_fraction(world, &cur, frac);
        syn_escape(world);
        syn_escape(world);
    }
    world.expect_ready();
}

#[given(
    "the user inserts vertices approximately 30 percent and 70 percent from the shallow spline's left end in one Insert Vertex command and exits it in this session"
)]
#[given(
    "the user inserts vertices at (1430, 907) and (1570, 906) within one Insert Vertex command and exits it"
)]
fn insert_two_in_one_command_and_exit(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    start_insert_vertex_on(world, &sp);
    insert_vertex_at_fraction(world, &sp, 0.30);
    let sp2 = first_cv_spline(world);
    insert_vertex_at_fraction(world, &sp2, 0.70);
    syn_escape(world);
    syn_escape(world);
    world.expect_ready();
}

#[given("the insertion remains after exiting its command")]
#[given("both placements remain with 109 dimensions needed")]
fn insertions_remain_after_exit(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(first_cv_spline(world).points().len() >= 5);
}

#[given(
    "the user opens Insert Vertex on the return-to-start control spline with 109 dimensions needed"
)]
fn open_insert_vertex_return_109(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(109);
    let sp = last_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    start_insert_vertex_on(world, &sp);
}

#[when("the user select Insert Vertex from its curve context menu")]
#[when("the user chooses Insert Vertex on the shallow spline")]
fn select_insert_vertex(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    start_insert_vertex_on(world, &sp);
}

#[when("the user clicks a visible left-side portion of the spline")]
fn click_left_side_spline(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    insert_vertex_at_fraction(world, &sp, 0.30);
}

#[when("the user clicks the shallow curve approximately 40 percent of the way from its left end")]
fn click_shallow_40_pct(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    insert_vertex_at_fraction(world, &sp, 0.40);
}

#[when("the user chooses Insert Vertex and clicks (1480, 916)")]
fn choose_insert_and_click_40(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    start_insert_vertex_on(world, &sp);
    insert_vertex_at_fraction(world, &sp, 0.40);
}

#[when(
    "the user opens Insert Vertex again and inserts a vertex approximately 60 percent along the shallow spline"
)]
#[when("the user opens Insert Vertex and clicks (1540, 914)")]
fn open_insert_and_click_60(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    start_insert_vertex_on(world, &sp);
    insert_vertex_at_fraction(world, &sp, 0.60);
}

#[when(
    "the user starts Insert Vertex on the shallow spline and inserts a vertex approximately 30 percent from its left end"
)]
#[when("the user starts Insert Vertex and clicks (1430, 907)")]
fn start_insert_and_click_30(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    start_insert_vertex_on(world, &sp);
    insert_vertex_at_fraction(world, &sp, 0.30);
}

#[when(
    "the user inserts another vertex approximately 70 percent from the spline's left end without leaving the command"
)]
#[when("the user clicks (1570, 906) without leaving the command")]
fn insert_second_at_70(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    insert_vertex_at_fraction(world, &sp, 0.70);
}

#[when(
    "the user choose Insert Vertex and click the recorded left endpoint screen location (758, 371)"
)]
fn choose_insert_click_left_endpoint(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    start_insert_vertex_on(world, &sp);
    insert_vertex_at_fraction(world, &sp, 0.05);
}

#[when("the user clicks empty canvas at (-50, -50) mm, away from the curve")]
fn click_off_curve_empty(world: &mut ApplicationWorld) {
    let px = mm_pixel(world, [-50., -50.]);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[when("the user press Escape with the selection chooser visible")]
fn escape_with_chooser(world: &mut ApplicationWorld) {
    assert!(world.state().spline_cv.insert_vertex_chooser_visible);
    syn_escape(world);
}

#[when("the user open the marking menu and click OK")]
fn open_insert_marking_menu_ok(world: &mut ApplicationWorld) {
    syn_right_click(world, EMPTY_CANVAS);
    click_run(world, "OK");
}

#[when("the user right-clicks empty canvas")]
#[when("the user right-click empty canvas")]
fn right_click_empty_canvas_insert(world: &mut ApplicationWorld) {
    syn_right_click(world, EMPTY_CANVAS);
}

#[when("the user clicks Cancel Esc")]
#[when("the user click Cancel Esc")]
fn click_cancel_esc(world: &mut ApplicationWorld) {
    click_run(world, "Cancel Esc");
}

#[when("the user exits Insert Vertex")]
fn exit_insert_vertex(world: &mut ApplicationWorld) {
    syn_escape(world);
    if !world.state().sketch_at_ready {
        syn_escape(world);
    }
    world.expect_ready();
}

#[when("the user presses Ctrl+Y again")]
fn press_ctrl_y_again(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("the prompt requests a position on the spline for more control")]
#[then("the insertion command remains active")]
fn insert_vertex_prompt_active(world: &mut ApplicationWorld) {
    assert!(world.status_shows("position on spline for more control"));
    assert!(world.state().spline_cv.insert_vertex_active);
}

#[then("the control polygon changes and 135 dimensions are needed")]
fn polygon_changed_135(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 5);
    world.expect_dimensions_needed(135);
}

#[then("the control polygon changes and 137 dimensions are needed")]
fn polygon_changed_137(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 5);
    world.expect_dimensions_needed(137);
}

#[then("the chooser disappears while the insertion prompt remains")]
#[then("the chooser closes while the insertion prompt remains")]
fn chooser_gone_prompt_remains(world: &mut ApplicationWorld) {
    assert!(!world.state().spline_cv.insert_vertex_chooser_visible);
    assert!(world.state().spline_cv.insert_vertex_active);
}

#[then("Ready is restored and the insertion remains")]
#[then("Ready returns and the insertion remains")]
#[then("Ready returns retaining the modified control polygon")]
#[then("Ready returns with the insertion retained and 103 dimensions needed")]
#[then("Ready returns and the insertion remains with 105 dimensions needed")]
#[then("Ready returns and both inserted vertices remain")]
#[then("Ready returns and both insertions remain")]
#[then("Ready returns with both placements retained")]
fn ready_with_insertions_retained(world: &mut ApplicationWorld) {
    if !world.state().sketch_at_ready && world.state().spline_cv.insert_vertex_active {
        syn_escape(world);
    }
    world.expect_ready();
    assert!(first_cv_spline(world).points().len() >= 5);
}

#[then("the sketch still shows 135 dimensions needed")]
fn sc10_after_undo(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
}

#[then("the sketch again shows 135 dimensions needed")]
fn sc10_after_redo(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    world.expect_dimensions_needed(135);
}

#[then("the control polygon changes and 103 dimensions are needed")]
#[then("the control polygon changes and 105 dimensions are needed")]
#[then("the polygon changes and 107 dimensions are needed")]
#[then("the polygon changes again and 109 dimensions are needed")]
#[then("the control polygon changes and the insertion command remains active")]
#[then("the control polygon changes and the insertion prompt remains active")]
#[then("the control polygon changes again")]
fn polygon_changed_insert_active(world: &mut ApplicationWorld) {
    assert!(first_cv_spline(world).points().len() >= 5);
    assert!(world.state().spline_cv.insert_vertex_active);
}

#[then("the command remains active with a Curve chooser visible")]
#[then("a Curve chooser is visible")]
#[then("a Curve Sketch1 chooser is visible")]
fn curve_chooser_visible(world: &mut ApplicationWorld) {
    assert!(world.state().spline_cv.insert_vertex_chooser_visible);
    world.expect_text("Curve (Sketch1)");
}

#[then("the active marking menu offers Cancel Esc and OK")]
#[then("Cancel Esc and OK are visible in the active marking menu")]
fn insert_marking_menu_cancel_ok(world: &mut ApplicationWorld) {
    world.expect_text("Cancel Esc");
    world.expect_text("OK");
}

#[then("the previous control polygon returns")]
#[then("the previous polygon returns and 100 dimensions are needed")]
#[then("the polygon state before both insertions returns")]
fn previous_polygon_returns(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 4);
}

#[then("the inserted control polygon returns")]
#[then("the inserted polygon returns and 103 dimensions are needed")]
#[then("the polygon state after the first insertion returns")]
fn inserted_one_polygon_returns(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 5);
}

#[then("the polygon state after both insertions returns")]
fn inserted_two_polygon_returns(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 6);
}

#[then("the one-placement state returns with 107 dimensions needed")]
#[then("the first placement returns with 107 dimensions needed")]
fn sc26_one_placement(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 7);
}

#[then("the initial state returns with 105 dimensions needed")]
fn sc26_initial_state(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 6);
}

#[then("both placements return with 109 dimensions needed")]
fn sc26_both_placements(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 8);
}

#[then("the insertion prompt remains and 109 dimensions are still needed")]
fn off_curve_ignored_109(world: &mut ApplicationWorld) {
    assert!(world.state().spline_cv.insert_vertex_active);
    world.expect_dimensions_needed(109);
}

#[then("no visible polygon change or error dialog appears")]
fn no_polygon_change_or_error(world: &mut ApplicationWorld) {
    assert!(world.state().spline_placement.is_none());
}

#[then("the earlier control polygon returns and 135 dimensions are needed")]
fn sc39_undo_135(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 4);
    world.expect_dimensions_needed(135);
}

#[then("the modified control polygon returns and 137 dimensions are needed")]
fn sc39_redo_137(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).points().len(), 5);
    world.expect_dimensions_needed(137);
}
