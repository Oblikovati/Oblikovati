// SPDX-License-Identifier: GPL-2.0-only
//! Curve Planarize through its panel, with a check of the points of the flat curve (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            edit_panel::set_open_choice,
            geometry_probe::{Point3, SAME_POINT_CM, dot, edge_poles, minus},
            shared::{assert_live_ui_text, click_ui_widget, create_cv_curve},
            surfaces_ext::faces::face_count,
            tool_picks::{
                accept, assert_nothing_made, begin, made, pick_edge_near, pick_from_corner,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const PLANARIZE: &str = "Curve Planarize";
const SET_PLANAR: &str = "Surface.BoundaryPatch";
/// The control points of a closed curve, at most 2 mm from each other in height.
const NEARLY_FLAT: [Point3; 6] = [
    [2.0, 0.0, 0.0],
    [4.0, 4.0, 0.1],
    [8.0, 4.0, -0.1],
    [10.0, 0.0, 0.1],
    [6.0, -4.0, -0.1],
    [2.0, 0.0, 0.0],
];
const UPRIGHT: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 2.0],
    [0.0, 0.0, 4.0],
    [0.0, 0.0, 6.0],
];
/// The place on the closed curve that the steps click.
const ON_CURVE: Point3 = [8.0, 3.0, 0.0];

#[given("a closed curve whose CVs are slightly out of plane")]
fn given_nearly_flat_loop(world: &mut BddWorld) {
    create_cv_curve(world, "NearlyFlat", &NEARLY_FLAT);
    let height = height_over_plane(&edge_poles(world, "NearlyFlat", 0));
    assert!(height > 0.05, "a curve that is not flat, got {height} cm");
}

#[given("a straight line along Z and Principal Plane XY")]
fn given_upright_line(world: &mut BddWorld) {
    create_cv_curve(world, "Upright", &UPRIGHT);
}

/// Without its source, the flat curve is the only one that Set Planar can take.
#[when("I planarize it")]
fn when_planarize(world: &mut BddWorld) {
    begin(world, PLANARIZE);
    pick_edge_near(world, "Curve", ON_CURVE);
    click_ui_widget(world, "Keep Originals");
    accept(world);
}

#[when("I planarize with Axis projection")]
fn when_planarize_along_axis(world: &mut BddWorld) {
    begin(world, PLANARIZE);
    pick_from_corner(world, "Curve", [0.0, 0.0, 3.0]);
    set_open_choice(world, "Default Projection Plane", "Axis");
    expect::field_value(world, "Principal Plane", "XY");
    for plane in ["YZ", "XZ", "XY"] {
        set_open_choice(world, "Principal Plane", plane);
    }
    click_ui_widget(world, "OK");
}

#[then("all its CVs lie in one plane")]
fn then_points_in_one_plane(world: &mut BddWorld) {
    let flat = made(world);
    let height = height_over_plane(&edge_poles(world, &flat, 0));
    assert!(height < SAME_POINT_CM, "{flat:?} is {height} cm from flat");
    assert_eq!(live_bodies(world).len(), 1, "the flat curve and no source");
}

#[then("the curve can then be used by Set Planar")]
fn then_set_planar_takes_curve(world: &mut BddWorld) {
    begin(world, SET_PLANAR);
    pick_edge_near(world, "Edges or Profile", ON_CURVE);
    accept(world);
    let planar = made(world);
    assert_eq!(face_count(world, &planar), 1, "surfaces of {planar:?}");
}

#[then(regex = r#"^nothing changes and the prompt reads "([^"]+)"$"#)]
fn then_nothing_changes(world: &mut BddWorld, expected: String) {
    assert_live_ui_text(world, &expected);
    assert_nothing_made(world);
}

/// The largest distance of a point from the plane through the first point and the two directions
/// from there that have the largest area.
fn height_over_plane(points: &[Point3]) -> f64 {
    let sides: Vec<Point3> = points.iter().map(|&at| minus(at, points[0])).collect();
    let pairs = sides
        .iter()
        .flat_map(|&a| sides.iter().map(move |&b| cross(a, b)));
    let normal = pairs.max_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)));
    let normal = normal.expect("points of a curve");
    let size = dot(normal, normal).sqrt();
    assert!(size > 0.0, "the points are on one line: {points:?}");
    let heights = sides.iter().map(|&side| dot(side, normal).abs() / size);
    heights.fold(0.0, f64::max)
}

fn cross(a: Point3, b: Point3) -> Point3 {
    let at = |i: usize, j: usize| a[i] * b[j] - a[j] * b[i];
    [at(1, 2), at(2, 0), at(0, 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_tells_whether_points_are_flat() {
        let mut points = vec![[0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [1.0, 1.0, 0.0]];
        assert_eq!(height_over_plane(&points), 0.0);
        points[3][2] = 0.5;
        assert!(height_over_plane(&points) > 0.1);
    }
}
