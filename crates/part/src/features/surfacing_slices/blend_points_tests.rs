// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{Fixture, fixture};

const POINTS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 2.0, 0.0],
    [6.0, 3.0, 1.0],
    [12.0, 0.0, 0.0],
];
/// 0.01 mm.
const SAME_SHAPE_CM: f64 = 1e-3;
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

fn part_with(args: Value) -> Fixture {
    let mut part = fixture();
    part.add("editPointCurve", args);
    part
}

fn last_id(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

fn curve(part: &Fixture) -> BlendPoints {
    part.doc.blend_points(last_id(part)).unwrap().unwrap()
}

/// The largest distance of a place on `a` to the curve `b`.
fn largest_gap(a: &BlendPoints, b: &BlendPoints) -> f64 {
    let places = a.stations().into_iter().map(|at| a.curve.eval(at));
    let gap = |at: [f64; 3]| b.nearest_to_line(at, DOWN).at;
    places.map(|at| dist(at, gap(at))).fold(0.0, f64::max)
}

fn change(part: &mut Fixture, args: Result<Value, String>) {
    part.edit_last(json!({ "args": args.unwrap() })).unwrap();
}

#[test]
fn an_inserted_point_keeps_the_shape_until_it_moves() {
    let mut part = part_with(json!({ "points": POINTS, "degree": 3 }));
    let before = curve(&part);
    let place = before.nearest_to_line([1.5, 1.2, 9.0], DOWN);
    change(&mut part, before.with_point_on_curve(&place));
    let after = curve(&part);
    assert_eq!(after.points().len(), 5);
    assert_eq!(after.points()[1], place.at);
    assert!(largest_gap(&before, &after) < SAME_SHAPE_CM);
    let mut moved = after.points().to_vec();
    moved[1][1] += 1.0;
    change(&mut part, Ok(json!({ "points": moved })));
    assert!(largest_gap(&curve(&part), &before) > 0.5);
}

#[test]
fn more_points_after_an_insertion_also_keep_the_shape() {
    let mut part = part_with(json!({ "points": POINTS, "degree": 3 }));
    let before = curve(&part);
    for x in [1.0, 5.0, 9.0] {
        let now = curve(&part);
        let place = now.nearest_to_line([x, 2.0, 9.0], DOWN);
        change(&mut part, now.with_point_on_curve(&place));
    }
    assert_eq!(curve(&part).points().len(), 7);
    assert!(largest_gap(&before, &curve(&part)) < SAME_SHAPE_CM);
}

#[test]
fn a_point_after_an_end_makes_the_curve_longer() {
    let mut part = part_with(json!({ "points": POINTS, "degree": 3 }));
    let args = curve(&part).with_point_after(3, [15.0, -2.0, 0.0]);
    assert_eq!(args.as_ref().unwrap()["knots"], Value::Null);
    change(&mut part, args);
    assert_eq!(curve(&part).points()[4], [15.0, -2.0, 0.0]);
    let place = curve(&part).nearest_to_line([1.0, 1.0, 9.0], DOWN);
    let args = curve(&part).with_point_on_curve(&place);
    change(&mut part, args);
    let args = curve(&part).with_point_after(0, [-2.0, 0.0, 0.0]);
    change(&mut part, args);
    let found = curve(&part);
    assert_eq!(
        (found.points().len(), found.points()[0]),
        (7, [-2.0, 0.0, 0.0])
    );
}

#[test]
fn only_an_end_can_have_a_point_after_it() {
    let part = part_with(json!({ "points": POINTS, "degree": 3 }));
    let cause = curve(&part)
        .with_point_after(1, [15.0, 0.0, 0.0])
        .unwrap_err();
    assert!(cause.contains("0 or 3 at an end, got 1"), "{cause}");
}

#[test]
fn a_curve_keeps_two_points() {
    let mut part = part_with(json!({ "points": POINTS[..3], "degree": 3 }));
    let args = curve(&part).without(&[1]);
    change(&mut part, args);
    assert_eq!(curve(&part).points(), [POINTS[0], POINTS[2]]);
    let cause = curve(&part).without(&[0]).unwrap_err();
    assert!(cause.contains("must keep 2 blend points, got 1"), "{cause}");
}

#[test]
fn an_insertion_that_would_change_the_shape_is_refused() {
    let part = part_with(json!({ "points": POINTS, "degree": 2 }));
    let place = curve(&part).nearest_to_line([1.0, 1.0, 9.0], DOWN);
    let cause = curve(&part).with_point_on_curve(&place).unwrap_err();
    assert!(cause.contains("this curve has the degree 2"), "{cause}");
    let part = part_with(json!({ "points": POINTS, "degree": 3 }));
    let place = curve(&part).nearest_to_line([3.0, 2.0, 9.0], DOWN);
    let cause = curve(&part).with_point_on_curve(&place).unwrap_err();
    assert!(cause.contains("already"), "{cause}");
}

#[test]
fn an_attached_end_stays_attached() {
    let mut part = part_with(json!({ "points": [[20, 0, 0], [30, 0, 0]], "degree": 1 }));
    let target = last_id(&part);
    let snap =
        json!({ "target": { "featureId": target }, "at": "param", "t": 0.25, "continuity": "g1" });
    part.add(
        "editPointCurve",
        json!({ "points": POINTS, "degree": 3, "endSnap": snap }),
    );
    let before = curve(&part);
    assert_eq!(before.points()[3], [22.5, 0.0, 0.0]);
    for refused in [
        before.with_point_after(3, [25.0, 0.0, 0.0]),
        before.without(&[3]),
    ] {
        let cause = refused.unwrap_err();
        assert!(
            cause.contains("the end of the curve is attached"),
            "{cause}"
        );
    }
    change(&mut part, before.without(&[1]));
    let after = curve(&part);
    assert_eq!(
        (after.points().len(), after.points()[2]),
        (3, [22.5, 0.0, 0.0])
    );
}

/// The ids of all features, as a view that shows everything gives them.
fn shown_curves(part: &Fixture) -> BlendCurves {
    let features = part.doc.features().features().iter();
    let ids = features.map(|feature| feature.id().0).collect();
    part.doc.blend_curves(&ids).unwrap()
}

#[test]
fn only_a_curve_through_points_has_blend_points() {
    let mut part = part_with(json!({ "points": POINTS, "degree": 3 }));
    let own = last_id(&part);
    part.add("cvCurve", json!({ "points": POINTS, "degree": 3 }));
    assert_eq!(part.doc.blend_points(last_id(&part)).unwrap(), None);
    let curves = shown_curves(&part);
    let points: Vec<_> = curves.points().collect();
    assert_eq!((points.len(), points[3]), (4, (own, 3, POINTS[3])));
}

#[test]
fn a_click_changes_the_nearest_curve_only_within_its_reach() {
    let mut part = part_with(json!({ "points": [[0, 0, 0], [8, 0, 0]], "degree": 3 }));
    part.add(
        "editPointCurve",
        json!({ "points": [[0, 5, 0], [8, 5, 0]], "degree": 3 }),
    );
    let (own, curves) = (last_id(&part), shown_curves(&part));
    let click = |at: [f64; 3], reach| {
        let gap = |place: [f64; 3]| (place[0] - at[0]).hypot(place[1] - at[1]);
        curves.inserted([[at[0], at[1], 9.0], DOWN], gap, reach)
    };
    let (feature, args) = click([4.0, 4.8, 0.0], 0.5).unwrap();
    assert_eq!(
        (feature, args["points"].as_array().unwrap().len()),
        (own, 3)
    );
    let cause = click([4.0, 4.0, 0.0], 0.5).unwrap_err();
    assert!(cause.contains("click on a blend curve"), "{cause}");
    let cause = curves.without(999, &[0]).unwrap_err();
    assert!(cause.contains("got the feature 999"), "{cause}");
    assert_eq!(
        curves.extended((own, 1), [9.0, 5.0, 0.0]).unwrap()["points"][2],
        json!([9.0, 5.0, 0.0])
    );
}
