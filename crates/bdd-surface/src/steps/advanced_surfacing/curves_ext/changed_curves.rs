// SPDX-License-Identifier: GPL-2.0-only
//! Stretch, Curve Section and Duplicate Curve through their panels, with a check of the places of
//! the new curves (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{collections::add_centred_patch, drawn_panels::look_down_at},
            domain_checks::create_keypoint_line,
            edit_panel::{set_open_choice, show_field},
            geometry_probe::{
                Point3, SAME_POINT_CM, body_edges, cubic_point, distance, edge_samples,
                feature_body, gaps, largest,
            },
            nav_pick::view_pick::drag_places,
            shared::{click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, new_features, pick_at, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const PATCH: &str = "PatchEditB";
/// The control points of the curve with the handles (cm).
const ARCH: [Point3; 4] = [[0.0; 3], [3.0, 2.5, 0.0], [7.0, 2.5, 0.0], [10.0, 0.0, 0.0]];
const ARCH_NAME: &str = "StretchArch";
const LINE: &str = "StretchLine";
/// A drag ends at a whole pixel, and one pixel shows less than this length (cm).
const PIXEL_CM: f64 = 0.1;
/// Each curve crosses the YZ plane. The curves are at these places along Y (cm).
const ROWS: [f64; 3] = [-3.0, 0.0, 3.0];
const SECTIONED: [&str; 3] = ["Sectioned1", "Sectioned2", "Sectioned3"];
/// The inner curve is at this place along X, on a tenth of the width of the surface (cm).
const INNER_X: f64 = 1.2;
/// Centre and radius of the hole (cm).
const HOLE: (Point3, f64) = ([5.0, 5.0, 0.0], 2.0);

#[given("a curve with stretch handles at both ends")]
fn given_curve_with_stretch_handles(world: &mut BddWorld) {
    create_cv_curve(world, ARCH_NAME, &ARCH);
}

#[given("a straight 10 mm curve from 0 0 0 to 10 0 0")]
fn given_straight_10mm_curve(world: &mut BddWorld) {
    create_keypoint_line(world, LINE, [0.0; 3], [1.0, 0.0, 0.0]);
}

#[when("I drag one end handle outward by 10 mm")]
fn when_drag_handle_outward(world: &mut BddWorld) {
    drag_stretched_end(world, ARCH[3], [11.0, 0.0, 0.0]);
}

#[when("I drag the end at 10 0 0 to 20 0 0")]
fn when_drag_line_end_to_20(world: &mut BddWorld) {
    drag_stretched_end(world, [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
}

/// Start Stretch as a user does, and drag the end of a curve. A new end that comes from the wire
/// would show nothing about the tool.
fn drag_stretched_end(world: &mut BddWorld, from: Point3, to: Point3) {
    begin(world, "Stretch");
    look_down_at(world, from);
    drag_places(world, from, to);
    expect::field_value(world, "Moved End", "End");
    accept(world);
}

#[then("the curve becomes longer and its shape is scaled smoothly along its length")]
fn then_arch_is_scaled(world: &mut BddWorld) {
    let before = (0..=10).map(|i| cubic_point(&ARCH, f64::from(i) / 10.0));
    assert_scaled(world, &before.collect::<Vec<_>>(), [11.0, 0.0, 0.0]);
    assert_eq!(live_bodies(world).len(), 1, "the curve changes in place");
}

#[then("the curve runs from 0 0 0 to 20 0 0 and keeps its shape scaled")]
fn then_line_is_scaled_to_20(world: &mut BddWorld) {
    let before = (0..=10).map(|i| [f64::from(i) * 0.1, 0.0, 0.0]);
    assert_scaled(world, &before.collect::<Vec<_>>(), [2.0, 0.0, 0.0]);
}

/// The new curve starts at the same place, its end is at `end`, and the distance between each two
/// places has one factor.
fn assert_scaled(world: &BddWorld, before: &[Point3], end: Point3) {
    let after = edge_samples(world, &made(world), 0, before.len());
    let last = before.len() - 1;
    let ends = [distance(after[0], before[0]), distance(after[last], end)];
    assert!(
        ends[0] <= SAME_POINT_CM && ends[1] <= PIXEL_CM,
        "{ends:?} cm from the ends, {after:?}"
    );
    let chord = |places: &[Point3]| distance(places[0], places[last]);
    let factor = chord(&after) / chord(before);
    let steps = before.windows(2).zip(after.windows(2));
    let errors = steps.map(|(a, b)| (distance(a[0], a[1]) * factor - distance(b[0], b[1])).abs());
    let errors: Vec<f64> = errors.collect();
    assert!(largest(&errors) <= SAME_POINT_CM, "{factor}: {errors:?} cm");
}

/// The control points of the sectioned curve at the place `y` along Y.
fn sectioned(y: f64) -> [Point3; 4] {
    [
        [-4.0, y, 0.0],
        [-1.0, y + 1.0, 0.0],
        [2.0, y - 1.0, 0.0],
        [6.0, y, 0.0],
    ]
}

#[given("several curves crossing a construction plane")]
fn given_curves_across_plane(world: &mut BddWorld) {
    for (name, y) in SECTIONED.into_iter().zip(ROWS) {
        create_cv_curve(world, name, &sectioned(y));
    }
}

#[given("three curves and Sectioning Mode Segment with Parameter Count 3")]
fn given_curves_and_count_3(world: &mut BddWorld) {
    given_curves_across_plane(world);
    begin(world, "Curve Section");
    set_open_choice(world, "Sectioning Mode", "Segment");
    set_open_choice(world, "Sectioning Criterion", "Parameter");
    show_field(world, "Count");
    fill_field(world, "Count", "3");
}

fn pick_sectioned(world: &mut BddWorld) {
    show_field(world, "Curves");
    for y in ROWS {
        pick_edge_near(world, "Curves", cubic_point(&sectioned(y), 0.3));
    }
}

#[when("I section them at the plane")]
fn when_section_at_plane(world: &mut BddWorld) {
    begin(world, "Curve Section");
    pick_sectioned(world);
    show_field(world, "Plane");
    let pressed = world.click_widget_with_role("Plane", "button");
    pressed.expect("the selection of the plane");
    click_ui_widget(world, "YZ Plane");
    accept(world);
}

/// The tool takes the curves in its panel, and OK is the Go of the captured window.
#[when("I click Go and pick the curves")]
fn when_pick_curves_and_go(world: &mut BddWorld) {
    pick_sectioned(world);
    accept(world);
}

/// The pieces of each new feature: start, middle and end of each one.
fn new_pieces(world: &BddWorld) -> Vec<Vec<Vec<Point3>>> {
    let names = new_features(world);
    assert_eq!(names.len(), ROWS.len(), "features of the curves: {names:?}");
    assert_eq!(live_bodies(world).len(), ROWS.len(), "no source stays");
    let pieces = |name: &String| body_edges(world, feature_body(world, name), 3);
    names.iter().map(pieces).collect()
}

/// The default side is the one of the start of the curve.
#[then("each curve is split or trimmed where it crosses the plane")]
fn then_trimmed_at_plane(world: &mut BddWorld) {
    for (pieces, y) in new_pieces(world).iter().zip(ROWS) {
        let [piece] = &pieces[..] else {
            panic!("expected one piece of a trimmed curve, got {pieces:?}");
        };
        let start = distance(piece[0], sectioned(y)[0]);
        let on_plane = piece[2][0].abs();
        assert!(
            start <= SAME_POINT_CM && on_plane <= SAME_POINT_CM && piece[1][0] < 0.0,
            "expected the part from X = -4 cm to X = 0, got {piece:?}"
        );
    }
}

#[then("each curve is split into four pieces at 0.25, 0.5 and 0.75")]
fn then_four_pieces(world: &mut BddWorld) {
    for (pieces, y) in new_pieces(world).iter().zip(ROWS) {
        let curve = sectioned(y);
        let mut read: Vec<Point3> = pieces.iter().flatten().copied().collect();
        read.sort_by(|a, b| a[0].total_cmp(&b[0]));
        // Each cut is the end of one piece and the start of the next one.
        let places = (0..4).flat_map(|piece| [0.0, 0.5, 1.0].map(|at| f64::from(piece) + at));
        let wanted: Vec<Point3> = places.map(|at| cubic_point(&curve, at / 4.0)).collect();
        assert_eq!(read.len(), wanted.len(), "places of four pieces");
        let gap = largest(&gaps(&read, &wanted));
        assert!(gap <= SAME_POINT_CM, "{gap} cm: {read:?}");
    }
}

/// The picks of a surface are its faces, thus the next step picks the inner curve in the tool.
#[given("a surface with an isoparm selected")]
fn given_surface_for_isoparm(world: &mut BddWorld) {
    add_centred_patch(world, PATCH);
}

#[when("I duplicate the isoparm")]
fn when_duplicate_isoparm(world: &mut BddWorld) {
    duplicate_at(world, [INNER_X, 0.3, 0.0]);
}

#[when("I duplicate the hole edge")]
fn when_duplicate_hole_edge(world: &mut BddWorld) {
    duplicate_at(world, [HOLE.0[0] + HOLE.1, HOLE.0[1], 0.0]);
}

fn duplicate_at(world: &mut BddWorld, place: Point3) {
    begin(world, "Duplicate Curve");
    pick_at(world, "Curves", place);
    accept(world);
}

#[then("a new free 3D curve coincides with the isoparm")]
fn then_copy_is_on_isoparm(world: &mut BddWorld) {
    let copy = made(world);
    let wanted = [-6.0, 0.0, 6.0].map(|y| [INNER_X, y, 0.0]);
    let read = edge_samples(world, &copy, 0, 3);
    let gap = largest(&gaps(&read, &wanted));
    assert!(gap <= SAME_POINT_CM, "{gap} cm from the isoparm: {read:?}");
    assert_eq!(feature_body(world, &copy).faces, 0, "a free curve");
}

#[then("the new free curve is the circle, not the natural boundary")]
fn then_copy_is_hole(world: &mut BddWorld) {
    let copy = made(world);
    let read = edge_samples(world, &copy, 0, 9);
    let errors: Vec<f64> = read
        .iter()
        .map(|at| (distance(*at, HOLE.0) - HOLE.1).abs())
        .collect();
    assert!(largest(&errors) <= SAME_POINT_CM, "{errors:?} cm: {read:?}");
    let is_full = distance(read[0], read[8]) <= SAME_POINT_CM
        && (distance(read[0], read[4]) - 2.0 * HOLE.1).abs() <= SAME_POINT_CM;
    assert!(is_full, "expected a full circle, got {read:?}");
    assert_eq!(feature_body(world, &copy).faces, 0, "a free curve");
}
