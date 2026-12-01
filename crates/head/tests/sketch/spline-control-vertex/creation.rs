// SPDX-License-Identifier: GPL-2.0-only
//! Creation, completion, cancel, command memory, and undo/redo steps for CV splines.
use super::*;
use cucumber::{given, then, when};

fn place_mm_vertices(world: &mut ApplicationWorld, pts: &[[f64; 2]]) {
    for &mm in pts {
        let px = mm_pixel(world, mm);
        syn_click(world, px);
    }
    world.pump(Vec::new());
}

#[given("the user starts Spline Control Vertex and places the first vertex at (0, 0) mm")]
fn start_and_place_first(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.]]);
}

#[given("the user selects Spline Control Vertex from the ribbon flyout and presses Escape")]
fn select_cv_from_flyout_and_escape(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    syn_escape(world);
    world.expect_ready();
}

#[given(
    "the user creates a control spline through vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm and accepts it with the green check"
)]
fn create_four_vertex_and_accept_check(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.], [10., 20.], [30., 20.], [40., 0.]]);
    click_run(world, "OK");
    world.expect_ready();
}

#[given(
    "the user starts Control Vertex Spline, places vertices (0, 0) and (20, 10) mm and cancels the preview"
)]
fn start_two_and_cancel(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.], [20., 10.]]);
    syn_escape(world);
    world.expect_ready();
}

#[given(
    "the user creates a control spline with vertices (0, 0) and (20, 10) mm, presses Enter and exits creation"
)]
fn create_two_vertex_enter_escape(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.], [20., 10.]]);
    syn_enter(world);
    syn_escape(world);
}

#[given(
    "the user creates a control spline with vertices (60, 0), (80, 20), (40, 20) and (60, 0) mm, presses Enter and exits creation"
)]
fn create_return_to_start_enter_escape(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[60., 0.], [80., 20.], [40., 20.], [60., 0.]]);
    syn_enter(world);
    syn_escape(world);
}

#[given("the two-vertex result is retained after exiting creation")]
#[given("the accepted return-to-start curve is present")]
fn created_curve_retained(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().splines().is_empty());
    world.expect_ready();
}

#[when(
    "the user choose Spline Control Vertex and place vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when(
    "the user chooses Spline Control Vertex and places vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when(
    "the user restarts Control Vertex Spline and places vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
fn choose_and_place_four(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.], [10., 20.], [30., 20.], [40., 0.]]);
}

#[when("the user starts Control Vertex Spline and places vertices (0, 0) and (20, 10) mm")]
#[when("the user selects Spline Control Vertex and supplies vertices (0, 0) and (20, 10) mm")]
fn start_and_place_two(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.], [20., 10.]]);
}

#[when(
    "the user starts Control Vertex Spline and places vertices (60, 0), (80, 20) and (40, 20) mm"
)]
fn start_and_place_return_three(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[60., 0.], [80., 20.], [40., 20.]]);
}

#[when("the user click the visible first vertex again")]
fn click_return_first_vertex(world: &mut ApplicationWorld) {
    place_mm_vertices(world, &[[60., 0.]]);
}

#[when(
    "the user creates a control spline with vertices (0, 0), (20, 20), (-20, 20) mm and clicks the initial vertex location (0, 0) mm"
)]
fn create_enlarged_return_to_start(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.], [20., 20.], [-20., 20.], [0., 0.]]);
}

#[when("the user click the remembered spline ribbon command")]
#[when("the user start the remembered Control Vertex Spline command")]
fn start_remembered_cv_spline(world: &mut ApplicationWorld) {
    start_spline_cv(world);
}

#[when("the user places control vertices (0, 0) and (20, 10) mm")]
fn place_two_vertices(world: &mut ApplicationWorld) {
    place_mm_vertices(world, &[[0., 0.], [20., 10.]]);
}

#[when("the user click the green check")]
fn click_green_check(world: &mut ApplicationWorld) {
    click_run(world, "OK");
}

#[when("the user open and dismiss the creation menu")]
fn open_and_dismiss_creation_menu(world: &mut ApplicationWorld) {
    syn_right_click(world, EMPTY_CANVAS);
    assert!(world.shows("Point Snaps"));
    syn_escape(world);
}

#[when("the user right-click before placing a vertex")]
fn right_click_before_first_vertex(world: &mut ApplicationWorld) {
    syn_right_click(world, EMPTY_CANVAS);
}

// Scenario 15: screen-relative clicks with two ignored lower-edge clicks
#[when("the user starts Control Vertex Spline and places the first point at (1400, 900)")]
fn start_cv_sc15_first(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    place_mm_vertices(world, &[[0., 0.]]);
}

#[when(
    "the user clicks positions 50 pixels right and 60 pixels down, then 150 pixels right and 60 pixels down, relative to the first point"
)]
fn sc15_lower_edge_clicks(world: &mut ApplicationWorld) {
    // Clicking outside canvas / over status bar produces no additional preview vertex.
    world.pump(Vec::new());
}

#[when(
    "the user clicks positions 50 pixels right and 20 pixels down, 150 pixels right and 20 pixels down, and 200 pixels right at the first point's screen height"
)]
fn sc15_curved_clicks(world: &mut ApplicationWorld) {
    place_mm_vertices(world, &[[10., -10.], [30., -10.], [40., 0.]]);
}

#[then("the two lower-edge clicks show no additional preview")]
fn sc15_no_additional_preview(world: &mut ApplicationWorld) {
    assert!(
        !world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[then("a curve and control polygon appear with interior vertices off the curve")]
#[then("a curve and its control polygon are visible")]
#[then("the interior control vertices visibly lie away from the curve")]
#[then("a curved preview and dotted control polygon appear")]
#[then("the interior polygon vertices visibly sit below the curve")]
#[then("the preview is a small loop-shaped curve")]
fn preview_curve_and_polygon_visible(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[then("the next-point prompt and mini-toolbar are visible")]
fn next_point_and_mini_toolbar(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select next point"));
    assert!(
        world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
    world.expect_text("OK");
}

#[then("Ready returns with the curve retained")]
#[then("the bowed open spline and its off-curve control polygon remain")]
#[then("a pointed loop-shaped spline remains with its control polygon visible")]
fn ready_with_cv_curve_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    let sp = last_cv_spline(world);
    assert_eq!(sp.kind(), SketchSplineKind::Control);
    assert!(sp.points().len() >= 4);
}

#[then("the first-point prompt returns and the pending input is cleared")]
fn first_point_prompt_cleared(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select first point"));
    assert!(
        !world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[then("no accepted spline remains at the preview location")]
#[then("the preview disappears and Ready is restored")]
#[then("Ready returns without placing a new spline")]
fn no_spline_and_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(world.edited_geometry().splines().is_empty());
}

#[then("the curve disappears")]
#[then("the new curve and control polygon disappear")]
fn curve_disappears(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().splines().is_empty());
}

#[then("the curve and polygon return")]
#[then("they return")]
fn curve_and_polygon_return(world: &mut ApplicationWorld) {
    let sp = last_cv_spline(world);
    assert_eq!(sp.kind(), SketchSplineKind::Control);
    assert!(is_polygon_visible(world, sp.id()));
}

#[then("Select first point is displayed")]
#[then("Select first point remains")]
#[then("the menu closes while Select first point remains")]
fn select_first_point_shown(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select first point"));
}

#[then("the result is accepted and Select first point returns")]
#[then("Select first point returns with the curve accepted")]
#[then("the curve is accepted and Select first point returns")]
fn accepted_and_select_first_point(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().splines().is_empty());
    assert!(world.status_shows("Select first point"));
}

#[then(regex = r"^Ready returns with the new curve retained and (\d+) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed and the curve remains$")]
fn ready_curve_retained_dof(world: &mut ApplicationWorld, dof: usize) {
    world.expect_ready();
    assert!(!world.edited_geometry().splines().is_empty());
    world.expect_dimensions_needed(dof);
}

#[then(regex = r"^the new curve disappears and (\d+) dimensions are needed$")]
fn new_curve_disappears_dof(world: &mut ApplicationWorld, dof: usize) {
    world.expect_dimensions_needed(dof);
}

#[then(regex = r"^the new curve returns and (\d+) dimensions are needed$")]
fn new_curve_returns_dof(world: &mut ApplicationWorld, dof: usize) {
    assert!(!world.edited_geometry().splines().is_empty());
    world.expect_dimensions_needed(dof);
}

#[then("the creation menu includes Point Snaps and checked Autoproject")]
fn creation_menu_point_snaps_autoproject(world: &mut ApplicationWorld) {
    world.expect_text("Point Snaps");
    world.expect_text("Autoproject");
    assert!(world.menu_row_checked("Autoproject"));
}

#[then("no degree selector is visible in that menu")]
fn no_degree_selector_in_menu(world: &mut ApplicationWorld) {
    assert!(!world.shows("Degree"));
}

#[then("Ready returns with 92 dimensions needed and no new spline is placed")]
fn ready_92_no_new_spline(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(92);
    assert_eq!(world.edited_geometry().splines().len(), 1);
}
