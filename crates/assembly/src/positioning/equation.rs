// SPDX-License-Identifier: GPL-2.0-only
//! The equations between two placed frames, with derivatives for the shared solver (ADR-0050).
//!
//! In each equation `a` and `b` are the two sides. The gap is the distance from `a` to `b` along
//! the direction of `a`, thus a positive gap is a clearance in front of the face `a`.

use super::{primitive::Primitive, vector::Vec3};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::{ResidualError, ResidualTolerance},
};

type Dual3 = DualVector<3>;
type Rows = Result<Vec<DualNumber>, ResidualError>;

/// One geometric condition; the relationships are lists of these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Equation {
    /// The directions are equal, or opposed for a sense of -1.
    SameDirection {
        sense: f64,
    },
    /// The directions are parallel in one of the two senses.
    Parallel,
    /// The directions are square to each other.
    Square,
    Gap {
        value: f64,
    },
    /// The point of `b` is at the gap in front of the point of `a`.
    Seated {
        gap: f64,
    },
    /// The point of `b` is on the axis of `a`.
    OnAxis,
    /// The point of `b` has this distance from the axis of `a`.
    FromAxis {
        distance: f64,
    },
    /// The two points have this distance.
    Apart {
        distance: f64,
    },
    /// The unsigned angle between the directions.
    Opening {
        angle: f64,
    },
    /// The signed angle between the directions about the direction of the third side.
    Swing {
        angle: f64,
    },
    /// The signed angle between the cross directions about the direction of `a`.
    Roll {
        angle: f64,
    },
    /// The motion of `b` is `ratio` times the motion of `a`.
    Coupled {
        a: Motion,
        b: Motion,
        ratio: f64,
    },
}

/// The motion that a coupling reads on one side: about its direction, or along it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Motion {
    Turn,
    Shift,
}

/// A frame that moves with the variables of the solver.
pub(crate) struct MovedFrame {
    /// The frame before the motion.
    pub(crate) base: Primitive,
    pub(crate) at: Dual3,
    pub(crate) along: Dual3,
    pub(crate) across: Dual3,
    /// The axis of the motion times the tangent of half its angle.
    pub(crate) half_turn: Dual3,
}

impl Equation {
    /// The number of rows of the equation.
    pub(crate) const fn count(self) -> usize {
        match self {
            Self::SameDirection { .. } | Self::Parallel | Self::Seated { .. } | Self::OnAxis => 3,
            _ => 1,
        }
    }

    /// Rows in cm and rows without a unit have different convergence limits.
    pub(crate) const fn tolerance(self) -> ResidualTolerance {
        match self {
            Self::Gap { .. }
            | Self::Seated { .. }
            | Self::OnAxis
            | Self::FromAxis { .. }
            | Self::Apart { .. }
            | Self::Coupled {
                b: Motion::Shift, ..
            } => ResidualTolerance::ModelLength,
            _ => ResidualTolerance::Unitless,
        }
    }

    pub(crate) fn rows(self, a: &MovedFrame, b: &MovedFrame, third: Option<&MovedFrame>) -> Rows {
        match self {
            Self::SameDirection { sense } => all(&a.along.minus(&b.along.scaled(sense)?)?),
            Self::Parallel => all(&a.along.cross(&b.along)?),
            Self::Square => one(a.along.dot(&b.along)?),
            Self::Roll { angle } => signed(&a.across, &b.across, &a.along, angle),
            Self::Opening { angle } => {
                let sine = a.along.cross(&b.along)?.length()?;
                one(sine.atan2(&a.along.dot(&b.along)?)?.shifted(-angle)?)
            }
            Self::Swing { angle } => swing_row(a, b, third, angle),
            Self::Coupled {
                a: first,
                b: second,
                ratio,
            } => one(travel(b, second)?.minus(&travel(a, first)?.scaled(ratio)?)?),
            _ => self.position_rows(a, &b.at.minus(&a.at)?),
        }
    }
}

fn swing_row(a: &MovedFrame, b: &MovedFrame, third: Option<&MovedFrame>, angle: f64) -> Rows {
    let about = third
        .ok_or_else(|| ResidualError::Domain("signed angle: expected a third reference".into()))?;
    signed(&a.along, &b.along, &about.along, angle)
}

impl Equation {
    fn position_rows(self, a: &MovedFrame, offset: &Dual3) -> Rows {
        match self {
            Self::Gap { value } => one(offset.dot(&a.along)?.shifted(-value)?),
            Self::Seated { gap } => all(&offset.minus(&a.along.scaled(gap)?)?),
            Self::OnAxis => all(&offset.cross(&a.along)?),
            Self::FromAxis { distance } => {
                one(offset.cross(&a.along)?.length()?.shifted(-distance)?)
            }
            Self::Apart { distance } => one(offset.length()?.shifted(-distance)?),
            other => Err(ResidualError::Domain(format!(
                "equation {other:?}: expected an equation of positions"
            ))),
        }
    }
}

fn one(row: DualNumber) -> Rows {
    Ok(vec![row])
}

fn all(rows: &Dual3) -> Rows {
    Ok(rows.components().to_vec())
}

/// The difference to the target in (-pi, pi], thus a target after a half turn is also reached.
fn signed(from: &Dual3, to: &Dual3, about: &Dual3, target: f64) -> Rows {
    let sine = from.cross(to)?.dot(about)?;
    let angle = sine.atan2(&from.dot(to)?)?;
    let excess = angle.value() - target;
    let turns = (excess / std::f64::consts::TAU).round();
    one(angle.shifted(-target - turns * std::f64::consts::TAU)?)
}

/// How far the frame turned about its own direction (radians), or moved along it (cm).
fn travel(frame: &MovedFrame, motion: Motion) -> Result<DualNumber, ResidualError> {
    let base = constant(frame.base.along)?;
    Ok(match motion {
        Motion::Turn => {
            let half = frame.half_turn.dot(&base)?;
            half.atan2(&DualNumber::constant(1.0)?)?.scaled(2.0)?
        }
        Motion::Shift => frame.at.minus(&constant(frame.base.at)?)?.dot(&base)?,
    })
}

pub(crate) fn constant(value: Vec3) -> Result<Dual3, ResidualError> {
    let [x, y, z] = value;
    Ok(DualVector::new([
        DualNumber::constant(x)?,
        DualNumber::constant(y)?,
        DualNumber::constant(z)?,
    ])?)
}
