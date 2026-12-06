// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::parameter::ParameterCollection;
use oblikovati_solve::nonlinear::SolveOptions;

#[test]
fn equal_radius_between_free_circles_adopts_second_radius() {
    let mut sketch = Sketch2D::default();
    let (c1, c2) = (SketchEntityId(1), SketchEntityId(2));
    let (k1, k2) = (SketchEntityId(3), SketchEntityId(4));
    sketch.add_point(c1, [-0.7, -4.8]).unwrap();
    sketch.add_point(c2, [-0.7, -6.7821]).unwrap();
    sketch.add_circle(k1, c1, 0.3).unwrap();
    sketch.add_circle(k2, c2, 0.4891).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::EqualRadius { curves: [k1, k2] },
        )
        .unwrap();
    let solved = sketch
        .solve_preserving_equal_radius(
            &ParameterCollection::new(crate::units::UnitsOfMeasure::default()),
            &[],
            [k1, k2],
            SolveOptions::default(),
        )
        .unwrap()
        .expect("expected converged equal-radius solve");
    assert!((solved.circle(k1).unwrap().radius - 0.4891).abs() < 1e-6);
    assert!((solved.circle(k2).unwrap().radius - 0.4891).abs() < 1e-6);
    let p1 = solved.point(c1).unwrap().position;
    let p2 = solved.point(c2).unwrap().position;
    assert!(((p1[0] - p2[0]).hypot(p1[1] - p2[1]) - 1.9821).abs() < 1e-6);
}

#[test]
fn equal_radius_arc_to_fixed_circle_preserves_center_and_sweep() {
    let mut sketch = Sketch2D::default();
    let (cc, ac, a_start, a_end) = (
        SketchEntityId(1),
        SketchEntityId(2),
        SketchEntityId(3),
        SketchEntityId(4),
    );
    let (circle, arc) = (SketchEntityId(5), SketchEntityId(6));
    let (cy, cz) = (-0.5, 1.0);
    let (ay, az) = (cy + 0.29, cz - 0.945_422_239_002_235_4);
    let r0 = 0.2_f64;
    let half = 73.53_f64.to_radians();
    sketch.add_point(cc, [cy, cz]).unwrap();
    sketch.add_point(ac, [ay, az]).unwrap();
    sketch
        .add_point(a_start, [ay + r0 * (-half).cos(), az + r0 * (-half).sin()])
        .unwrap();
    sketch
        .add_point(a_end, [ay + r0 * half.cos(), az + r0 * half.sin()])
        .unwrap();
    sketch.add_circle(circle, cc, 0.36).unwrap();
    sketch.add_arc(arc, ac, [a_start, a_end], true).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::FixCircle {
                circle,
                center: [cy, cz],
                radius: 0.36,
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::EqualRadius {
                curves: [arc, circle],
            },
        )
        .unwrap();
    let solved = sketch
        .solve_preserving_equal_radius(
            &ParameterCollection::new(crate::units::UnitsOfMeasure::default()),
            &[],
            [arc, circle],
            SolveOptions::default(),
        )
        .unwrap()
        .expect("expected converged arc-circle equal-radius solve");
    let new_ac = solved.point(ac).unwrap().position;
    let new_s = solved.point(a_start).unwrap().position;
    let new_e = solved.point(a_end).unwrap().position;
    let new_r = (new_s[0] - new_ac[0]).hypot(new_s[1] - new_ac[1]);
    assert!((new_r - 0.36).abs() < 1e-6);
    assert!(((new_ac[0] - cy).hypot(new_ac[1] - cz) - 0.9889).abs() < 1e-4);
    let sweep = ((new_e[1] - new_ac[1]).atan2(new_e[0] - new_ac[0])
        - (new_s[1] - new_ac[1]).atan2(new_s[0] - new_ac[0]))
    .rem_euclid(std::f64::consts::TAU)
    .to_degrees();
    assert!((sweep - 147.06).abs() < 1e-2, "sweep was {sweep}");
}
