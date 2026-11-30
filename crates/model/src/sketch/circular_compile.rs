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
        let curves = match relation {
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
        };
        curves
            .into_iter()
            .map(|curve| self.circular_frame(curve))
            .collect()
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
    if let PlanarConstraint::OffsetSplineDistance { offset, .. } = relation {
        return Ok((None, vec![sketch.offset_spline_column(*offset)?]));
    }
    if let PlanarConstraint::CircleOffset { source, offset, .. } = relation {
        let source_col =
            sketch.variable_column(super::variables::SketchVariable::Radius(*source))?;
        let offset_col =
            sketch.variable_column(super::variables::SketchVariable::Radius(*offset))?;
        return Ok((None, vec![source_col, offset_col]));
    }
    if let PlanarConstraint::FixCircle { circle, .. } = relation {
        let shape = sketch.circle(*circle)?;
        let mut variables = sketch.point_variables(&[shape.center]);
        variables.push(super::variables::SketchVariable::Radius(shape.id));
        let columns = variables
            .into_iter()
            .map(|variable| sketch.variable_column(variable))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok((None, columns));
    }
    if let PlanarConstraint::LineTangent { line, curve, .. } = relation
        && let Ok(ellipse) = sketch.ellipse(*curve)
    {
        let endpoints = sketch.line(*line)?.endpoints;
        let mut variables = sketch.point_variables(&[endpoints[0], endpoints[1], ellipse.center()]);
        variables.extend(super::ellipse::variables::ellipse_variables(*curve));
        let columns = variables
            .into_iter()
            .map(|variable| sketch.variable_column(variable))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok((None, columns));
    }
    if let Some(columns) = analytic_axis_columns(sketch, relation)? {
        return Ok((None, columns));
    }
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
    match relation {
        PlanarConstraint::LineTangent { line, curve, side } => {
            let Some(at_b) = sketch.shared_line_contact(*line, *curve)? else {
                return Ok((equation, None));
            };
            Ok((
                PlanarEquation::PinnedLineTangent { at_b, side: *side },
                None,
            ))
        }
        PlanarConstraint::CircularTangent { curves, contact } => {
            let Some(touch) = sketch.shared_circular_contact(*curves)? else {
                return Ok((equation, None));
            };
            Ok((PlanarEquation::PinnedCircularTangent(*contact), Some(touch)))
        }
        _ => Ok((equation, None)),
    }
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
