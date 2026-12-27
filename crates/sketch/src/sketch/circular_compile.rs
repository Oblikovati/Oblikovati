// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PlanarConstraint, Sketch2D, SketchEntityId, SketchError,
    circular_frame::CircularFrame,
    circular_projection::{CircularProjection, FrameOutput},
    residual::{PlanarEquation, PreparedConstraint},
};
impl Sketch2D {
    pub(super) fn relation_frames(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<Vec<CircularFrame>, SketchError> {
        self.relation_frame_curves(relation)
            .into_iter()
            .map(|curve| self.circular_frame(curve))
            .collect()
    }
    fn relation_frame_curves(&self, relation: &PlanarConstraint) -> Vec<SketchEntityId> {
        match relation {
            PlanarConstraint::Radius { curve, .. }
            | PlanarConstraint::Diameter { curve, .. }
            | PlanarConstraint::PointOnCircularCurve { curve, .. }
            | PlanarConstraint::TangentDistance { curve, .. } => vec![*curve],
            PlanarConstraint::LineTangent { curve, .. } if self.ellipse(*curve).is_err() => {
                vec![*curve]
            }
            PlanarConstraint::EqualRadius { curves }
            | PlanarConstraint::CircularTangent { curves, .. } => curves.to_vec(),
            _ => Vec::new(),
        }
    }
}
pub(super) fn prepare_relation(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
    equation: PlanarEquation,
) -> Result<PreparedConstraint, SketchError> {
    let (equation, touch) = contact_equation(sketch, relation, equation)?;
    let (projection, variables) = relation_projection(sketch, relation, touch)?;
    Ok(PreparedConstraint {
        equation,
        projection,
        variables,
    })
}
pub(super) fn relation_projection(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
    touch: Option<SketchEntityId>,
) -> Result<(Option<CircularProjection>, Vec<usize>), SketchError> {
    if let Some(columns) = direct_relation_columns(sketch, relation)? {
        return Ok((None, columns));
    }
    if let Some(columns) = analytic_axis_columns(sketch, relation)? {
        return Ok((None, columns));
    }
    projected_frame_relation(sketch, relation, touch)
}

fn direct_relation_columns(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
) -> Result<Option<Vec<usize>>, SketchError> {
    match relation {
        PlanarConstraint::OffsetSplineDistance { offset, .. } => {
            Ok(Some(vec![sketch.offset_spline_column(*offset)?]))
        }
        PlanarConstraint::CircleOffset { source, offset, .. } => {
            let s = sketch.variable_column(super::variables::SketchVariable::Radius(*source))?;
            let o = sketch.variable_column(super::variables::SketchVariable::Radius(*offset))?;
            Ok(Some(vec![s, o]))
        }
        PlanarConstraint::FixCircle { circle, .. } => fix_circle_columns(sketch, *circle).map(Some),
        PlanarConstraint::LineTangent { line, curve, .. } if sketch.ellipse(*curve).is_ok() => {
            line_ellipse_tangent_columns(sketch, *line, *curve).map(Some)
        }
        _ => Ok(None),
    }
}

fn fix_circle_columns(
    sketch: &Sketch2D,
    circle: SketchEntityId,
) -> Result<Vec<usize>, SketchError> {
    let shape = sketch.circle(circle)?;
    let mut vars = sketch.point_variables(&[shape.center]);
    vars.push(super::variables::SketchVariable::Radius(shape.id));
    vars.into_iter()
        .map(|v| sketch.variable_column(v))
        .collect()
}

fn line_ellipse_tangent_columns(
    sketch: &Sketch2D,
    line: SketchEntityId,
    curve: SketchEntityId,
) -> Result<Vec<usize>, SketchError> {
    let ellipse = sketch.ellipse(curve)?;
    let [a, b] = sketch.line(line)?.endpoints;
    let mut vars = sketch.point_variables(&[a, b, ellipse.center()]);
    vars.extend(super::ellipse::variables::ellipse_variables(curve));
    vars.into_iter()
        .map(|v| sketch.variable_column(v))
        .collect()
}

fn projected_frame_relation(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
    touch: Option<SketchEntityId>,
) -> Result<(Option<CircularProjection>, Vec<usize>), SketchError> {
    let points = sketch.constraint_points(relation)?;
    let frames = sketch.relation_frames(relation)?;
    let variables = frame_columns(sketch, &points, &frames, touch)?;
    let projection = (!frames.is_empty()).then(|| CircularProjection {
        prefix: points.len() * 2,
        frames: frames.iter().map(|frame| frame.radius).collect(),
        output: frame_output(relation),
        touch: touch.is_some(),
    });
    Ok((projection, variables))
}

fn frame_columns(
    sketch: &Sketch2D,
    points: &[SketchEntityId],
    frames: &[CircularFrame],
    touch: Option<SketchEntityId>,
) -> Result<Vec<usize>, SketchError> {
    let mut variables = sketch.point_variables(points);
    for frame in frames {
        variables.extend(sketch.frame_variables(*frame));
    }
    if let Some(touch) = touch {
        variables.extend(sketch.point_variables(&[touch]));
    }
    variables
        .into_iter()
        .map(|variable| sketch.variable_column(variable))
        .collect()
}
fn frame_output(relation: &PlanarConstraint) -> FrameOutput {
    match relation {
        PlanarConstraint::Radius { .. }
        | PlanarConstraint::Diameter { .. }
        | PlanarConstraint::EqualRadius { .. } => FrameOutput::Radii,
        PlanarConstraint::Concentric { .. } => FrameOutput::Centers,
        _ => FrameOutput::Frames,
    }
}
fn contact_equation(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
    equation: PlanarEquation,
) -> Result<(PlanarEquation, Option<SketchEntityId>), SketchError> {
    match *relation {
        PlanarConstraint::LineTangent { line, curve, side } => {
            line_tangent_contact(sketch, line, curve, side, equation)
        }
        PlanarConstraint::CircularTangent { curves, contact } => {
            let touch = sketch.shared_circular_contact(curves)?;
            let eq = touch.map_or(equation, |_| PlanarEquation::PinnedCircularTangent(contact));
            Ok((eq, touch))
        }
        _ => Ok((equation, None)),
    }
}

fn line_tangent_contact(
    sketch: &Sketch2D,
    line: SketchEntityId,
    curve: SketchEntityId,
    side: super::LineContactSide,
    equation: PlanarEquation,
) -> Result<(PlanarEquation, Option<SketchEntityId>), SketchError> {
    let eq = match sketch.shared_line_contact(line, curve)? {
        Some(at_b) => PlanarEquation::PinnedLineTangent { at_b, side },
        None => equation,
    };
    Ok((eq, None))
}

fn analytic_axis_columns(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
) -> Result<Option<Vec<usize>>, SketchError> {
    if let PlanarConstraint::AxisCollinear { axes } | PlanarConstraint::AxisRelation { axes, .. } =
        relation
    {
        return columns_for_axis_relation(sketch, relation, *axes).map(Some);
    }
    let Some((ellipse, component)) = ellipse_relation_component(relation) else {
        return Ok(None);
    };
    sketch
        .ellipse_column(ellipse, component)
        .map(|column| Some(vec![column]))
}
fn ellipse_relation_component(
    relation: &PlanarConstraint,
) -> Option<(SketchEntityId, super::ellipse::variables::EllipseComponent)> {
    use super::ellipse::variables::EllipseComponent;
    Some(match relation {
        PlanarConstraint::EllipseRadius { ellipse, .. } => {
            (*ellipse, EllipseComponent::MajorRadius)
        }
        PlanarConstraint::EllipseMinorRadius { ellipse, .. } => {
            (*ellipse, EllipseComponent::MinorRadius)
        }
        PlanarConstraint::EllipseAxisAlignment { ellipse, .. } => {
            (*ellipse, EllipseComponent::Orientation)
        }
        _ => return None,
    })
}

fn axis_pair_columns(
    sketch: &Sketch2D,
    axes: [super::SketchAxisOperand; 2],
    anchored: bool,
) -> Result<Vec<usize>, SketchError> {
    let mut columns = Vec::new();
    if anchored {
        for axis in axes {
            columns.extend(axis.anchor_columns(sketch)?);
        }
    }
    for axis in axes {
        columns.extend(axis.columns(sketch)?);
    }
    Ok(columns)
}

fn columns_for_axis_relation(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
    axes: [super::SketchAxisOperand; 2],
) -> Result<Vec<usize>, SketchError> {
    let anchored = matches!(relation, PlanarConstraint::AxisCollinear { .. });
    axis_pair_columns(sketch, axes, anchored)
}
