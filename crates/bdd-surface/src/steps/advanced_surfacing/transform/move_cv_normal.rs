// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Move CV Normal: a CV is picked in the view, the pointer or a typed number moves it, and
//! the CVs of the result are read (#4405).

use super::known_patch::{cvs, flat_patch, keep_cvs, motions, on_surface};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                drawn_panels::pixel_of,
                notes::{recall, remember},
            },
            geometry_probe::{Point3, body_edges, distance, edge_key, face_key, gaps, largest},
            nav_pick::view_pick::{assert_points_picked, pick_place_with},
            shared::{add_named_feature, submit_line},
            tool_picks::begin,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const TOOL: &str = "Surface.MoveCvNormal";
const PICKED: &str = "move-cv-normal-picked";
/// The usual sensitivity of the panel: this number of pixels is 1 mm.
const PIXELS_IN_MM: f64 = 40.0;
/// Largest distance in cm between two readings of one place.
const SAME_CM: f64 = 1e-6; // tol:display
/// Largest distance in cm between the surface and the boundary of its trim.
const FOLLOW_CM: f64 = 1e-3; // tol:display
/// The circle in cm that trims the patch of 6 cm by 6 cm.
const CENTRE: Point3 = [3.0, 3.0, 0.0];
const RADIUS: f64 = 2.5;
/// Largest distance in cm between the circle and the spline that the trim makes from it. A natural
/// side of the patch is more than 0.5 cm away from the circle.
const ROUND_CM: f64 = 0.01; // tol:display

/// Pick the CV in the second row and the second column, which is not on a side of the patch.
fn pick_inner_cv(world: &mut BddWorld) {
    keep_cvs(world);
    let (places, width) = cvs(world);
    let at = places[width + 1];
    remember(world, PICKED, &at);
    pick_place_with(world, "Pick CV", at);
    assert_points_picked(world, &[at], &[]);
}

#[given("a picked CV")]
fn given_picked_cv(world: &mut BddWorld) {
    flat_patch(world, 4, 2.0, [0.0; 3]);
    pick_inner_cv(world);
}

#[given("a CV of a trimmed patch is picked")]
fn given_cv_of_trimmed_patch(world: &mut BddWorld) {
    let lines = [0.0, 2.0, 4.0, 6.0];
    let grid = lines.map(|y| lines.map(|x| [x, y, 0.0]));
    add_named_feature(
        world,
        "networkSurface",
        json!({ "uCurves": grid }),
        "TrimSource",
    );
    let circle = json!({ "shape": "circle", "points": [CENTRE], "radius": format!("{RADIUS} cm") });
    add_named_feature(world, "keypointCurve", circle, "TrimCircle");
    let args = json!({
        "targetFaceKey": face_key(world, "TrimSource"),
        "toolRef": edge_key(world, "TrimCircle", 0),
        "trimMode": "keepInside"
    });
    add_named_feature(world, "trim", args, "RoundPatch");
    pick_inner_cv(world);
}

/// The left button moves along the normal, and a way to the right is up.
#[when(regex = r"^I move it (\d+(?:\.\d+)?) mm along the normal$")]
fn when_drag_along_normal(world: &mut BddWorld, step_mm: f64) {
    begin(world, TOOL);
    let from = pixel_of(world, CENTRE);
    let to = [from[0] + (step_mm * PIXELS_IN_MM).round() as i16, from[1]];
    let dragged = world.drag_between(from, to, 8);
    dragged.unwrap_or_else(|e| panic!("drag from {from:?} to {to:?}: {e}"));
    world.settle_input();
    expect::status(world, &["Move CV Normal: 1 moved"]);
}

#[when(regex = r"^I type (\d+(?:\.\d+)?)$")]
fn when_type_step(world: &mut BddWorld, typed: String) {
    begin(world, TOOL);
    submit_line(world, &typed);
}

#[then(regex = r"^it moves (\d+(?:\.\d+)?) mm along its normal$")]
fn then_only_picked_cv_moved(world: &mut BddWorld, step_mm: f64) {
    let picked = recall(world, PICKED);
    for motion in motions(world) {
        let is_picked = gaps(&[motion.start], &[[picked[0], picked[1], picked[2]]])[0] < SAME_CM;
        let height = if is_picked { step_mm / 10.0 } else { 0.0 };
        let error = distance(motion.by, [0.0, 0.0, height]);
        assert!(error < SAME_CM, "expected {height} cm up, got {motion:?}");
    }
}

/// The normal of the flat patch is Z, thus the boundary stays above its circle.
#[then("the surface bulges locally and the trim boundary follows the surface")]
fn then_boundary_follows(world: &mut BddWorld) {
    then_only_picked_cv_moved(world, 3.0);
    let mut bodies = live_bodies(world).into_iter();
    let body = bodies.find(|body| body.faces > 0).expect("the surface");
    let boundary = body_edges(world, body, 17).concat();
    assert!(!boundary.is_empty(), "expected the boundary of the trim");
    let gap = largest(&gaps(&boundary, &on_surface(world, &boundary)));
    assert!(gap <= FOLLOW_CM, "the boundary is {gap} cm off the surface");
    for [x, y, z] in boundary {
        let radius = (x - CENTRE[0]).hypot(y - CENTRE[1]);
        assert!(
            (radius - RADIUS).abs() <= ROUND_CM && z > FOLLOW_CM,
            "expected a place above the circle, got {:?}",
            [x, y, z]
        );
    }
}
