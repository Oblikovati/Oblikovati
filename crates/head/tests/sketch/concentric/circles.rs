// SPDX-License-Identifier: GPL-2.0-only
//! Concentric unequal-circle measurement, partial cancel, commit, and undo/redo scenarios (05–07).
use super::concentric_fixtures::{
    centers_coincident, circle_center, circle_edge_pixel, concentric_glyph_count,
    expect_concentric_first_prompt, expect_concentric_second_prompt, invoke_concentric, zoom_in_at,
};
use super::horizontal_fixtures::{open_fixture_with_sketch, sketch_pixel, synthetic_click};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_viewport::ViewportPhysicalKey;

fn open_measure_and_pick_both_circles(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    let first = geometry.circles()[0].id;
    let second = geometry.circles()[1].id;
    let c0 = circle_center(&geometry, first);
    let c1 = circle_center(&geometry, second);
    if centers_coincident(c0, c1) {
        let px = sketch_pixel(world, c0);
        zoom_in_at(world, px, 8);
    }
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p0 = circle_edge_pixel(world, first, 0.0);
    let p1 = circle_edge_pixel(world, second, std::f64::consts::PI);
    synthetic_click(world, p0);
    synthetic_click(world, p1);
    world.pump(Vec::new());
}

// concentric-05
#[given("the unequal circles have a retained Concentric relation")]
fn verify_retained_concentric_circles(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Concentric { .. }))
    );
}

#[when("the user select both circles in Measure")]
fn select_both_circles_in_measure(world: &mut ApplicationWorld) {
    open_measure_and_pick_both_circles(world);
}

#[then("Center Distance is 0.000 mm")]
fn expect_center_distance_zero(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
}

#[then("their diameters are 4.095 mm and 4.413 mm")]
fn expect_unequal_diameters(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 4.095 mm");
    world.expect_measure("Diameter 4.413 mm");
}

#[then("Minimum Distance is 0.159 mm")]
fn expect_minimum_distance_0159(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 0.159 mm");
}

#[then("the first center is (0.000, -36.678, -18.767) mm")]
fn expect_first_center_aligned(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -36.678 Z -18.767 mm");
}

// concentric-06 & 07 shared fixture
#[given("`fixtures/cad/concentric/unequal-start.opd` is open with Sketch1 being edited")]
fn open_unequal_start(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/concentric/unequal-start.opd");
}

#[when("the user invoke Concentric and select only the first circle edge")]
fn concentric_select_only_first_circle(world: &mut ApplicationWorld) {
    invoke_concentric(world);
    let first = world.edited_geometry().circles()[0].id;
    let p0 = circle_edge_pixel(world, first, 0.0);
    synthetic_click(world, p0);
}

#[then("the command requests its second arc, circle, or ellipse")]
fn expect_second_curve_prompt(world: &mut ApplicationWorld) {
    expect_concentric_second_prompt(world);
}

#[then("the first circle is highlighted blue")]
fn expect_first_circle_highlighted(world: &mut ApplicationWorld) {
    let first = world.edited_geometry().circles()[0].id;
    let selected: Vec<_> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, entity)| *entity)
        .collect();
    assert_eq!(selected, vec![first]);
}

#[then("both circles remain at their separate original locations")]
fn expect_circles_at_original_locations(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    for index in 0..2 {
        let a = circle_center(&current, current.circles()[index].id);
        let b = circle_center(initial, initial.circles()[index].id);
        assert!(centers_coincident(a, b));
    }
}

#[when("the user invoke Concentric again and select the first then second circle edge")]
#[when("the user invoke Concentric and select the first then second circle edge")]
fn concentric_select_first_then_second_circle(world: &mut ApplicationWorld) {
    invoke_concentric(world);
    let geometry = world.edited_geometry();
    let first = geometry.circles()[0].id;
    let second = geometry.circles()[1].id;
    let p0 = circle_edge_pixel(world, first, 0.0);
    let p1 = circle_edge_pixel(world, second, 0.0);
    synthetic_click(world, p0);
    expect_concentric_second_prompt(world);
    synthetic_click(world, p1);
}

#[then("the first circle moves to the second circle center and relation glyphs appear")]
fn expect_first_moves_to_second_with_glyphs(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    let expected = circle_center(initial, initial.circles()[1].id);
    assert!(centers_coincident(
        circle_center(&current, current.circles()[0].id),
        expected
    ));
    assert!(centers_coincident(
        circle_center(&current, current.circles()[1].id),
        expected
    ));
    assert_eq!(concentric_glyph_count(world), 2);
}

#[then("the command requests the first curve for another relation")]
fn expect_first_curve_for_another(world: &mut ApplicationWorld) {
    expect_concentric_first_prompt(world);
}

#[when("the user exit the command and measure both distinct circle edges")]
fn exit_and_measure_both_circles(world: &mut ApplicationWorld) {
    world.escape();
    world.expect_ready();
    open_measure_and_pick_both_circles(world);
}

#[then("their center distance is 0.000 mm")]
fn expect_their_center_distance_zero(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
}

#[then("both original diameters and radii are retained")]
fn expect_diameters_and_radii_retained(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 4.095 mm");
    world.expect_measure("Diameter 4.413 mm");
    world.expect_measure("Radius 2.047 mm");
    world.expect_measure("Radius 2.207 mm");
}

#[then("the unequal-radius curves have minimum distance 0.159 mm")]
fn expect_unequal_min_distance(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 0.159 mm");
}

// concentric-07
#[when("the user exit the command")]
fn exit_concentric_command(world: &mut ApplicationWorld) {
    world.escape();
    world.expect_ready();
}

#[then("the first circle shares the second circle center")]
fn expect_first_shares_second_center(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    let expected = circle_center(initial, initial.circles()[1].id);
    assert!(centers_coincident(
        circle_center(&current, current.circles()[0].id),
        expected
    ));
    assert!(centers_coincident(
        circle_center(&current, current.circles()[1].id),
        expected
    ));
}

#[when("the user press Control Z once")]
fn press_ctrl_z_once(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[when("the user open Measure and select both circle edges")]
#[when("the user reopen Measure and select both circle edges")]
fn open_measure_pick_circles(world: &mut ApplicationWorld) {
    open_measure_and_pick_both_circles(world);
}

#[then("Measure reports center distance 15.198 mm")]
fn expect_center_distance_15198(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 15.198 mm");
}

#[then("the first center is (0.000, -36.678, -3.569) mm")]
fn expect_first_center_separated(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -36.678 Z -3.569 mm");
}

#[when("the user close Measure and press Control Y once")]
fn close_measure_and_redo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
}

#[then("Measure reports center distance 0.000 mm and curve distance 0.159 mm")]
fn expect_zero_center_and_curve_distance(world: &mut ApplicationWorld) {
    world.expect_measure("Center distance 0.000 mm");
    world.expect_measure("Minimum distance 0.159 mm");
}

#[then("the diameters 4.095 mm and 4.413 mm remain unchanged")]
fn expect_diameters_unchanged(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 4.095 mm");
    world.expect_measure("Diameter 4.413 mm");
}
