// SPDX-License-Identifier: GPL-2.0-only
//! The cross-direction degree of a blend between two surfaces, and the rebuild of a surface
//! fillet whose input moves away and comes back (#4405).

use crate::{
    steps::advanced_surfacing::{
        domain_checks::{create_keypoint_line, live_feature_detail},
        drawn_marks::line_ink,
        edit_panel,
        geometry_probe::{
            Point3, edge_degree, edge_samples, edit_arguments, face_key, feature_body, feature_id,
        },
        ops::{
            fillet::add_fillet_on,
            fillet_checks::{MADE_SETS, assert_circular_sections},
        },
        shared::{add_named_feature, click_ui_widget},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::{Value, json};

const CROSS_BLEND: &str = "CrossBlend";
const KEPT_FILLET: &str = "KeptFillet";

/// Range of X, in cm, of the opening that the blend closes.
const OPENING: [f64; 2] = [10.0, 15.0];

fn flat_strip(x: [f64; 2], z: f64) -> Value {
    let middle = (x[0] + x[1]) / 2.0;
    let row = |y: f64| [x[0], middle, x[1]].map(|x| [x, y, z]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

/// Make a blend that joins two flat surfaces at different heights.
fn create_cross_blend(world: &mut BddWorld, continuity: &str) {
    let sides = [
        ("BlendSideA", [0.0, OPENING[0]], 0.0),
        ("BlendSideB", [OPENING[1], 25.0], 3.0),
    ];
    for (name, x, z) in sides {
        add_named_feature(world, "networkSurface", flat_strip(x, z), name);
    }
    let args = json!({
        "surfaceKeys": [face_key(world, "BlendSideA"), face_key(world, "BlendSideB")],
        "continuityA": continuity,
        "continuityB": continuity
    });
    add_named_feature(world, "bridgeSurface", args, CROSS_BLEND);
}

/// True when an edge goes from one side of the opening to the other side.
fn crosses_opening(ends: &[Point3]) -> bool {
    let at = |point: &Point3, x: f64| (point[0] - x).abs() <= 1e-3;
    let [near, far] = OPENING;
    let (first, last) = (&ends[0], &ends[ends.len() - 1]);
    (at(first, near) && at(last, far)) || (at(first, far) && at(last, near))
}

/// Degree of the two edges of the blend that go across the opening.
fn cross_degrees(world: &BddWorld) -> Vec<u64> {
    let count = feature_body(world, CROSS_BLEND)
        .edge_keys
        .map_or(0, |k| k.len());
    let crossing = (0..count).filter(|i| crosses_opening(&edge_samples(world, CROSS_BLEND, *i, 2)));
    let degrees: Vec<_> = crossing
        .map(|index| edge_degree(world, CROSS_BLEND, index))
        .collect();
    assert_eq!(degrees.len(), 2, "expected two edges across the opening");
    degrees
}

#[given("a two-sided blend between two surface edges is being previewed")]
fn given_two_sided_blend_previewed(world: &mut BddWorld) {
    create_cross_blend(world, "g1");
}

#[when(regex = r"^I set both sides to (G[23]) Curvature$")]
fn when_set_both_sides_continuity(world: &mut BddWorld, order: String) {
    for side in ["Continuity A", "Continuity B"] {
        edit_panel::set_choice(world, CROSS_BLEND, side, &order);
    }
}

#[then(regex = r"^the cross-direction degree (?:reported for|of) the result is at least (\d+)$")]
fn then_cross_degree_at_least(world: &mut BddWorld, least: u64) {
    let degrees = cross_degrees(world);
    assert!(
        degrees.iter().all(|degree| *degree >= least),
        "expected a cross-direction degree of {least} or more, got {degrees:?}"
    );
}

#[when("I build a blend surface with G2 continuity on both sides")]
fn when_build_blend_surface_g2(world: &mut BddWorld) {
    create_cross_blend(world, "g2");
}

#[when(regex = r"^I turn Explicit Control on and set degree (\d+)$")]
fn when_explicit_control_on_set_degree(world: &mut BddWorld, degree: u32) {
    edit_panel::open(world, CROSS_BLEND);
    for label in ["Explicit Control".to_owned(), format!("Degree {degree}")] {
        click_ui_widget(world, &label);
    }
    edit_panel::close_with(world, "OK");
}

#[then(regex = r"^the result is built with degree (\d+)$")]
fn then_result_built_with_degree(world: &mut BddWorld, expected: u64) {
    assert_eq!(
        cross_degrees(world),
        [expected; 2],
        "cross-direction degree"
    );
}

/// The four boundary lines of set B in the plane y = 0, moved by `away` cm from set A.
fn set_b_sides(away: f64) -> [(&'static str, [Point3; 2]); 4] {
    let corner = |x: f64, z: f64| [x, 0.0, z + away];
    let (near, far) = (corner(0.0, 0.0), corner(10.0, 10.0));
    let (near_end, far_start) = (corner(10.0, 0.0), corner(0.0, 10.0));
    [
        ("SetBC0", [near, near_end]),
        ("SetBC1", [far_start, far]),
        ("SetBD0", [near, far_start]),
        ("SetBD1", [near_end, far]),
    ]
}

/// Move the lines of set B. The surface and the fillet must follow.
fn move_set_b(world: &BddWorld, away: f64) {
    for (name, points) in set_b_sides(away) {
        edit_arguments(world, name, &json!({ "points": points }));
    }
}

#[given("a Surface Fillet feature built between two surfaces")]
fn given_fillet_between_two_surfaces(world: &mut BddWorld) {
    add_named_feature(
        world,
        "networkSurface",
        flat_strip([0.0, 10.0], 0.0),
        "SetA",
    );
    let sides = set_b_sides(0.0).map(|(name, [start, end])| {
        create_keypoint_line(world, name, start, end);
        json!({ "featureId": feature_id(world, name) })
    });
    let [c0, c1, d0, d1] = sides;
    let square = json!({ "c0": c0, "c1": c1, "d0": d0, "d1": d1 });
    add_named_feature(world, "square", square, "SetB");
    add_kept_fillet(world);
    assert_circular_sections(world, KEPT_FILLET, MADE_SETS, 0.8);
    assert_solid_contact_line(world);
}

/// The part of the contact line on set A that has ink.
fn contact_line_ink(world: &mut BddWorld) -> f64 {
    line_ink(world, [5.0, 0.8, 0.0])
}

fn assert_solid_contact_line(world: &mut BddWorld) {
    let ink = contact_line_ink(world);
    assert!(
        ink > 0.95,
        "expected a solid line, got ink in {ink} of the line"
    );
}

fn add_kept_fillet(world: &mut BddWorld) {
    let sets = (face_key(world, "SetA"), face_key(world, "SetB"));
    let args = json!({
        "radius": "8 mm", "sectionMode": "circular", "continuity": "g1", "trimType": "off"
    });
    add_fillet_on(world, sets, args, KEPT_FILLET);
}

#[when("I move one input so that the sets no longer intersect")]
fn when_move_input_no_intersection(world: &mut BddWorld) {
    move_set_b(world, 50.0);
}

#[then("the Surface Fillet keeps its last valid shape drawn dotted")]
fn then_fillet_keeps_last_valid_shape(world: &mut BddWorld) {
    let health = live_feature_detail(world, KEPT_FILLET).feature_info.health;
    assert!(!health.is_empty(), "expected a failed {KEPT_FILLET}");
    assert_circular_sections(world, KEPT_FILLET, MADE_SETS, 0.8);
    let ink = contact_line_ink(world);
    assert!(
        (0.15..0.8).contains(&ink),
        "expected a dotted line, got ink in {ink} of the line"
    );
}

#[when("I move the input back")]
fn when_move_input_back(world: &mut BddWorld) {
    move_set_b(world, 0.0);
}

#[then("the Surface Fillet rebuilds and the failed state clears")]
fn then_fillet_rebuilds_and_clears(world: &mut BddWorld) {
    let health = live_feature_detail(world, KEPT_FILLET).feature_info.health;
    assert_eq!(health, "", "expected {KEPT_FILLET} without a failure");
    assert_circular_sections(world, KEPT_FILLET, MADE_SETS, 0.8);
    assert_solid_contact_line(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_edge_from_side_to_side_crosses_the_opening() {
        let (near, far) = ([10.0, 0.0, 0.0], [15.0, 0.0, 3.0]);
        assert!(crosses_opening(&[near, far]) && crosses_opening(&[far, near]));
        assert!(!crosses_opening(&[near, [10.0, 10.0, 0.0]]));
    }
}
