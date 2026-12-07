// SPDX-License-Identifier: GPL-2.0-only
//! External, internal, history, cancellation, and duplicate circle Tangent scenarios.
use super::horizontal_fixtures::{open_fixture_with_sketch, synthetic_click};
use super::tangent_fixtures::{circle_boundary_pixel, close_measure, invoke_tangent, open_measure};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

fn ordered_circle_ids(world: &mut ApplicationWorld) -> [SketchEntityId; 2] {
    let geometry = world.edited_geometry();
    let mut circles: Vec<_> = geometry.circles().iter().collect();
    circles.sort_by(|a, b| a.radius.total_cmp(&b.radius));
    [circles[0].id, circles[1].id]
}

fn apply_tangent_small_then_large(world: &mut ApplicationWorld) {
    invoke_tangent(world);
    let [small, large] = ordered_circle_ids(world);
    let small_px = circle_boundary_pixel(world, small, std::f64::consts::FRAC_PI_2);
    let large_px = circle_boundary_pixel(world, large, 0.0);
    synthetic_click(world, small_px);
    synthetic_click(world, large_px);
}

fn measure_both_circles(world: &mut ApplicationWorld) {
    open_measure(world);
    let [small, large] = ordered_circle_ids(world);
    let small_px = circle_boundary_pixel(world, small, std::f64::consts::FRAC_PI_2);
    let large_px = circle_boundary_pixel(world, large, 0.0);
    synthetic_click(world, small_px);
    synthetic_click(world, large_px);
}

// tangent-05
#[given(
    "a writable copy of `fixtures/cad/tangent/measured-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_circles(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/tangent/measured-circles-candidate.opd");
}

#[given("the user applies Tangent to the smaller then larger circle and exits the command")]
fn apply_tangent_circles_and_exit(world: &mut ApplicationWorld) {
    apply_tangent_small_then_large(world);
    world.escape();
    world.pump(Vec::new());
}

#[when("the user selects both circles in Measure")]
fn select_both_circles_in_measure(world: &mut ApplicationWorld) {
    measure_both_circles(world);
}

#[then("their diameters are 4.095 mm and 4.413 mm")]
#[then("their diameters remain 4.095 mm and 4.413 mm")]
#[then("both states retain diameters 4.095 mm and 4.413 mm")]
fn diameters_are_4095_and_4413(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 4.095 mm");
    world.expect_measure("Diameter 4.413 mm");
}

#[then("Center Distance is 4.254 mm and Minimum Distance is 0.000 mm")]
#[then("the center distance is 4.254 mm and minimum distance is 0.000 mm")]
fn center_4254_min_0000(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 4.254 mm");
    world.expect_measure("Minimum distance 0.000 mm");
}

#[then("Maximum Distance is 8.508 mm")]
#[then("the maximum distance is 8.508 mm")]
fn maximum_distance_8508(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 8.508 mm");
}

#[then("the smaller center is (0.000, -36.678, -14.513) mm")]
fn smaller_center_measured(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -36.678 Z -14.513 mm");
}

// tangent-06, 07, 08
#[given(
    "a writable copy of `fixtures/cad/tangent/unequal-circles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_unequal_circles(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/tangent/unequal-circles.opd");
}

#[given("the unequal circles have diameters 4.095 mm and 4.413 mm")]
fn verify_unequal_circle_diameters(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [small, large] = ordered_circle_ids(world);
    assert!((geometry.circle(small).unwrap().radius * 20.0 - 4.095).abs() < 1e-3);
    assert!((geometry.circle(large).unwrap().radius * 20.0 - 4.413).abs() < 1e-3);
}

#[given("their measured baseline center distance is 15.198 mm")]
fn verify_baseline_center_distance(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [small, large] = ordered_circle_ids(world);
    let a = geometry
        .point(geometry.circle(small).unwrap().center)
        .unwrap()
        .position;
    let b = geometry
        .point(geometry.circle(large).unwrap().center)
        .unwrap()
        .position;
    assert!(((a[0] - b[0]).hypot(a[1] - b[1]) * 10.0 - 15.198).abs() < 1e-3);
}

#[when("the user invokes Tangent and select only the small circle")]
fn tangent_select_only_small_circle(world: &mut ApplicationWorld) {
    invoke_tangent(world);
    let [small, _] = ordered_circle_ids(world);
    let small_px = circle_boundary_pixel(world, small, std::f64::consts::FRAC_PI_2);
    synthetic_click(world, small_px);
}

#[then("the prompt requests the second curve")]
fn prompt_requests_second_curve(world: &mut ApplicationWorld) {
    world.expect_status("Select second curve");
}

#[then("both circles retain their separated geometry")]
fn both_circles_retain_separated_geometry(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}

#[when("the user invokes Tangent again and select the small circle then the large circle")]
#[when("the user invokes Tangent and select the small circle then the large circle")]
fn tangent_select_small_then_large(world: &mut ApplicationWorld) {
    apply_tangent_small_then_large(world);
}

#[then("a tangent glyph appears and the prompt requests the first curve")]
fn tangent_glyph_and_first_curve_prompt(world: &mut ApplicationWorld) {
    world.expect_annotation("T");
    world.expect_status("Tangent: Select first curve");
}

#[when("the user presses Escape and measure both circles")]
fn escape_and_measure_both_circles(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    measure_both_circles(world);
}

#[then("the center distance is 4.254 mm at displayed precision")]
fn center_distance_4254(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 4.254 mm");
}

#[then("the minimum distance is 0.000 mm")]
fn minimum_distance_0000(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 0.000 mm");
}

#[given(
    "the user applies Tangent to the smaller circle followed by the larger circle in this session"
)]
#[given("the user applies Tangent to the smaller circle followed by the larger circle")]
fn given_apply_tangent_unequal_circles(world: &mut ApplicationWorld) {
    apply_tangent_small_then_large(world);
}

#[when("the user exits the command and press Ctrl+Z")]
fn exit_command_and_ctrl_z(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

#[when("the user measures the two circles")]
#[when("the user measures the two circles again")]
fn measure_the_two_circles(world: &mut ApplicationWorld) {
    measure_both_circles(world);
}

#[then("the center distance is 15.198 mm and minimum distance is 10.944 mm")]
fn center_15198_min_10944(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 15.198 mm");
    world.expect_measure("Minimum distance 10.944 mm");
}

#[then("the maximum distance is 19.452 mm")]
fn maximum_distance_19452(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 19.452 mm");
}

#[when("the user closes Measure and press Ctrl+Y")]
fn close_measure_and_ctrl_y(world: &mut ApplicationWorld) {
    close_measure(world);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

// tangent-08
#[given("the unequal circles already have a Tangent constraint")]
fn verify_unequal_circles_have_tangent(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::CircularTangent { .. }))
    );
}

#[then("Create Constraint reports \"Sketch constraint already exists.\"")]
fn create_constraint_reports_duplicate(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Sketch constraint already exists");
}

#[then("the sketch returns to Ready with the previous contact retained")]
fn ready_with_previous_contact(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert_eq!(
        geometry
            .constraints()
            .iter()
            .filter(|c| matches!(c.relation, PlanarConstraint::CircularTangent { .. }))
            .count(),
        1
    );
}

// tangent-12
#[given(
    "a writable copy of `fixtures/cad/tangent/internal-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_internal_circles(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/tangent/internal-circles-candidate.opd");
}

#[given(
    "the free small circle is wholly inside an outer circle whose center and radius are constrained"
)]
fn verify_nested_circles(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [small, large] = ordered_circle_ids(world);
    let c_small = geometry
        .point(geometry.circle(small).unwrap().center)
        .unwrap()
        .position;
    let c_large = geometry
        .point(geometry.circle(large).unwrap().center)
        .unwrap()
        .position;
    let r_small = geometry.circle(small).unwrap().radius;
    let r_large = geometry.circle(large).unwrap().radius;
    let dist = (c_small[0] - c_large[0]).hypot(c_small[1] - c_large[1]);
    assert!(
        dist + r_small < r_large,
        "expected small circle inside outer circle"
    );
}

#[given("the circles have radii 0.582 mm and 3.600 mm respectively")]
fn verify_internal_radii(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [small, large] = ordered_circle_ids(world);
    assert!((geometry.circle(small).unwrap().radius * 10.0 - 0.582).abs() < 1e-3);
    assert!((geometry.circle(large).unwrap().radius * 10.0 - 3.600).abs() < 1e-3);
}

#[when("the user invokes Tangent and select the small circle then outer circle")]
fn tangent_select_small_then_outer(world: &mut ApplicationWorld) {
    apply_tangent_small_then_large(world);
}

#[then("the small circle moves toward the outer boundary while remaining inside")]
fn small_circle_moves_internally(world: &mut ApplicationWorld) {
    let [small, large] = ordered_circle_ids(world);
    let geometry = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let before_c = before
        .point(before.circle(small).unwrap().center)
        .unwrap()
        .position;
    let after_c = geometry
        .point(geometry.circle(small).unwrap().center)
        .unwrap()
        .position;
    let outer_c = geometry
        .point(geometry.circle(large).unwrap().center)
        .unwrap()
        .position;
    let r_small = geometry.circle(small).unwrap().radius;
    let r_large = geometry.circle(large).unwrap().radius;
    assert!((after_c[0] - before_c[0]).hypot(after_c[1] - before_c[1]) > 1e-3);
    let dist = (after_c[0] - outer_c[0]).hypot(after_c[1] - outer_c[1]);
    assert!((dist + r_small - r_large).abs() < 1e-4);
}

#[then("the fixed outer circle stays visibly in place")]
fn outer_circle_stays_in_place(world: &mut ApplicationWorld) {
    let [_, large] = ordered_circle_ids(world);
    let geometry = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let before_c = before
        .point(before.circle(large).unwrap().center)
        .unwrap()
        .position;
    let after_c = geometry
        .point(geometry.circle(large).unwrap().center)
        .unwrap()
        .position;
    assert!((after_c[0] - before_c[0]).hypot(after_c[1] - before_c[1]) < 1e-5);
}

#[then("a Tangent glyph appears and the command requests its first curve again")]
fn tangent_glyph_and_first_curve(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|mark| mark.text == "T"),
        "expected Tangent constraint mark"
    );
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.list == 0 && (run.text == "T" || run.text.ends_with('T'))),
        "expected Tangent glyph annotation"
    );
    world.expect_status("Tangent: Select first curve");
}

#[when("the user exits and measure both distinct circle edges")]
fn exit_and_measure_both_circle_edges(world: &mut ApplicationWorld) {
    use oblikovati_viewport::{ViewportEvent, ViewportInput};
    world.escape();
    world.pump(Vec::new());
    let [small, _] = ordered_circle_ids(world);
    let center_pos = {
        let g = world.edited_geometry();
        g.point(g.circle(small).unwrap().center).unwrap().position
    };
    let center_px = super::horizontal_fixtures::sketch_pixel(world, center_pos);
    let edge_px = circle_boundary_pixel(world, small, std::f64::consts::FRAC_PI_2);
    let dist_before =
        (f64::from(edge_px[0] - center_px[0])).hypot(f64::from(edge_px[1] - center_px[1]));
    if dist_before < 10.0 {
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            position: center_px,
            notches: 4,
        })]);
        world.pump(Vec::new());
        let c2 = super::horizontal_fixtures::sketch_pixel(world, center_pos);
        let e2 = circle_boundary_pixel(world, small, std::f64::consts::FRAC_PI_2);
        let d2 = (f64::from(e2[0] - c2[0])).hypot(f64::from(e2[1] - c2[1]));
        let step = if d2 >= dist_before { 4 } else { -4 };
        for _ in 0..6 {
            let c = super::horizontal_fixtures::sketch_pixel(world, center_pos);
            let e = circle_boundary_pixel(world, small, std::f64::consts::FRAC_PI_2);
            if (f64::from(e[0] - c[0])).hypot(f64::from(e[1] - c[1])) >= 12.0 {
                break;
            }
            world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
                position: c,
                notches: step,
            })]);
            world.pump(Vec::new());
        }
    }
    measure_both_circles(world);
}

#[then("the radii are 0.582 mm and 3.600 mm")]
fn radii_are_0582_and_3600(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 0.582 mm");
    world.expect_measure("Radius 3.600 mm");
}

#[then("Center Distance is 3.018 mm and Minimum Distance is 0.000 mm")]
fn center_3018_min_0000(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 3.018 mm");
    world.expect_measure("Minimum distance 0.000 mm");
}

#[then("Maximum Distance is 7.200 mm")]
fn maximum_distance_7200(world: &mut ApplicationWorld) {
    world.expect_measure("Maximum distance 7.200 mm");
}

#[then("the displayed centers are (0.000, 17.762, 15.518) and (0.000, 16.749, 18.360) mm")]
fn displayed_internal_centers(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 17.762 Z 15.518 mm");
    world.expect_measure("Center X 0.000 Y 16.749 Z 18.360 mm");
}

#[then("the radius difference matches center distance at displayed precision")]
fn radius_difference_matches_center_distance(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [small, large] = ordered_circle_ids(world);
    let r_small = geometry.circle(small).unwrap().radius * 10.0;
    let r_large = geometry.circle(large).unwrap().radius * 10.0;
    let c_small = geometry
        .point(geometry.circle(small).unwrap().center)
        .unwrap()
        .position;
    let c_large = geometry
        .point(geometry.circle(large).unwrap().center)
        .unwrap()
        .position;
    let dist_mm = (c_small[0] - c_large[0]).hypot(c_small[1] - c_large[1]) * 10.0;
    assert!(((r_large - r_small) - dist_mm).abs() < 1e-3);
}
