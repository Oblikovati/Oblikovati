// SPDX-License-Identifier: GPL-2.0-only
//! Analytic residuals for planar symmetry constraints about a supporting line.
use super::{
    PlanarConstraint, Sketch2D, SketchEntityId, SketchError, SketchRelationId,
    circular_compile::prepare_relation,
    compile::PreparedSketch,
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

/// Two symmetric circles or arcs also have equal radii (Oblikovati#1870). An Equal relation that
/// the user made for the same pair already gives this equation; a second one is redundant.
pub(super) fn append_radius_sources(
    sketch: &Sketch2D,
    prepared: &mut PreparedSketch,
) -> Result<(), SketchError> {
    for constraint in &sketch.constraints {
        let Some(curves) = symmetric_curves(sketch, &constraint.relation) else {
            continue;
        };
        if has_equal_radii(sketch, curves) {
            continue;
        }
        let radii = PlanarConstraint::EqualRadius { curves };
        let source = prepare_relation(sketch, &radii, PlanarEquation::EqualRadius)?;
        prepared.sources.push(source);
        let origin = SketchRelationId::Authored(constraint.id);
        prepared.origins.push(origin);
    }
    Ok(())
}

/// The circles or arcs that the relation makes symmetric.
pub(super) fn symmetric_curves(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
) -> Option<[SketchEntityId; 2]> {
    let PlanarConstraint::Symmetric { elements, .. } = relation else {
        return None;
    };
    let circular = |curve: &SketchEntityId| sketch.circular_frame(*curve).is_ok();
    elements.iter().all(circular).then_some(*elements)
}

fn has_equal_radii(sketch: &Sketch2D, [first, second]: [SketchEntityId; 2]) -> bool {
    sketch.constraints.iter().any(|constraint| {
        matches!(&constraint.relation, PlanarConstraint::EqualRadius { curves }
            if *curves == [first, second] || *curves == [second, first])
    })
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
#[path = "symmetric_residual_tests.rs"]
mod tests;
