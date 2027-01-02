// SPDX-License-Identifier: GPL-2.0-only
//! New Sketch Curve: a freehand stroke of the pointer, and the curve near it (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{look_down_at, pixel_of},
                notes::{recall, remember},
            },
            geometry_probe::{Point3, distance, edge_degree, edge_samples, points},
            tool_picks::{begin, made},
            tool_windows::fill_field,
        },
        expect::status,
        sketch3d::shared_live::status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_bdd_core::HeldDrag;

const TOOL: &str = "New Sketch Curve";
const STROKE: &str = "freehand stroke";
const MM_PER_CM: f64 = 10.0;
const PLACES: i32 = 60;
const LENGTH_CM: f64 = 4.0;
/// The tolerance that the panel starts with.
const FIRST_TOLERANCE_MM: f64 = 1.0;
/// The places of the result are so near to each other that they add less than this.
const SAMPLING_MM: f64 = 0.01;

#[given("an empty part is open and New Sketch Curve is active")]
fn given_sketch_curve_runs(world: &mut BddWorld) {
    begin(world, TOOL);
}

#[given("Tolerance 0.5 mm")]
fn given_stroke_tolerance(world: &mut BddWorld) {
    begin(world, TOOL);
    fill_field(world, "Tolerance", "0.5");
}

#[when("I draw a freehand S-shaped stroke")]
fn when_draw_s_stroke(world: &mut BddWorld) {
    let turn = std::f64::consts::TAU / LENGTH_CM;
    draw(world, |x| 0.3 * (turn * x).sin());
}

#[when("I draw a freehand stroke")]
fn when_draw_stroke(world: &mut BddWorld) {
    let turn = std::f64::consts::PI / LENGTH_CM;
    draw(world, |x| 0.8 * (turn * x).sin());
}

/// Draw with the left button, and note the places of the model below the pixels of the stroke.
fn draw(world: &mut BddWorld, height: impl Fn(f64) -> f64) {
    // The panel of the tool covers the left part of the view, and a press on it draws nothing.
    look_down_at(world, [0.0; 3]);
    let place = |step: i32| {
        let x = LENGTH_CM * f64::from(step) / f64::from(PLACES);
        pixel_of(world, [x, height(x), 0.0])
    };
    let way: Vec<[i16; 2]> = (0..=PLACES).map(place).collect();
    let [left, right] = [0.0, LENGTH_CM].map(|x| pixel_of(world, [x, 0.0, 0.0]));
    let scale = LENGTH_CM / f64::from(right[0] - left[0]);
    let drawn: Vec<f64> = way
        .iter()
        .flat_map(|at| {
            let x = f64::from(at[0] - left[0]) * scale;
            [x, f64::from(left[1] - at[1]) * scale, 0.0]
        })
        .collect();
    remember(world, STROKE, &drawn);
    let pen = HeldDrag {
        button: 1,
        keys: &[],
    };
    let drag = world.drag_along(pen, way[0], &way[1..]);
    drag.unwrap_or_else(|e| panic!("freehand stroke: {e}"));
    world.settle_input();
    status(world, &["mm from the stroke"]);
}

/// Largest distance in mm from a place of the stroke to the new curve.
fn largest_gap(world: &mut BddWorld, curve: &str) -> f64 {
    let stroke = points(Some(recall(world, STROKE)));
    let drawn = edge_samples(world, curve, 0, 2001);
    let nearest = |at: &Point3| {
        let gaps = drawn.iter().map(|other| distance(*at, *other));
        gaps.fold(f64::INFINITY, f64::min)
    };
    stroke.iter().map(nearest).fold(0.0, f64::max) * MM_PER_CM
}

/// A pixel has a size, thus the places of the stroke are known to half a pixel.
fn half_pixel_mm(world: &BddWorld) -> f64 {
    let [left, right] = [0.0, LENGTH_CM].map(|x| pixel_of(world, [x, 0.0, 0.0]));
    0.5 * LENGTH_CM * MM_PER_CM / f64::from(right[0] - left[0])
}

fn assert_near(world: &mut BddWorld, tolerance: f64) -> String {
    let curve = made(world);
    let gap = largest_gap(world, &curve);
    let limit = tolerance + half_pixel_mm(world) + SAMPLING_MM;
    let status = status_text(world);
    assert!(
        gap <= limit,
        "{curve}: {gap} mm from the stroke, {status:?}"
    );
    curve
}

/// One edge of degree 3 with at most two spans has no corner.
#[then("a smooth NURBS curve that follows the stroke is created")]
fn then_curve_follows(world: &mut BddWorld) {
    let curve = assert_near(world, FIRST_TOLERANCE_MM);
    assert_eq!(edge_degree(world, &curve, 0), 3, "{curve}: degree");
}

#[then("the fitted curve deviates no more than 0.5 mm from the projected samples")]
fn then_curve_is_in_tolerance(world: &mut BddWorld) {
    assert_near(world, 0.5);
}
