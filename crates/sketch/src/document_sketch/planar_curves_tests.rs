// SPDX-License-Identifier: GPL-2.0-only
//! Each type of a planar curve goes into a sketch and is found again.
use super::*;

const TURN: f64 = std::f64::consts::TAU;

fn conic(radii: Place, range: [f64; 2]) -> PlanarCurve {
    let [major, minor] = radii;
    PlanarCurve::from_conic([1.0, 2.0], [major, 0.0], [0.0, minor], range, 1e-7)
}

fn segment(start: Place, end: Place) -> PlanarCurve {
    PlanarCurve::Segment { start, end }
}

fn all_types() -> Vec<PlanarCurve> {
    let path = vec![[0.0, 0.0], [1.0, 0.5], [2.0, 0.0], [3.0, -0.5]];
    vec![
        segment([0.0; 2], [1.0, 0.0]),
        conic([2.0, 2.0], [0.0, TURN]),
        conic([2.0, 2.0], [0.0, 1.0]),
        conic([2.0, 1.0], [0.0, TURN]),
        conic([2.0, 1.0], [0.0, 1.0]),
        PlanarCurve::Path(path),
    ]
}

fn add_all(sketch: &mut Sketch2D, curves: &[PlanarCurve]) -> Vec<AddedCurve> {
    let (mut joints, mut next) = (Vec::new(), 0);
    let mut reserve = || {
        next += 1;
        Ok(SketchEntityId(next))
    };
    let made = curves.iter();
    let made = made.map(|curve| sketch.add_planar_curve(curve, &mut joints, &mut reserve));
    made.collect::<Result<_, _>>().unwrap()
}

#[test]
fn each_curve_agrees_only_with_its_own_entity() {
    let (mut sketch, curves) = (Sketch2D::default(), all_types());
    let made = add_all(&mut sketch, &curves);
    for (at, (entity, _)) in made.iter().enumerate() {
        let agrees = |curve: &PlanarCurve| sketch.has_planar_curve(*entity, curve);
        let found: Vec<bool> = curves.iter().map(agrees).collect();
        let expected: Vec<bool> = (0..curves.len()).map(|other| other == at).collect();
        assert_eq!(found, expected, "curve {at}");
    }
}

#[test]
fn a_curve_in_the_other_direction_agrees() {
    let mut sketch = Sketch2D::default();
    let arc = conic([2.0, 2.0], [0.0, 1.0]);
    let path = vec![[0.0, 0.0], [1.0, 0.5], [2.0, 0.0]];
    let back: Vec<Place> = path.iter().rev().copied().collect();
    let made = add_all(&mut sketch, &[arc, PlanarCurve::Path(path)]);
    let PlanarCurve::Arc(mut other) = conic([2.0, 2.0], [0.0, 1.0]) else {
        panic!("expected an arc");
    };
    (other.start, other.sweep) = (other.end(), -other.sweep);
    assert!(sketch.has_planar_curve(made[0].0, &PlanarCurve::Arc(other)));
    assert!(sketch.has_planar_curve(made[1].0, &PlanarCurve::Path(back)));
}

#[test]
fn curves_share_the_point_where_they_touch() {
    let mut sketch = Sketch2D::default();
    let bow = PlanarCurve::Path(vec![[1.0, 0.0], [0.5, 1.0], [0.0, 0.0]]);
    let made = add_all(&mut sketch, &[segment([0.0; 2], [1.0, 0.0]), bow]);
    let [line, spline] = [&made[0].1, &made[1].1];
    assert_eq!([line[1], line[0]], [spline[0], spline[2]]);
    assert_eq!(sketch.points().len(), 3, "no second point at an end");
}

#[test]
fn a_moved_curve_does_not_agree() {
    let mut sketch = Sketch2D::default();
    let made = add_all(&mut sketch, &all_types());
    for ((entity, _), curve) in made.iter().zip(all_types()) {
        let moved = curve.map_similar(|[x, y]| [x + 0.01, y]);
        assert!(!sketch.has_planar_curve(*entity, &moved), "{moved:?}");
    }
}
