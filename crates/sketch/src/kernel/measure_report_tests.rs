// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const FLAT: SketchEntityId = SketchEntityId(1);
const STEEP: SketchEntityId = SketchEntityId(2);
const FAR: SketchEntityId = SketchEntityId(3);
const CIRCLE: SketchEntityId = SketchEntityId(5);
const SMALL: SketchEntityId = SketchEntityId(6);
const ARC: SketchEntityId = SketchEntityId(7);

/// The lines 1 and 2 have a common end at the origin and an angle of 45 degrees.
fn shapes() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let points = [
        (10, [0.0, 0.0]),
        (11, [4.0, 0.0]),
        (21, [-2.0, 2.0]),
        (30, [0.0, -3.0]),
        (31, [4.0, -3.0]),
        (50, [10.0, 0.0]),
        (60, [10.0, 5.0]),
        (70, [0.0, 10.0]),
        (71, [1.0, 10.0]),
        (72, [0.0, 11.0]),
    ];
    for (id, at) in points {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    for (line, ends) in [(FLAT, [10, 11]), (STEEP, [21, 10]), (FAR, [30, 31])] {
        sketch.add_line(line, ends.map(SketchEntityId)).unwrap();
    }
    for (circle, center, radius) in [(CIRCLE, 50, 2.0), (SMALL, 60, 0.5)] {
        let center = SketchEntityId(center);
        sketch.add_circle(circle, center, radius).unwrap();
    }
    let [center, start, end] = [70, 71, 72].map(SketchEntityId);
    sketch.add_arc(ARC, center, [start, end], true).unwrap();
    sketch
}

fn report(picks: &[SketchMeasurePick]) -> Vec<String> {
    let units = UnitsOfMeasure::default();
    SketchMeasurePick::report(picks, &shapes(), (SketchPlane::xy(), &units)).unwrap()
}

#[test]
fn a_click_finds_a_point_then_a_middle_and_then_the_curve() {
    use SketchMeasurePick::{Curve, Middle, Point};
    let sketch = shapes();
    let arc_middle = [0.5_f64.sqrt(), 10.0 + 0.5_f64.sqrt()];
    for (query, expected) in [
        ([4.0, 0.1], Some(Point(SketchEntityId(11)))),
        ([10.0, 0.1], Some(Point(SketchEntityId(50)))),
        ([2.0, 0.1], Some(Middle(FLAT))),
        (arc_middle, Some(Middle(ARC))),
        ([3.0, 0.1], Some(Curve(FLAT))),
        ([12.0, 0.0], Some(Curve(CIRCLE))),
        ([6.0, 6.0], None),
    ] {
        let found = SketchMeasurePick::at(&sketch, query, 0.2);
        assert_eq!(found, expected, "{query:?}");
    }
    let picks = [10, 1].map(|id| SketchMeasurePick::of_entity(&sketch, SketchEntityId(id)));
    assert_eq!(picks, [Point(SketchEntityId(10)), Curve(FLAT)]);
}

#[test]
fn one_item_reports_its_sizes_in_the_units_of_the_document() {
    use SketchMeasurePick::{Curve, Middle, Point};
    assert_eq!(report(&[]), Vec::<String>::new());
    assert_eq!(
        report(&[Curve(FLAT)]),
        ["Selection 1: Curve", "Length 40.000 mm"]
    );
    let circle = [
        "Selection 1: Curve",
        "Radius 20.000 mm",
        "Diameter 40.000 mm",
        "Length 125.664 mm",
        "Angle 360.00 deg",
        "Center Point (100.000, 0.000, 0.000) mm",
    ];
    assert_eq!(report(&[Curve(CIRCLE)]), circle);
    assert!(report(&[Curve(ARC)]).contains(&"Angle 90.00 deg".into()));
    let middle = [
        "Selection 1: Middle Point",
        "Point (-10.000, 10.000, 0.000) mm",
    ];
    assert_eq!(report(&[Middle(STEEP)]), middle);
    let point = ["Selection 1: Point", "Point (0.000, -30.000, 0.000) mm"];
    assert_eq!(report(&[Point(SketchEntityId(30))]), point);
}

#[test]
fn two_items_report_their_angle_and_their_distances() {
    use SketchMeasurePick::{Curve, Middle, Point};
    let has = |picks: [SketchMeasurePick; 2], expected: &[&str]| {
        let rows = report(&picks);
        for row in expected {
            assert!(rows.iter().any(|found| found == row), "{row}: {rows:?}");
        }
    };
    let corner = ["Angle 135.00 deg", "Minimum Distance 0.000 mm"];
    has([Curve(FLAT), Curve(STEEP)], &corner);
    let parallel = ["Angle 0.00 deg", "Minimum Distance 30.000 mm"];
    has([Curve(FLAT), Curve(FAR)], &parallel);
    has([Curve(STEEP), Curve(FAR)], &["Angle 45.00 deg"]);
    let circles = ["Center Distance 50.000 mm", "Minimum Distance 25.000 mm"];
    has([Curve(CIRCLE), Curve(SMALL)], &circles);
    // The circle has its center at 100 mm and a radius of 20 mm (pattern-rectangular-11).
    let center = ["Center Distance 100.000 mm", "Minimum Distance 80.000 mm"];
    has([Curve(CIRCLE), Point(SketchEntityId(10))], &center);
    has([Point(SketchEntityId(10)), Curve(CIRCLE)], &center);
    let above = [
        "Minimum Distance 30.000 mm",
        "Delta (0.000, 30.000, 0.000) mm",
    ];
    has([Middle(FLAT), Curve(FAR)], &above);
    has([Curve(FAR), Point(SketchEntityId(10))], &above);
    let points = [Point(SketchEntityId(10)), Point(SketchEntityId(11))];
    has(points, &["Delta (40.000, 0.000, 0.000) mm"]);
}

/// The point 50 is 60 mm beyond the end of the flat line, in its direction (coincident-06).
#[test]
fn a_point_beyond_the_end_of_a_line_is_measured_to_the_full_straight_line() {
    use SketchMeasurePick::{Curve, Point};
    let center = Point(SketchEntityId(50));
    for picks in [[center, Curve(FLAT)], [Curve(FLAT), center]] {
        let rows = report(&picks);
        for row in ["Minimum Distance 0.000 mm", "Maximum Distance 100.000 mm"] {
            assert!(rows.iter().any(|found| found == row), "{row}: {rows:?}");
        }
    }
    assert_eq!(foot_on_line([[1.0, 2.0]; 2], [5.0, 5.0]), [1.0, 2.0]);
    assert_eq!(
        foot_on_line([[0.0, 0.0], [0.0, 2.0]], [3.0, 7.0]),
        [0.0, 7.0]
    );
}

#[test]
fn a_line_reports_its_greatest_distance_and_two_points_do_not() {
    use SketchMeasurePick::{Curve, Point};
    let greatest = |picks: [SketchMeasurePick; 2]| {
        let rows = report(&picks).into_iter();
        rows.filter(|row| row.starts_with("Maximum"))
            .collect::<Vec<_>>()
    };
    // The ends of the two parallel lines of 40 mm make a rectangle with the height 30 mm.
    let found = greatest([Curve(FAR), Point(SketchEntityId(10))]);
    assert_eq!(found, ["Maximum Distance 50.000 mm"]);
    let none = Vec::<String>::new();
    let points = [10, 11].map(|id| Point(SketchEntityId(id)));
    assert_eq!(greatest(points), none);
}

/// The far places of two circles are on the line through the centers.
#[test]
fn two_circles_report_the_distance_of_their_far_sides() {
    let rows = report(&[CIRCLE, SMALL].map(SketchMeasurePick::Curve));
    let value = |title: &str| {
        let row = rows.iter().find_map(|row| row.strip_prefix(title));
        let row = row.unwrap_or_else(|| panic!("{title}: {rows:?}"));
        row.trim_end_matches(" mm")
            .parse::<f64>()
            .expect("a number")
    };
    let [least, greatest] = [value("Minimum Distance "), value("Maximum Distance ")];
    assert!((least + greatest - 100.0).abs() < 0.001, "{rows:?}");
}

#[test]
fn an_item_that_is_gone_is_refused_by_its_number() {
    let units = UnitsOfMeasure::default();
    let gone = [SketchMeasurePick::Curve(SketchEntityId(99))];
    let plane = (SketchPlane::xy(), &units);
    let reason = SketchMeasurePick::report(&gone, &shapes(), plane).unwrap_err();
    assert!(reason.contains("99"), "{reason}");
}
