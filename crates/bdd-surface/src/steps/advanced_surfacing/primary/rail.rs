// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the rail surface (#4405). Each one uses the panel and measures the surface.

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        domain_checks::create_keypoint_line,
        edit_panel,
        geometry_probe::{
            Point3, body_edges, distance, edge_key, edge_samples, feature_body, nearest_on_surface,
        },
        joints::assert_curvature_with_others,
        shared::{add_named_feature, assert_live_ui_text, click_ui_widget, create_cv_curve},
        tool_picks::{accept, begin, edge_near, made, pick_at, pick_edge_near},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const RAIL: &str = "Surface.Rail";
const CURVES: &str = "Generation Curves";
const FIRST: &str = "First Rail";
const SECOND: &str = "Second Rail";
/// Largest distance in cm from a curve to the surface that must contain it.
const ON_SURFACE_CM: f64 = 2e-3;
/// Middles in cm of the curves of `rail-gen-curves.opd`.
const G1: Point3 = [0.0, 5.0, 1.3125];
const G2: Point3 = [10.0, 5.0, 1.3125];
const R1: Point3 = [5.0, 0.0, 1.5];
const R2: Point3 = [5.0, 10.0, 2.25];
/// The rail surface that has an edge of a patch as its first rail.
const JOINED: &str = "JoinedRail1";
const JOINED_PATCH: &str = "AdjacentPatch1";

#[given("Rail is active with 1 generation curve and 1 rail")]
#[given("Rail is active with 2+ generation curves and 2 rails")]
fn given_rail_active(world: &mut BddWorld) {
    begin(world, RAIL);
}

#[when("I select generation curve G1 and then rail R1")]
fn when_select_g1_then_r1(world: &mut BddWorld) {
    pick_at(world, CURVES, G1);
    pick_at(world, FIRST, R1);
    accept(world);
}

/// The surface has G1 and R1, and at the other end of R1 it has a curve with the size of G1.
#[then("a surface sweeps G1 along R1")]
fn then_surface_sweeps_g1_along_r1(world: &mut BddWorld) {
    let name = made(world);
    let first = edge_near(world, G1);
    assert_contains(world, &name, &[first.clone(), edge_near(world, R1)]);
    let edges = body_edges(world, feature_body(world, &name), 9);
    let wanted = distance(first[0], first[8]);
    let is_moved = |edge: &Vec<Point3>| {
        let at_end = [edge[0], edge[8]].map(|place| distance(place, [10.0, 0.0, 0.0]));
        at_end.into_iter().any(|gap| gap <= ON_SURFACE_CM)
            && (distance(edge[0], edge[8]) - wanted).abs() <= ON_SURFACE_CM
            && distance(edge[4], first[4]) > 1.0
    };
    assert!(edges.iter().any(is_moved), "no moved G1 in {edges:?}");
}

/// Each curve of `curves` is on the surface of the feature `name`.
fn assert_contains(world: &BddWorld, name: &str, curves: &[Vec<Point3>]) {
    for curve in curves {
        let (gap, _) = nearest_on_surface(world, name, curve);
        assert!(gap <= ON_SURFACE_CM, "{name:?}: {gap} cm from {curve:?}");
    }
}

#[when("I select G1 then G2, confirm the generation set, and select rails R1 and R2")]
fn when_select_g1_g2_r1_r2(world: &mut BddWorld) {
    for (field, at) in [(CURVES, G1), (CURVES, G2), (FIRST, R1), (SECOND, R2)] {
        pick_at(world, field, at);
    }
    accept(world);
}

#[then("the surface blends from G1 to G2 while following both rails")]
fn then_surface_blends_g1_to_g2_following_rails(world: &mut BddWorld) {
    let name = made(world);
    let curves = [G1, G2, R1, R2].map(|middle| edge_near(world, middle));
    assert_contains(world, &name, &curves);
}

/// The first rail is the edge of an arched patch at Y = 0. The surface has only G0 there.
#[given("a bi-rail surface whose primary rail is an edge of an existing patch")]
fn given_birail_with_adjacent_patch(world: &mut BddWorld) {
    let row = |y: f64| {
        let z = -0.1 * y * y;
        [
            [0.0, y, z],
            [3.0, y, z + 0.4],
            [6.0, y, z + 0.4],
            [9.0, y, z],
        ]
    };
    let rows = json!({ "uCurves": ([0.0, 1.0, 2.0, 3.0].map(row)) });
    add_named_feature(world, "networkSurface", rows, JOINED_PATCH);
    for (name, x) in [("JoinedStart", 0.0), ("JoinedEnd", 9.0)] {
        let across = [
            [x, 0.0, 0.0],
            [x, -1.0, 0.5],
            [x, -3.0, 0.5],
            [x, -4.0, 0.0],
        ];
        create_cv_curve(world, name, &across);
    }
    let far = [0.0, 3.0, 6.0, 9.0].map(|x| [x, -4.0, 0.0]);
    create_cv_curve(world, "JoinedFar", &far);
    let key = |name: &str, index| json!({ "referenceKey": edge_key(world, name, index) });
    let args = json!({
        "profile": key("JoinedStart", 0), "moreProfiles": [key("JoinedEnd", 0)],
        "rail1": key(JOINED_PATCH, joined_edge(world)), "rail2": key("JoinedFar", 0),
    });
    add_named_feature(world, "rail", args, JOINED);
}

/// The edge of the patch at Y = 0.
fn joined_edge(world: &BddWorld) -> usize {
    let is_joined = |index: &usize| {
        let places = edge_samples(world, JOINED_PATCH, *index, 3);
        places.iter().all(|at| at[1].abs() <= ON_SURFACE_CM)
    };
    (0..4).find(is_joined).expect("an edge at Y = 0")
}

#[when("I set that boundary's continuity to G2 Curvature in the continuity table")]
fn when_set_rail_boundary_g2(world: &mut BddWorld) {
    edit_panel::set_choice(world, JOINED, "First Rail Continuity", "G2 Curvature");
}

#[then("the continuity check on that boundary reports curvature continuity")]
fn then_rail_continuity_reports_g2(world: &mut BddWorld) {
    let kept = ["JoinedStart", "JoinedEnd", "JoinedFar"];
    // The curvature at the first rail can change the inner part of the two end curves.
    let ends = kept.map(|name| edge_samples(world, name, 0, 2));
    assert_contains(world, JOINED, &ends);
    assert_contains(world, JOINED, &[edge_samples(world, "JoinedFar", 0, 9)]);
    assert_curvature_with_others(world, JOINED, 1);
}

#[when("I select a generation curve that does not touch the selected rail")]
fn when_select_non_intersecting_gen_curve(world: &mut BddWorld) {
    // The nearest places of the two lines are 3 cm away from each other.
    let lines: [(&str, [Point3; 2]); 2] = [
        (CURVES, [[0.0, 0.0, 0.0], [0.0, 5.0, 0.0]]),
        (FIRST, [[3.0, 0.0, 0.0], [9.0, 0.0, 0.0]]),
    ];
    for (name, [from, to]) in lines {
        create_keypoint_line(world, name, from, to);
    }
    // The tool starts again, because the curves are new.
    begin(world, RAIL);
    for (slot, [from, to]) in lines {
        let middle = [0, 1, 2].map(|axis| 0.5 * (from[axis] + to[axis]));
        pick_edge_near(world, slot, middle);
    }
    click_ui_widget(world, "OK");
}

#[then("no surface is created")]
fn then_no_surface_created(world: &mut BddWorld) {
    // A curve is a body without a face.
    let mut bodies = live_bodies(world);
    bodies.retain(|body| body.face_keys.as_ref().is_some_and(|keys| !keys.is_empty()));
    assert!(bodies.is_empty(), "expected no surface, got {bodies:?}");
}

#[then("the prompt states that the generation curve and rail must intersect")]
fn then_prompt_states_intersect(world: &mut BddWorld) {
    assert_live_ui_text(world, "intersect");
}

/// Two curves have an order in each direction of the rail, thus only three can be out of order.
#[given("generation curves picked out of order along the rail")]
fn given_generation_curves_out_of_order(world: &mut BddWorld) {
    let picked = [("GenA", 0.0), ("GenC", 10.0), ("GenB", 5.0)];
    for (name, x) in picked {
        create_keypoint_line(world, name, [x, 0.0, 0.0], [x, 6.0, 0.0]);
    }
    create_keypoint_line(world, "OrderRail", [0.0; 3], [10.0, 0.0, 0.0]);
    begin(world, RAIL);
    for (_, x) in picked {
        pick_edge_near(world, CURVES, [x, 3.0, 0.0]);
    }
    pick_edge_near(world, FIRST, [2.5, 0.0, 0.0]);
    click_ui_widget(world, "OK");
}

#[then("the failure names the out-of-order curves")]
fn then_failure_names_out_of_order_curves(world: &mut BddWorld) {
    assert_live_ui_text(world, "curve 3 must come after curve 2");
    then_no_surface_created(world);
}
