// SPDX-License-Identifier: GPL-2.0-only
//! Analytic residuals for planar symmetry constraints about a supporting line.
use super::{
    Sketch2D, SketchEntityId, SketchError,
    line_residual::unit_direction,
    residual::{PlanarEquation, point},
};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::ResidualError,
};

pub(super) fn equation_for(
    sketch: &Sketch2D,
    elements: [SketchEntityId; 2],
) -> Result<PlanarEquation, SketchError> {
    let [a, b] = elements;
    if sketch.line(a).is_ok() && sketch.line(b).is_ok() {
        return Ok(PlanarEquation::LineSymmetric);
    }
    if (sketch.point(a).is_ok() && sketch.line(b).is_ok())
        || (sketch.line(a).is_ok() && sketch.point(b).is_ok())
    {
        return Ok(PlanarEquation::PointLineSymmetric);
    }
    Ok(PlanarEquation::PointSymmetric)
}

pub(super) fn point_symmetric(variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
    let p = point(variables, 0)?;
    let q = point(variables, 2)?;
    let a = point(variables, 4)?;
    let b = point(variables, 6)?;
    point_symmetric_vectors(&p, &q, &a, &b)
}

pub(super) fn line_symmetric(variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
    let p1 = point(variables, 0)?;
    let p2 = point(variables, 2)?;
    let q1 = point(variables, 4)?;
    let q2 = point(variables, 6)?;
    let a = point(variables, 8)?;
    let b = point(variables, 10)?;
    let axis_dir = unit_direction(&b.minus(&a)?)?;
    let line2_dir = unit_direction(&q2.minus(&q1)?)?;
    let rp1 = reflect_point(&p1, &a, &axis_dir)?;
    let rp2 = reflect_point(&p2, &a, &axis_dir)?;
    Ok(vec![
        line2_dir.cross(&rp1.minus(&q1)?)?,
        line2_dir.cross(&rp2.minus(&q1)?)?,
    ])
}

pub(super) fn point_line_symmetric(
    variables: &[DualNumber],
) -> Result<Vec<DualNumber>, ResidualError> {
    let p = point(variables, 0)?;
    let q1 = point(variables, 2)?;
    let q2 = point(variables, 4)?;
    let a = point(variables, 6)?;
    let b = point(variables, 8)?;
    let q_mid = midpoint_of(&q1, &q2)?;
    point_symmetric_vectors(&p, &q_mid, &a, &b)
}

fn point_symmetric_vectors(
    p: &DualVector<2>,
    q: &DualVector<2>,
    a: &DualVector<2>,
    b: &DualVector<2>,
) -> Result<Vec<DualNumber>, ResidualError> {
    let axis_dir = unit_direction(&b.minus(a)?)?;
    let mid = midpoint_of(p, q)?;
    Ok(vec![
        axis_dir.cross(&mid.minus(a)?)?,
        axis_dir.dot(&p.minus(q)?)?,
    ])
}

fn midpoint_of(
    first: &DualVector<2>,
    second: &DualVector<2>,
) -> Result<DualVector<2>, ResidualError> {
    let [fx, fy] = first.components();
    let [sx, sy] = second.components();
    Ok(DualVector::new([
        fx.scaled(0.5)?.plus(&sx.scaled(0.5)?)?,
        fy.scaled(0.5)?.plus(&sy.scaled(0.5)?)?,
    ])?)
}

fn reflect_point(
    target: &DualVector<2>,
    origin: &DualVector<2>,
    axis_dir: &DualVector<2>,
) -> Result<DualVector<2>, ResidualError> {
    let rel = target.minus(origin)?;
    let two_dist = axis_dir.cross(&rel)?.scaled(2.0)?;
    let [px, py] = target.components();
    let [ux, uy] = axis_dir.components();
    Ok(DualVector::new([
        px.plus(&two_dist.product(uy)?)?,
        py.minus(&two_dist.product(ux)?)?,
    ])?)
}

#[cfg(test)]
mod tests {
    use crate::{
        parameter::ParameterCollection,
        sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId},
        units::UnitsOfMeasure,
    };
    use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

    fn solve(sketch: &Sketch2D) -> Sketch2D {
        let parameters = ParameterCollection::new(UnitsOfMeasure::default());
        let report = sketch
            .solve(&parameters, SolveOptions::default(), || false)
            .unwrap();
        assert_eq!(report.numerical.termination, SolveTermination::Converged);
        report.candidate
    }

    #[test]
    fn symmetric_points_match_measured_fixture_coordinates() {
        let mut sketch = Sketch2D::default();
        let q = SketchEntityId(2);
        let p = SketchEntityId(3);
        let a1 = SketchEntityId(4);
        let a2 = SketchEntityId(5);
        let axis = SketchEntityId(6);
        sketch.add_point(q, [-2.6784, 6.2106]).unwrap();
        sketch.add_point(p, [6.0, 6.2106]).unwrap();
        sketch.add_point(a1, [2.19733, 4.7277]).unwrap();
        sketch.add_point(a2, [2.19733, 1.9726]).unwrap();
        sketch.add_line(axis, [a1, a2]).unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(1),
                PlanarConstraint::Fix {
                    point: q,
                    position: [-2.6784, 6.2106],
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(2),
                PlanarConstraint::Fix {
                    point: a1,
                    position: [2.19733, 4.7277],
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(3),
                PlanarConstraint::Fix {
                    point: a2,
                    position: [2.19733, 1.9726],
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(4),
                PlanarConstraint::Symmetric {
                    elements: [p, q],
                    axis,
                },
            )
            .unwrap();
        let sketch = solve(&sketch);
        let p_pos = sketch.point(p).unwrap().position;
        assert!((p_pos[0] * 10.0 - 70.731).abs() < 0.001, "p_pos={p_pos:?}");
        assert!((p_pos[1] * 10.0 - 62.106).abs() < 0.001, "p_pos={p_pos:?}");
    }

    #[test]
    fn symmetric_circles_reflect_free_center_without_redundancy() {
        let mut sketch = Sketch2D::default();
        let c1 = SketchEntityId(2);
        let circle1 = SketchEntityId(3);
        let c2 = SketchEntityId(4);
        let circle2 = SketchEntityId(5);
        let a1 = SketchEntityId(6);
        let a2 = SketchEntityId(7);
        let axis = SketchEntityId(10);
        sketch.add_point(c1, [-0.7023, -1.0]).unwrap();
        sketch.add_circle(circle1, c1, 0.6).unwrap();
        sketch.add_point(c2, [-0.7023, -6.78726]).unwrap();
        sketch.add_circle(circle2, c2, 0.6).unwrap();
        sketch.add_point(a1, [-4.0, -4.0411]).unwrap();
        sketch.add_point(a2, [-3.0, -4.0411]).unwrap();
        sketch.add_line(axis, [a1, a2]).unwrap();
        for (cid, pid, pos) in [
            (1, c2, [-0.7023, -6.78726]),
            (2, a1, [-4.0, -4.0411]),
            (3, a2, [-3.0, -4.0411]),
        ] {
            sketch
                .add_constraint(
                    SketchConstraintId(cid),
                    PlanarConstraint::Fix {
                        point: pid,
                        position: pos,
                    },
                )
                .unwrap();
        }
        sketch
            .add_constraint(
                SketchConstraintId(4),
                PlanarConstraint::EqualRadius {
                    curves: [circle1, circle2],
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(5),
                PlanarConstraint::Symmetric {
                    elements: [circle1, circle2],
                    axis,
                },
            )
            .unwrap();
        let sketch = solve(&sketch);
        let p1 = sketch.point(c1).unwrap().position;
        assert!((p1[0] * 10.0 - -7.023).abs() < 0.001, "p1={p1:?}");
        assert!((p1[1] * 10.0 - -12.949).abs() < 0.001, "p1={p1:?}");
    }

    #[test]
    fn symmetric_lines_rotate_and_relocate_lower_line() {
        let mut sketch = Sketch2D::default();
        let p2 = SketchEntityId(2);
        let p3 = SketchEntityId(3);
        let l4 = SketchEntityId(4);
        let p5 = SketchEntityId(5);
        let p6 = SketchEntityId(6);
        let l7 = SketchEntityId(7);
        let p8 = SketchEntityId(8);
        let p9 = SketchEntityId(9);
        let l10 = SketchEntityId(10);
        sketch.add_point(p2, [-0.67, 3.62]).unwrap();
        sketch.add_point(p3, [-0.67, 1.52]).unwrap();
        sketch.add_line(l4, [p2, p3]).unwrap();
        sketch.add_point(p5, [-0.47, -1.93]).unwrap();
        sketch.add_point(p6, [-1.47, -3.93]).unwrap();
        sketch.add_line(l7, [p5, p6]).unwrap();
        sketch.add_point(p8, [1.68, 3.62]).unwrap();
        sketch.add_point(p9, [1.68, 1.52]).unwrap();
        sketch.add_line(l10, [p8, p9]).unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(1),
                PlanarConstraint::LineVertical { line: l10 },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(2),
                PlanarConstraint::Symmetric {
                    elements: [l4, l7],
                    axis: l10,
                },
            )
            .unwrap();
        let sketch = solve(&sketch);
        let a = sketch.point(p2).unwrap().position;
        let b = sketch.point(p3).unwrap().position;
        assert!((a[0] - b[0]).abs() > 0.1, "expected lower line to rotate");
    }

    #[test]
    fn symmetric_point_to_line_moves_endpoint_away_from_prior_location() {
        let mut sketch = Sketch2D::default();
        let p2 = SketchEntityId(2);
        let p3 = SketchEntityId(3);
        let l4 = SketchEntityId(4);
        let p5 = SketchEntityId(5);
        let p6 = SketchEntityId(6);
        let l7 = SketchEntityId(7);
        let p8 = SketchEntityId(8);
        let p9 = SketchEntityId(9);
        let l10 = SketchEntityId(10);
        sketch.add_point(p2, [0.71, 4.31]).unwrap();
        sketch.add_point(p3, [1.55, 2.63]).unwrap();
        sketch.add_line(l4, [p2, p3]).unwrap();
        sketch.add_point(p5, [-0.47, -1.93]).unwrap();
        sketch.add_point(p6, [-1.47, -3.93]).unwrap();
        sketch.add_line(l7, [p5, p6]).unwrap();
        sketch.add_point(p8, [1.68, 3.62]).unwrap();
        sketch.add_point(p9, [1.68, 1.52]).unwrap();
        sketch.add_line(l10, [p8, p9]).unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(1),
                PlanarConstraint::LineVertical { line: l10 },
            )
            .unwrap();
        sketch
            .add_constraint(
                SketchConstraintId(2),
                PlanarConstraint::Symmetric {
                    elements: [p2, l7],
                    axis: l10,
                },
            )
            .unwrap();
        let before = sketch.point(p2).unwrap().position;
        let sketch = solve(&sketch);
        let after = sketch.point(p2).unwrap().position;
        assert!((after[0] - before[0]).hypot(after[1] - before[1]) > 1.0);
    }
}
