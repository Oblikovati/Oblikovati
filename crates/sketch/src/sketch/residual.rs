// SPDX-License-Identifier: GPL-2.0-only
#[path = "residual_eval.rs"]
mod eval;
use super::{CircleContact, DistanceMeasure, LineContactSide, LineRelation};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::{ResidualError, ResidualSource},
};

#[derive(Clone)]
pub(super) enum PlanarEquation {
    LineAngle {
        target: f64,
    },
    Angle {
        target: f64,
        turn: super::AngleTurn,
    },
    ArcLength {
        target: f64,
        counter_clockwise: bool,
    },
    ArcSweep {
        target: f64,
        counter_clockwise: bool,
    },
    AxisCollinear {
        layouts: [super::axis_operand::AxisLayout; 2],
    },
    AxisRelation {
        layouts: [super::axis_operand::AxisLayout; 2],
        perpendicular: bool,
    },
    AxisAlignment {
        quarter_turn: bool,
    },
    ArcCircularity,
    PatternPointLink([f64; 2]),
    ArcMidpoint(bool),
    Coincident,
    Coordinate(usize),
    Fix([f64; 2]),
    FixCircle {
        center: [f64; 2],
        radius: f64,
    },
    Ground(Vec<[f64; 2]>),
    Midpoint,
    PointOnLine,
    CornerLine {
        trimmed_first: bool,
        may_extend: bool,
    },
    CornerTangent {
        side: LineContactSide,
        trimmed_first: bool,
    },
    CornerSetback {
        target: f64,
    },
    Offset {
        target: f64,
        side: LineContactSide,
    },
    Lines {
        relation: LineRelation,
        shared_endpoints: usize,
    },
    PointOnCircle,
    PinnedLineTangent {
        at_b: bool,
        side: LineContactSide,
    },
    PinnedCircularTangent(CircleContact),
    TangentDistance {
        target: f64,
        far_side: bool,
        contact: super::TangentDistanceContact,
        at_b: Option<bool>,
    },
    PinnedTangentDistance {
        target: f64,
        at_b: bool,
        side: LineContactSide,
    },
    EqualRadius,
    CircleOffset {
        target: f64,
        inward: bool,
    },
    EqualOffset {
        opposite: bool,
    },
    ScalarLength {
        target: f64,
        domain: super::scalar_length::LengthVariableDomain,
    },
    LineTangent(LineContactSide),
    LineEllipseTangent(LineContactSide),
    CircleTangent(CircleContact),
    Distance {
        measure: DistanceMeasure,
        target: f64,
    },
    PointSymmetric,
    LineSymmetric,
    PointLineSymmetric,
    Smooth {
        kinds: [super::smooth::SmoothCurveKind; 2],
        include_curvature: bool,
        /// The angle and the curvature that the join still has to lose.
        gap: [f64; 2],
    },
}
pub(super) struct PreparedConstraint {
    pub projection: Option<super::circular_projection::CircularProjection>,
    pub equation: PlanarEquation,
    pub variables: Vec<usize>,
}
impl PreparedConstraint {
    /// Return the number of scalar residual equations emitted by this prepared constraint.
    pub fn equations(&self) -> usize {
        match self.equation {
            PlanarEquation::Ground(ref positions) => positions.len() * 2,
            PlanarEquation::FixCircle { .. } => 3,
            PlanarEquation::Lines {
                relation: LineRelation::Collinear,
                shared_endpoints,
            } => 2 - shared_endpoints,
            PlanarEquation::Smooth {
                include_curvature, ..
            } => 1 + usize::from(include_curvature),
            _ if self.is_two_row_equation() => 2,
            _ => 1,
        }
    }
    fn is_two_row_equation(&self) -> bool {
        matches!(
            self.equation,
            PlanarEquation::AxisCollinear { .. }
                | PlanarEquation::ArcMidpoint(_)
                | PlanarEquation::Coincident
                | PlanarEquation::PatternPointLink(_)
                | PlanarEquation::Fix(_)
                | PlanarEquation::Midpoint
                | PlanarEquation::PointSymmetric
                | PlanarEquation::LineSymmetric
                | PlanarEquation::PointLineSymmetric
        )
    }
    fn variable_count(&self) -> usize {
        match self.equation {
            PlanarEquation::Ground(ref positions) => positions.len() * 2,
            PlanarEquation::AxisRelation { layouts, .. } => {
                layouts.iter().map(|layout| layout.width()).sum()
            }
            PlanarEquation::AxisCollinear { layouts } => {
                4 + layouts.iter().map(|layout| layout.width()).sum::<usize>()
            }
            PlanarEquation::Smooth { kinds, .. } => kinds.iter().map(|k| k.width()).sum(),
            _ => self.fixed_variable_count(),
        }
    }
    fn fixed_variable_count(&self) -> usize {
        match self.equation {
            PlanarEquation::ScalarLength { .. } | PlanarEquation::AxisAlignment { .. } => 1,
            PlanarEquation::Fix(_)
            | PlanarEquation::EqualRadius
            | PlanarEquation::CircleOffset { .. } => 2,
            PlanarEquation::FixCircle { .. } => 3,
            PlanarEquation::PointOnCircle => 5,
            PlanarEquation::LineEllipseTangent(_) => 9,
            PlanarEquation::PointLineSymmetric => 10,
            PlanarEquation::LineSymmetric | PlanarEquation::EqualOffset { .. } => 12,
            _ => self.fixed_variable_count_mid(),
        }
    }
    fn fixed_variable_count_mid(&self) -> usize {
        if self.is_six_var_equation() {
            return 6;
        }
        match self.equation {
            PlanarEquation::LineTangent(_)
            | PlanarEquation::PinnedLineTangent { .. }
            | PlanarEquation::TangentDistance { .. }
            | PlanarEquation::PinnedTangentDistance { .. } => 7,
            PlanarEquation::PinnedCircularTangent(_)
            | PlanarEquation::ArcMidpoint(_)
            | PlanarEquation::CornerTangent { .. }
            | PlanarEquation::Lines { .. }
            | PlanarEquation::Angle { .. }
            | PlanarEquation::PointSymmetric => 8,
            _ => 4,
        }
    }
    fn is_six_var_equation(&self) -> bool {
        matches!(
            self.equation,
            PlanarEquation::CircleTangent(_)
                | PlanarEquation::ArcCircularity
                | PlanarEquation::ArcLength { .. }
                | PlanarEquation::ArcSweep { .. }
                | PlanarEquation::Midpoint
                | PlanarEquation::PointOnLine
                | PlanarEquation::CornerLine { .. }
                | PlanarEquation::CornerSetback { .. }
                | PlanarEquation::Offset { .. }
        )
    }
}
impl PreparedConstraint {
    fn is_length_unit(&self) -> bool {
        self.is_point_length_unit() || self.is_curve_length_unit()
    }
    fn is_point_length_unit(&self) -> bool {
        matches!(
            self.equation,
            PlanarEquation::Coincident
                | PlanarEquation::Coordinate(_)
                | PlanarEquation::Fix(_)
                | PlanarEquation::FixCircle { .. }
                | PlanarEquation::Ground(_)
                | PlanarEquation::PatternPointLink(_)
                | PlanarEquation::Midpoint
                | PlanarEquation::PointOnLine
                | PlanarEquation::CornerLine { .. }
                | PlanarEquation::CornerSetback { .. }
        )
    }
    fn is_curve_length_unit(&self) -> bool {
        matches!(
            self.equation,
            PlanarEquation::PointOnCircle
                | PlanarEquation::EqualRadius
                | PlanarEquation::CircleOffset { .. }
                | PlanarEquation::EqualOffset { .. }
                | PlanarEquation::ScalarLength { .. }
                | PlanarEquation::Distance { .. }
                | PlanarEquation::ArcLength { .. }
                | PlanarEquation::PointSymmetric
                | PlanarEquation::LineSymmetric
                | PlanarEquation::PointLineSymmetric
                | PlanarEquation::Lines {
                    relation: LineRelation::EqualLength,
                    ..
                }
        )
    }
    fn is_radian_unit(&self) -> bool {
        matches!(
            self.equation,
            PlanarEquation::LineAngle { .. }
                | PlanarEquation::Angle { .. }
                | PlanarEquation::ArcSweep { .. }
                | PlanarEquation::AxisAlignment { .. }
                | PlanarEquation::AxisRelation { .. }
        )
    }
    fn special_equation_unit(&self, row: usize) -> oblikovati_solve::residual::ResidualValueUnit {
        use oblikovati_solve::residual::ResidualValueUnit::{
            Dimensionless, Length, Radians, Unknown,
        };
        match &self.equation {
            PlanarEquation::AxisCollinear { .. } => {
                [Radians, Length].get(row).copied().unwrap_or(Unknown)
            }
            PlanarEquation::Smooth { .. } if row == 0 => Radians,
            PlanarEquation::Lines {
                relation: LineRelation::Parallel | LineRelation::Perpendicular,
                ..
            } => Dimensionless,
            _ => Unknown,
        }
    }
}
impl ResidualSource for PreparedConstraint {
    fn tolerance_kind(&self) -> oblikovati_solve::residual::ResidualTolerance {
        if matches!(
            self.equation,
            PlanarEquation::AxisAlignment { .. } | PlanarEquation::AxisRelation { .. }
        ) {
            return oblikovati_solve::residual::ResidualTolerance::Unitless;
        }
        oblikovati_solve::residual::ResidualTolerance::ModelRelative
    }

    fn equation_tolerance(&self, row: usize) -> oblikovati_solve::residual::ResidualTolerance {
        if matches!(self.equation, PlanarEquation::AxisCollinear { .. }) {
            return if row == 0 {
                oblikovati_solve::residual::ResidualTolerance::Unitless
            } else {
                oblikovati_solve::residual::ResidualTolerance::ModelLength
            };
        }
        self.tolerance_kind()
    }

    fn equation_unit(&self, row: usize) -> oblikovati_solve::residual::ResidualValueUnit {
        use oblikovati_solve::residual::ResidualValueUnit::{Length, Radians, Unknown};
        if row >= self.equations() {
            return Unknown;
        }
        if self.is_length_unit() {
            return Length;
        }
        if self.is_radian_unit() {
            return Radians;
        }
        self.special_equation_unit(row)
    }
    fn evaluate(&self, variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        let expected = self
            .projection
            .as_ref()
            .map_or(self.variable_count(), |layout| layout.input_count());
        if variables.len() != expected {
            return Err(ResidualError::Domain(format!(
                "planar residual received {} variables: expected {}",
                variables.len(),
                expected
            )));
        }
        let projected = self
            .projection
            .as_ref()
            .map(|layout| layout.project(variables))
            .transpose()?;
        let variables = projected.as_deref().unwrap_or(variables);
        eval::evaluate_equation(&self.equation, variables)
    }
}
pub(super) fn point(
    variables: &[DualNumber],
    offset: usize,
) -> Result<DualVector<2>, ResidualError> {
    Ok(DualVector::new([
        variables[offset].clone(),
        variables[offset + 1].clone(),
    ])?)
}
pub(super) fn midpoint(variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
    // Scale before summing so a representable midpoint does not overflow (#3704).
    super::linear_equations::midpoint(variables)
}

pub(super) fn distance(
    variables: &[DualNumber],
    measure: DistanceMeasure,
) -> Result<DualNumber, ResidualError> {
    match measure {
        DistanceMeasure::Aligned => Ok(point(variables, 0)?
            .minus(&point(variables, 2)?)?
            .length()?),
        DistanceMeasure::Horizontal => super::linear_equations::axis_distance(variables, 0),
        DistanceMeasure::Vertical => super::linear_equations::axis_distance(variables, 1),
    }
}

#[cfg(test)]
#[path = "residual_tests.rs"]
mod tests;
