// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::DocumentSketchId;
use crate::spatial_sketch::{SpatialSketchCircle, SpatialSketchLine, SpatialSketchPoint};

const HEIGHT: f64 = -0.9617;

fn circle(id: u64, radius: f64, height: f64) -> SpatialSketchCircle {
    let id = SketchEntityId(id);
    let (center, normal) = ([0.5, 0.62, height], [0.0, 0.0, 1.0]);
    let circle = SpatialSketchCircle::from_center_normal_x_axis_radius(
        id, center, normal, None, radius, false,
    );
    circle.expect("circle")
}

fn sketch(upper: f64) -> SpatialSketch {
    let places = [[0.0; 3], [0.0, 3.0, 4.0], [1.0, 0.0, 0.0]];
    let points = (1..).zip(places).map(|(id, position)| SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    });
    let lines = [(4, [1, 2]), (5, [1, 3])].map(|(id, ends)| SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: ends.map(SketchEntityId),
        construction: false,
    });
    let name = Some("3D Sketch1".into());
    let base = SpatialSketch::new(DocumentSketchId(9), name, points.collect(), lines.into());
    let circles = vec![circle(10, 0.4, HEIGHT), circle(11, 0.2, upper)];
    base.expect("sketch")
        .with_circles(circles)
        .expect("circles")
}

fn report(sketch: &SpatialSketch, ids: &[u64]) -> Result<Vec<String>, String> {
    let ids: Vec<_> = ids.iter().copied().map(SketchEntityId).collect();
    sketch.measure_report(&ids, &UnitsOfMeasure::default())
}

/// Scenario "Measure isolated projected circles".
#[test]
fn two_circles_of_one_plane_give_their_sizes_and_distances() {
    let rows = report(&sketch(HEIGHT), &[10, 11]).expect("report");
    let center = "Center Point (5.000, 6.200, -9.617) mm";
    assert_eq!(rows.iter().filter(|row| *row == center).count(), 2);
    let sizes = [
        "Diameter 8.000 mm",
        "Diameter 4.000 mm",
        "Center Distance 0.000 mm",
        "Minimum Distance 2.000 mm",
    ];
    for size in sizes {
        assert!(rows.iter().any(|row| row == size), "{size}: {rows:?}");
    }
}

#[test]
fn lines_give_their_length_and_their_angle() {
    let rows = report(&sketch(HEIGHT), &[4, 5]).expect("report");
    assert!(rows.contains(&"Length 50.000 mm".into()), "{rows:?}");
    assert!(rows.contains(&"Angle 90.00 deg".into()), "{rows:?}");
    let one = report(&sketch(HEIGHT), &[4]).expect("report");
    assert_eq!(one, ["Selection 1: Curve", "Length 50.000 mm"]);
}

#[test]
fn curves_of_different_planes_and_an_unknown_curve_are_refused() {
    let cause = report(&sketch(0.0), &[10, 11]).expect_err("two planes");
    assert!(cause.contains("expected it in one plane"), "{cause}");
    let cause = report(&sketch(0.0), &[77]).expect_err("no curve");
    assert!(cause.contains("77"), "{cause}");
}
