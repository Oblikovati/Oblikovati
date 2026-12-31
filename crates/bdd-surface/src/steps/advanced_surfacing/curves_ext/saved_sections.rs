// SPDX-License-Identifier: GPL-2.0-only
//! Contour sections that stay the same through a save, a close, and a reopen (#4405).
use super::section_curves::{given_curved_panel, make_sections_along_x, section_places};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                notes::{recall, remember},
                reopened_surfaces::edit_last_feature,
            },
            geometry_probe::{Point3, SAME_POINT_CM, body_edges},
            tool_picks::{accept, begin, new_features, pick_face_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then};

const SECTIONS: &str = "sections-before-save";
const LINE: &str = "contour-line-before-save";
const HEIGHT_CM: f64 = 1.5;
const ORIGIN: [(&str, &str); 3] = [
    ("Plane Origin X", "50 mm"),
    ("Plane Origin Y", "40 mm"),
    ("Plane Origin Z", "15 mm"),
];

#[given("a curved panel with sections perpendicular to X every 10 mm between -500 and 500 mm")]
fn given_regular_sections(world: &mut BddWorld) {
    given_curved_panel(world);
    make_sections_along_x(world, ["-500 mm", "500 mm"]);
    let places = section_places(world);
    assert!(places.len() >= 8, "sections of the full panel: {places:?}");
    remember(world, SECTIONS, &places);
}

#[then("the panel shows the same sections")]
fn then_same_sections(world: &mut BddWorld) {
    let (before, now) = (recall(world, SECTIONS), section_places(world));
    assert_same(&before, &now);
}

fn assert_same(before: &[f64], now: &[f64]) {
    let mut pairs = before.iter().zip(now);
    let is_same = pairs.all(|(a, b)| (a - b).abs() <= SAME_POINT_CM);
    assert!(
        before.len() == now.len() && is_same,
        "sections before the save {before:?}, after it {now:?}"
    );
}

fn assert_shown(world: &mut BddWorld, fields: &[(&str, &str)]) {
    for (field, value) in fields {
        reveal(world, field);
        expect::field_value(world, field, value);
    }
}

#[then("editing the sections shows direction X, step 10 mm and the range -500 to 500 mm")]
fn then_panel_shows_range(world: &mut BddWorld) {
    edit_last_feature(world);
    let range = [("Range Start", "-500 mm"), ("Range End", "500 mm")];
    assert_shown(world, &[("Direction Type", "X"), ("Step Size", "10 mm")]);
    assert_shown(world, &range);
}

#[given(
    "a surface with a Contour evaluation whose plane origin is 50 40 15 mm and whose plane normal is 0 0 1"
)]
fn given_contour_at_height(world: &mut BddWorld) {
    given_curved_panel(world);
    begin(world, "Contour");
    pick_face_near(world, "Surfaces", [4.5, 4.5, 2.0]);
    for (field, value) in ORIGIN {
        reveal(world, field);
        fill_field(world, field, value);
    }
    accept(world);
    let line = contour_line(world);
    remember(world, LINE, &line.concat());
}

/// The points of the contour lines, which all have the height of the plane.
fn contour_line(world: &BddWorld) -> Vec<Point3> {
    let made = new_features(world);
    let bodies = live_bodies(world).into_iter();
    let own = bodies.filter(|body| made.contains(&body.feature_name));
    let curves = own.flat_map(|body| body_edges(world, body, 9));
    let points: Vec<Point3> = curves.flatten().collect();
    assert!(!points.is_empty(), "expected a contour line, got none");
    let is_level = |at: &Point3| (at[2] - HEIGHT_CM).abs() <= SAME_POINT_CM;
    assert!(points.iter().all(is_level), "not at 15 mm: {points:?}");
    points
}

#[then("the surface still shows the contour line of that plane")]
fn then_same_contour_line(world: &mut BddWorld) {
    let now = contour_line(world).concat();
    assert_same(&recall(world, LINE), &now);
}

/// The panel gives the normal 0 0 1 as the direction Z.
#[then("editing the evaluation shows the same plane origin and plane normal")]
fn then_panel_shows_plane(world: &mut BddWorld) {
    edit_last_feature(world);
    assert_shown(world, &[("Direction Type", "Z")]);
    assert_shown(world, &ORIGIN);
}
