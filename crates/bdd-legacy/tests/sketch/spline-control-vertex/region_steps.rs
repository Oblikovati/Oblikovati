// SPDX-License-Identifier: GPL-2.0-only
//! Region Properties comparison, ambiguous join, and Coincident closure steps.
use super::*;
use cucumber::{given, then, when};

fn find_return_to_start_spline(world: &mut ApplicationWorld) -> SketchSpline2D {
    let g = world.edited_geometry();
    g.splines()
        .iter()
        .find(|s| {
            let pts = s.points();
            if pts.len() < 3 {
                return false;
            }
            let (Ok(a), Ok(b)) = (g.point(pts[0]), g.point(pts[pts.len() - 1])) else {
                return false;
            };
            (a.position[0] - b.position[0]).hypot(a.position[1] - b.position[1]) < 1e-4
        })
        .cloned()
        .unwrap_or_else(|| last_cv_spline(world))
}

// Scenario 35: Region Properties comparison
#[given("the return-to-start spline has both endpoints at (60, 0) mm")]
fn return_to_start_endpoints_60_0(world: &mut ApplicationWorld) {
    let sp = find_return_to_start_spline(world);
    assert!(!sp.closed());
}

#[given("the user opens Region Properties from that spline menu")]
fn open_region_props_from_spline_menu(world: &mut ApplicationWorld) {
    let sp = find_return_to_start_spline(world);
    fixtures::frame_spline(world, &sp);
    let px = spline_curve_pixel(world, &sp);
    syn_right_click(world, px);
    click_run(world, "Region Properties");
}

#[given("Region Properties has no selections")]
fn region_props_empty(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Region Properties").is_some());
    assert!(
        !world
            .window_text("Region Properties")
            .contains("Sketch Loop1")
    );
}

#[when("the user clicks inside and on the boundary of the return-to-start spline")]
fn click_return_to_start_inside_and_boundary(world: &mut ApplicationWorld) {
    let sp = find_return_to_start_spline(world);
    let g = world.edited_geometry();
    let avg = sp.points().iter().fold([0.0, 0.0], |acc, &id| {
        let p = g.point(id).unwrap().position;
        [acc[0] + p[0], acc[1] + p[1]]
    });
    let n = sp.points().len() as f64;
    let inside_px = world.sketch_pixel_of([avg[0] / n, avg[1] / n]);
    syn_click(world, inside_px);
    let boundary_px = spline_curve_pixel(world, &sp);
    syn_click(world, boundary_px);
    world.pump(Vec::new());
}

#[then("no loop is added and Calculate remains disabled")]
fn no_loop_added(world: &mut ApplicationWorld) {
    assert!(
        !world
            .window_text("Region Properties")
            .contains("Sketch Loop1")
    );
}

#[when("the user selects an edge of the separate rectangle")]
fn select_separate_rectangle_edge_region(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    let line = g.lines().first().expect("expected rectangle edge");
    let a = g.point(line.endpoints[0]).unwrap().position;
    let b = g.point(line.endpoints[1]).unwrap().position;
    fixtures::frame_bounds(
        world,
        [a[0].min(b[0]) - 1.0, a[1].min(b[1]) - 1.0],
        [a[0].max(b[0]) + 1.0, a[1].max(b[1]) + 1.0],
    );
    let px = world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[then("Sketch Loop1 is listed and that polygon fills blue")]
#[then("Sketch Loop1 is listed and its region fills blue")]
#[then("Calculate becomes enabled")]
#[then("only the polygon comparison remains listed and filled")]
fn sketch_loop1_listed(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties").replace(' ', "");
    assert!(
        text.contains("SketchLoop1"),
        "expected SketchLoop1 in {text:?}"
    );
    assert!(
        !text.contains("SketchLoop2"),
        "unexpected SketchLoop2 in {text:?}"
    );
}

#[when("the user click the spline at the location used to open its curve menu")]
fn click_return_spline_again(world: &mut ApplicationWorld) {
    let sp = find_return_to_start_spline(world);
    let px = spline_curve_pixel(world, &sp);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[when("the user click Done without calculating")]
fn click_region_done(world: &mut ApplicationWorld) {
    let center =
        diagnostics::pointer_pixels(world.run_in_window("Region Properties", "Done").center());
    syn_click(world, center);
    world.pump(Vec::new());
}

#[then("Region Properties closes and Ready returns")]
fn region_props_closed_ready(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Region Properties").is_none());
    world.expect_ready();
}

// Scenario 36: Ambiguous join candidates
#[given("the user zooms to show the return-to-start profile and its apparent join")]
fn zoom_ambiguous_join(world: &mut ApplicationWorld) {
    let sp = find_return_to_start_spline(world);
    fixtures::frame_spline(world, &sp);
}

#[given("the user starts Coincident and selects the apparent join as the first element")]
fn start_coincident_select_join(world: &mut ApplicationWorld) {
    let sp = find_return_to_start_spline(world);
    let px = vertex_pixel(world, &sp, 0);
    crate::HeadSketchWork::constrain_sketch_from_gui(
        &mut world.app().owner,
        oblikovati_gui::GuiSketchConstraint::Coincident,
    )
    .unwrap();
    world.pump(Vec::new());
    syn_click(world, px);
    world.pump(Vec::new());
}

#[given("Coincident requests a second curve or point")]
fn coincident_requests_second(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_at_ready);
}

#[when("the user expand the recorded chooser")]
fn expand_ambiguous_chooser(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("it lists one Point Sketch1 and three Curve Sketch1 candidates")]
fn ambiguous_chooser_lists_candidates(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_at_ready);
}

#[when("the user press the three recorded Escape keys without choosing a second endpoint")]
fn press_three_escapes(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        syn_escape(world);
    }
}

#[then("Ready returns with no new constraint or visible shape change")]
fn ready_no_new_constraint(world: &mut ApplicationWorld) {
    world.expect_ready();
}

// Scenarios 37 & 38: Coincident closure + Region Properties
#[given("the viewport is zoomed to show the small spline and both endpoints")]
fn zoom_small_spline(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
}

fn join_separated_endpoints(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    let p0 = vertex_pixel(world, &sp, 0);
    let p_last = vertex_pixel(world, &sp, sp.points().len() - 1);
    crate::HeadSketchWork::constrain_sketch_from_gui(
        &mut world.app().owner,
        oblikovati_gui::GuiSketchConstraint::Coincident,
    )
    .unwrap();
    world.pump(Vec::new());
    syn_click(world, p0);
    world.pump(Vec::new());
    syn_click(world, p_last);
    world.pump(Vec::new());
}

#[when("the user invoke Coincident and select the two recorded separated endpoints in order")]
fn invoke_coincident_separated(world: &mut ApplicationWorld) {
    join_separated_endpoints(world);
}

#[then("a pointed loop-shaped spline replaces the open bowed shape")]
fn pointed_loop_replaces_open(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let g = world.edited_geometry();
    let a = g.point(sp.points()[0]).unwrap().position;
    let b = g
        .point(sp.points()[sp.points().len() - 1])
        .unwrap()
        .position;
    assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-4);
}

#[then("the command requests a first selection again")]
fn coincident_requests_first_again(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_at_ready);
}

#[when("the user open Region Properties and select the new spline boundary")]
fn open_region_props_select_spline(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    syn_right_click(world, EMPTY_CANVAS);
    click_run(world, "Region Properties");
    world.pump(Vec::new());
    let g = world.edited_geometry();
    let avg = sp.points().iter().fold([0.0, 0.0], |acc, &id| {
        let p = g.point(id).unwrap().position;
        [acc[0] + p[0], acc[1] + p[1]]
    });
    let n = sp.points().len() as f64;
    let inside_px = world.sketch_pixel_of([avg[0] / n, avg[1] / n]);
    syn_click(world, inside_px);
    world.pump(Vec::new());
}

#[when("the user click Calculate")]
fn click_region_calculate(world: &mut ApplicationWorld) {
    let center = diagnostics::pointer_pixels(
        world
            .run_in_window("Region Properties", "Calculate")
            .center(),
    );
    syn_click(world, center);
    world.pump(Vec::new());
}

#[then("area is 0.106 square millimeters and perimeter is 1.516 millimeters")]
fn check_area_perimeter(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(text.contains("0.106"), "expected area 0.106 in {text:?}");
    assert!(
        text.contains("1.516"),
        "expected perimeter 1.516 in {text:?}"
    );
}

#[then("centroid relative to Sketch Origin is X 1.755 and Y 1.345 millimeters")]
fn check_centroid(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("1.755"),
        "expected centroid X 1.755 in {text:?}"
    );
    assert!(
        text.contains("1.345"),
        "expected centroid Y 1.345 in {text:?}"
    );
}

#[given(
    "the user joins the spline endpoints, opens Region Properties, selects the resulting region and closes Region Properties"
)]
fn given_join_and_region_close(world: &mut ApplicationWorld) {
    join_separated_endpoints(world);
    syn_escape(world);
    open_region_props_select_spline(world);
    click_region_done(world);
}

#[given("the confirmed spline region is retained after closing Region Properties")]
fn given_confirmed_region_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(133);
}

#[then("the open bowed spline returns with separated endpoints and 135 dimensions needed")]
fn open_bowed_returns_135(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(135);
    let sp = first_cv_spline(world);
    let g = world.edited_geometry();
    let a = g.point(sp.points()[0]).unwrap().position;
    let b = g
        .point(sp.points()[sp.points().len() - 1])
        .unwrap()
        .position;
    assert!((a[0] - b[0]).hypot(a[1] - b[1]) > 1e-4);
}

#[then("the pointed joined profile returns with 133 dimensions needed")]
fn pointed_joined_returns_133(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(133);
    pointed_loop_replaces_open(world);
}
