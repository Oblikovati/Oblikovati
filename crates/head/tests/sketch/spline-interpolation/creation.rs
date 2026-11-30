// SPDX-License-Identifier: GPL-2.0-only
//! Creation, completion, cancellation, double-click, Measure, and endpoint-drag steps.
use super::*;
use cucumber::{given, then, when};

#[given("Spline Interpolation is active")]
#[given("the user starts Spline Interpolation")]
#[when("the user starts Spline Interpolation")]
#[when("the user invokes Spline Interpolation")]
fn activate_spline_interpolation(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
}

#[given("the user starts Spline Interpolation and clicks the first fit point at (0, 0) mm")]
fn start_and_click_first(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
    let p = mm_pixel(world, [0., 0.]);
    syn_click(world, p);
}

#[given("the user starts Spline Interpolation and clicks fit points (0, 0) and (20, 10) mm")]
fn start_and_click_two(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
    for mm in [[0., 0.], [20., 10.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
}

#[given("the user starts Spline Interpolation and clicks fit points (20, 0) and (30, 20) mm")]
fn start_and_click_two_offset(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
    for mm in [[20., 0.], [30., 20.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
}

#[given(
    "the user starts Spline Interpolation and clicks fit points (0, 0), (20, 10) and (40, 0) mm"
)]
fn start_and_click_three(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
    for mm in [[0., 0.], [20., 10.], [40., 0.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
}

#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0), (20, 10) and (40, 0) mm, presses Enter and then Escape"
)]
fn create_three_point_and_exit(world: &mut ApplicationWorld) {
    start_and_click_three(world);
    syn_enter(world);
    syn_escape(world);
}

#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0) and (20, 10) mm, presses Enter and then Escape"
)]
fn create_two_point_and_exit(world: &mut ApplicationWorld) {
    start_and_click_two(world);
    syn_enter(world);
    syn_escape(world);
}

#[given(
    "the user starts Spline Interpolation, clicks (0, 0) mm, presses Enter and cancels the minimum-point diagnostic"
)]
fn start_one_point_fail_and_cancel(world: &mut ApplicationWorld) {
    start_and_click_first(world);
    syn_enter(world);
    click_run(world, "Cancel");
}

#[given("a two-point spline preview is displayed")]
fn two_point_preview_displayed(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[given("Enter committed the three-point spline and Escape exited creation")]
fn enter_committed_and_escape_exited(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().splines().len(), 1);
    world.expect_ready();
}

#[given("three fit points have been supplied")]
fn three_fit_points_supplied(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[given("the minimum-point failure has reset spline creation to its first point")]
fn failure_reset_to_first_point(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select first point"));
}

#[when("the user clicks fit points (0, 0), (20, 10) and (40, 0) mm")]
#[when(
    "the user chooses Spline Interpolation and places fit points (0, 0), (20, 10) and (40, 0) mm"
)]
fn click_three_fit_points(world: &mut ApplicationWorld) {
    if world.state().sketch_at_ready {
        start_spline_interpolation(world);
    }
    for mm in [[0., 0.], [20., 10.], [40., 0.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
}

#[when("the user selects fit points (0, 0) and (20, 10) mm separately")]
fn click_two_fit_points(world: &mut ApplicationWorld) {
    for mm in [[0., 0.], [20., 10.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
}

#[when("the user selects fit points (0, 0), (20, 20), and (-20, 20) mm")]
fn click_loop_three_points(world: &mut ApplicationWorld) {
    for mm in [[0., 0.], [20., 20.], [-20., 20.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
}

#[when("inspects and dismisses the active context menu")]
fn inspect_and_dismiss_active_context(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[when("clicks the initial fit-point location at (0, 0) mm")]
fn click_initial_fit_point(world: &mut ApplicationWorld) {
    let p = mm_pixel(world, [0., 0.]);
    syn_click(world, p);
}

#[when("the user clicks the green check")]
fn click_green_check(world: &mut ApplicationWorld) {
    click_run(world, "OK");
}

#[when("the user double-clicks the fit-point location (40, 0) mm")]
fn double_click_40_0(world: &mut ApplicationWorld) {
    let p = mm_pixel(world, [40., 0.]);
    syn_double_click(world, p);
}

#[when("the user presses Enter and Escape separately")]
#[when("the user presses Return then Escape")]
fn enter_then_escape(world: &mut ApplicationWorld) {
    syn_enter(world);
    syn_escape(world);
}

#[then("the curved spline remains through the visible fit-point markers")]
#[then("the accepted bowed curve remains with its middle fit point visible")]
fn curved_spline_remains(world: &mut ApplicationWorld) {
    let spline = last_spline(world);
    assert_eq!(spline.points().len(), 3);
}

#[then("Create Spline reports that at least two points were not defined")]
fn create_spline_reports_min_points(world: &mut ApplicationWorld) {
    world.expect_text("Create Spline");
    world.expect_text("At least two points");
}

#[then("the first-point prompt returns without retaining that pending input")]
fn first_point_prompt_returns_clean(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select first point"));
    assert!(
        !world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[then("the pending preview disappears and Ready returns")]
fn preview_disappears_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(world.edited_geometry().splines().is_empty());
}

#[then("the new spline disappears")]
#[then("the result disappears")]
fn spline_disappears(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().splines().is_empty());
}

#[then("the spline returns")]
#[then("the visible result returns")]
fn spline_returns(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().splines().is_empty());
}

#[then("the curve is committed and the first-point prompt returns")]
#[then("the result is retained and creation requests another first point")]
#[then("the curved result is retained and the first-point prompt returns")]
#[then("the two-point result remains and the first-point prompt returns")]
#[then("a straight continuation is retained and the first-point prompt returns")]
#[then("the new curved spline remains and the first-point prompt repeats")]
fn curve_committed_and_restarts(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().splines().is_empty());
    assert!(world.status_shows("Select first point"));
}

#[then("Ready returns with the committed curve retained")]
#[then("Ready appears and the result remains")]
#[then("Ready appears with the continuation retained")]
fn ready_with_curve_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(!world.edited_geometry().splines().is_empty());
}

#[then("a straight-looking preview and completion mini-toolbar appear")]
fn straight_preview_and_mini_toolbar(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
    world.expect_text("OK");
}

#[then("a loop-shaped preview appears while the next-point prompt remains")]
fn loop_preview_and_next_prompt(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select next point"));
    assert!(
        world
            .state()
            .spline_placement
            .as_ref()
            .is_some_and(|p| p.can_accept)
    );
}

#[then("Ready appears with 68 dimensions needed")]
fn ready_68_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(68);
}

#[then("the curve remains beside the earlier two-point result")]
fn two_splines_remain(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().splines().len(), 2);
}

#[then("the result remains at Ready with 76 dimensions needed")]
fn ready_76_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(76);
}

// Measure (Scenarios 14-15)
#[given("the user measures the resulting curve and closes Measure")]
fn measure_and_close(world: &mut ApplicationWorld) {
    press_m_and_select_curve(world);
    click_run(world, "Done");
}

#[given("Measure has closed after the two-point result inspection")]
fn measure_closed(world: &mut ApplicationWorld) {
    assert!(world.state().measure.is_none());
}

#[when("the user presses M and select its curve")]
fn press_m_and_select_curve(world: &mut ApplicationWorld) {
    // Frame tightly enough so a short 3.865 mm curve's midpoint is well clear of its endpoints.
    super::fixtures::frame_pixels_per_mm(world, 60.0);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[then("Measure identifies Curve with Length 3.865 mm")]
fn measure_identifies_3865(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 3.865 mm");
}

#[then("no spline subtype or straightness classification is exposed")]
fn no_spline_subtype_exposed(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(!text.contains("Spline") && !text.contains("Straight"));
}

#[then("the panel closes and the result remains")]
fn measure_panel_closes(world: &mut ApplicationWorld) {
    assert!(world.state().measure.is_none());
    assert!(!world.edited_geometry().splines().is_empty());
}
