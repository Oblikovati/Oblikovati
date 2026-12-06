// SPDX-License-Identifier: GPL-2.0-only
use super::{SketchConstraintId, SketchEntityId, SketchError};
use oblikovati_solve::{nonlinear::SolveError, residual::EvaluationError};

/// Complete source identity; an arc invariant belongs to its entity, not an authored constraint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchRelationId {
    Authored(SketchConstraintId),
    ArcCircularity(SketchEntityId),
    PatternPointLink(SketchEntityId),
    PatternRadiusLink(SketchEntityId),
    EquationCurve(SketchEntityId),
}
impl SketchRelationId {
    pub(super) fn authored(self) -> Option<SketchConstraintId> {
        match self {
            Self::Authored(id) => Some(id),
            Self::ArcCircularity(_)
            | Self::PatternPointLink(_)
            | Self::PatternRadiusLink(_)
            | Self::EquationCurve(_) => None,
        }
    }
}
pub(super) fn source_failure(origins: &[SketchRelationId], cause: SolveError) -> SketchError {
    if let SolveError::Evaluation(EvaluationError::Source { block, .. }) = &cause
        && let Some(origin) = origins.get(*block)
        && let SolveError::Evaluation(cause) = cause
    {
        return match *origin {
            SketchRelationId::Authored(constraint) => SketchError::Residual { constraint, cause },
            SketchRelationId::ArcCircularity(arc) => SketchError::ArcCircularity { arc, cause },
            SketchRelationId::PatternRadiusLink(member) => {
                SketchError::PatternRadiusLink { member, cause }
            }
            SketchRelationId::PatternPointLink(member) => {
                SketchError::PatternPointLink { member, cause }
            }
            SketchRelationId::EquationCurve(_) => SolveError::Evaluation(cause).into(),
        };
    }
    cause.into()
}
