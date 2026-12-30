// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::PlanarCurve as Curve;

fn circle(center: [f64; 2], radius: f64) -> Curve {
    let turn = [0.0, std::f64::consts::TAU];
    Curve::from_conic(center, [radius, 0.0], [0.0, radius], turn, 1e-7)
}

/// The sides of a rectangle, in no order.
fn sides([x, y]: [f64; 2]) -> Vec<Curve> {
    let at = [[-x, -y], [x, -y], [x, y], [-x, y]];
    let side = |from: usize, to: usize| Curve::Segment {
        start: at[from],
        end: at[to],
    };
    vec![side(0, 1), side(2, 3), side(2, 1), side(3, 0)]
}

#[test]
fn a_round_face_with_one_round_hole_is_an_exact_ring() {
    let face = face_region(vec![circle([1.0, 0.0], 0.5), circle([1.0, 0.0], 2.0)]);
    assert_eq!(face, Some(ring([1.0, 0.0], [2.0, 0.5])));
    let disk = face_region(vec![circle([1.0, 0.0], 2.0)]).unwrap();
    assert!(matches!(disk, Region::Circle { radius: 2.0, .. }));
}

/// The two holes are not in the region, and the area between them is.
#[test]
fn a_face_with_more_holes_is_one_outline_around_its_area() {
    let mut border = sides([4.0, 2.0]);
    border.extend([circle([-2.0, 0.0], 1.0), circle([2.0, 0.0], 1.0)]);
    let face = face_region(border).unwrap();
    for (place, is_in) in [
        ([0.0, 0.3], true),
        ([-2.0, 0.3], false),
        ([2.0, 0.3], false),
        ([-3.5, 1.5], true),
        ([5.0, 0.3], false),
    ] {
        assert_eq!(face.contains_point(place), is_in, "{place:?}");
    }
    let expected = 32.0 - 2.0 * std::f64::consts::PI;
    assert!((area(&face) - expected).abs() < 0.02, "{}", area(&face));
}

#[test]
fn an_open_border_changes_nothing_and_a_closed_one_ends_the_pick() {
    let tool = SketchToolSlice::new(crate::SketchToolKind::CircularPattern);
    let switch = PanelValue::Text("pattern_boundary".into());
    let values = PanelValues::from([("picking".to_owned(), switch)]);
    assert!(tool.wants_pattern_boundary(&values));
    let open = sides([1.0, 1.0]).split_off(1);
    assert!(tool.pattern_face_pick(&values, open).is_empty());
    let mut after = values.clone();
    after.extend(tool.pattern_face_pick(&values, sides([1.0, 1.0])));
    assert!(!tool.wants_pattern_boundary(&after));
}
