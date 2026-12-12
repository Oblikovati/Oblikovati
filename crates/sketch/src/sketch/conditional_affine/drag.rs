// SPDX-License-Identifier: GPL-2.0-only
//! Certified constraint-preserving 2D sketch point drag backed by conditional affine KKT certificates.
use super::{CertifiedRoundedSketchOptimum, SketchAffineError};
use crate::{
    parameter::ParameterCollection,
    sketch::{
        DistanceMeasure, PlanarConstraint, Sketch2D, SketchEntityId, SketchError,
        SketchIntervalError, SketchIntervalTarget, SketchPoint2D, SketchRelationId,
        conditional_parameter_bound,
    },
};
use oblikovati_solve::{
    affine_preference::{AffineLimits, AffinePreferenceError},
    nonlinear::SolveOptions,
};
use std::collections::BTreeSet;

/// Default bounded resource limits for interactive affine sketch drag certification.
pub const DEFAULT_AFFINE_DRAG_LIMITS: AffineLimits = AffineLimits {
    max_order: 128,
    max_bits: 4096,
};

/// Explicit decline reason when a sketch drag cannot be soundly certified.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchDragDecline {
    BlockedAnchor {
        point: SketchEntityId,
        anchor: [f64; 2],
        target: [f64; 2],
    },
    UncertifiedRelation {
        relation: SketchRelationId,
    },
    Indeterminate {
        cause: String,
    },
    Inconsistent,
    OutsideDomain,
    ToleranceExceeded {
        coordinate_error_upper: f64,
        residual_upper: f64,
        tolerance: f64,
    },
    ResourceLimit(String),
    SingularConstraint {
        rows: usize,
        rank: usize,
    },
    NonMinimalStationary {
        min_eigenvalue: f64,
    },
    IndeterminateCurvature {
        min_eigenvalue: f64,
    },
    UnavailableCoordinate {
        free_directions: usize,
    },
    NotConverged {
        kkt_residual: f64,
    },
    Cancelled,
    InvalidInput(String),
}

/// Outcome of attempting to certify a constraint-preserving 2D sketch drag.
#[derive(Clone, Debug)]
pub enum SketchDragOutcome {
    Certified(Box<CertifiedRoundedSketchOptimum>),
    Declined(SketchDragDecline),
}

impl Sketch2D {
    /// Certify a constraint-preserving best-fit drag for `targets` under `anchors`.
    /// Example: `sketch.certify_point_drag(&parameters, &anchors, &targets, options, limits, || false)?`.
    /// Uncertified, nonlinear, singular, inconsistent, or blocked cases explicitly decline without mutating `self`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.certify_point_drag(/* ... */);
    /// ```
    pub fn certify_point_drag(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        targets: &[SketchPoint2D],
        options: SolveOptions,
        limits: AffineLimits,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<SketchDragOutcome, SketchError> {
        let preferences = validate_drag_targets(self, targets)?;
        validate_drag_anchors(self, anchors)?;
        if cancelled() {
            return Ok(SketchDragOutcome::Declined(SketchDragDecline::Cancelled));
        }
        if let Some(decline) = blocked_anchor(anchors, targets) {
            return Ok(SketchDragOutcome::Declined(decline));
        }
        let initial = self.variable_values();
        if initial.iter().any(|v| !v.is_finite()) {
            return Ok(SketchDragOutcome::Declined(
                SketchDragDecline::InvalidInput(
                    "sketch variables: expected finite initial coordinates".into(),
                ),
            ));
        }
        let interval_targets = match axis_distance_targets(self, parameters) {
            Ok(targets) => targets,
            Err(decline) => return Ok(SketchDragOutcome::Declined(decline)),
        };
        let bounds = match drag_domain_box(&initial, &preferences, self, anchors) {
            Ok(bounds) => bounds,
            Err(decline) => return Ok(SketchDragOutcome::Declined(decline)),
        };
        let system = match self.conditional_affine_system_with_anchors(
            parameters,
            &bounds,
            &initial,
            &interval_targets,
            anchors,
        ) {
            Ok(system) => system,
            Err(error) => return Ok(SketchDragOutcome::Declined(decline_from_affine(error))),
        };
        let optimum = match system.certify_optimum(&preferences, limits, cancelled) {
            Ok(optimum) => optimum,
            Err(error) => return Ok(SketchDragOutcome::Declined(decline_from_affine(error))),
        };
        match optimum.verify_rounded(self, parameters, options.relative_tolerance) {
            Ok(certified) => Ok(SketchDragOutcome::Certified(Box::new(certified))),
            Err(error) => Ok(SketchDragOutcome::Declined(decline_from_affine(error))),
        }
    }
}

pub(super) fn validate_drag_targets(
    sketch: &Sketch2D,
    targets: &[SketchPoint2D],
) -> Result<Vec<(usize, f64)>, SketchError> {
    if targets.is_empty() {
        return Err(SketchError::Definition(
            "drag targets []: expected at least one preferred point".into(),
        ));
    }
    let mut seen = BTreeSet::new();
    let mut preferences = Vec::with_capacity(targets.len() * 2);
    for target in targets {
        if !seen.insert(target.id) || !target.position.iter().all(|value| value.is_finite()) {
            return Err(SketchError::Definition(format!(
                "drag target {target:?}: expected a unique point with finite coordinates"
            )));
        }
        let index = point_index(sketch, target.id)?;
        preferences.push((index * 2, target.position[0]));
        preferences.push((index * 2 + 1, target.position[1]));
    }
    Ok(preferences)
}

pub(super) fn validate_drag_anchors(
    sketch: &Sketch2D,
    anchors: &[SketchPoint2D],
) -> Result<(), SketchError> {
    let mut seen = BTreeSet::new();
    for anchor in anchors {
        if !seen.insert(anchor.id) || !anchor.position.iter().all(|value| value.is_finite()) {
            return Err(SketchError::Definition(format!(
                "drag anchor {anchor:?}: expected a unique point with finite coordinates"
            )));
        }
        point_index(sketch, anchor.id)?;
    }
    Ok(())
}

fn point_index(sketch: &Sketch2D, id: SketchEntityId) -> Result<usize, SketchError> {
    sketch
        .points()
        .iter()
        .position(|point| point.id == id)
        .ok_or_else(|| {
            SketchError::Definition(format!("drag point {id:?}: expected an owned point"))
        })
}

pub(super) fn blocked_anchor(
    anchors: &[SketchPoint2D],
    targets: &[SketchPoint2D],
) -> Option<SketchDragDecline> {
    for target in targets {
        if let Some(anchor) = anchors.iter().find(|anchor| anchor.id == target.id)
            && anchor.position != target.position
        {
            return Some(SketchDragDecline::BlockedAnchor {
                point: target.id,
                anchor: anchor.position,
                target: target.position,
            });
        }
    }
    None
}

fn axis_distance_targets(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
) -> Result<Vec<SketchIntervalTarget>, SketchDragDecline> {
    let mut targets = Vec::new();
    for (constraint, parameter) in sketch.dimensional_constraints() {
        if matches!(
            constraint.relation,
            PlanarConstraint::Distance {
                measure: DistanceMeasure::Horizontal | DistanceMeasure::Vertical,
                ..
            }
        ) {
            let bound = conditional_parameter_bound(parameters, parameter)
                .map_err(|cause| SketchDragDecline::Indeterminate { cause })?;
            targets.push(SketchIntervalTarget {
                relation: SketchRelationId::Authored(constraint.id),
                parameter,
                bounds: bound.bounds(),
            });
        }
    }
    Ok(targets)
}

pub(super) fn drag_domain_box(
    initial: &[f64],
    preferences: &[(usize, f64)],
    sketch: &Sketch2D,
    anchors: &[SketchPoint2D],
) -> Result<Vec<[f64; 2]>, SketchDragDecline> {
    let mut span = 0.0_f64;
    for &(col, target) in preferences {
        span = span.max((target - initial[col]).abs());
    }
    for anchor in anchors {
        if let Some(index) = sketch.points().iter().position(|p| p.id == anchor.id) {
            span = span
                .max((anchor.position[0] - initial[index * 2]).abs())
                .max((anchor.position[1] - initial[index * 2 + 1]).abs());
        }
    }
    let margin = (span * 4.0).max(16.0);
    if !margin.is_finite() {
        return Err(SketchDragDecline::InvalidInput(format!(
            "drag domain margin {margin:?}: expected finite span"
        )));
    }
    let mut bounds: Vec<[f64; 2]> = initial
        .iter()
        .map(|&value| [value - margin, value + margin])
        .collect();
    for &(col, target) in preferences {
        bounds[col][0] = bounds[col][0].min(target);
        bounds[col][1] = bounds[col][1].max(target);
    }
    if bounds
        .iter()
        .any(|[lo, hi]| !lo.is_finite() || !hi.is_finite() || lo > hi)
    {
        return Err(SketchDragDecline::InvalidInput(
            "drag domain box: expected finite ordered bounds".into(),
        ));
    }
    Ok(bounds)
}

fn decline_from_affine(error: SketchAffineError) -> SketchDragDecline {
    match error {
        SketchAffineError::Interval(SketchIntervalError::Unsupported(relation)) => {
            SketchDragDecline::UncertifiedRelation { relation }
        }
        SketchAffineError::Interval(other) => SketchDragDecline::Indeterminate {
            cause: other.to_string(),
        },
        SketchAffineError::Solve(AffinePreferenceError::Inconsistent) => {
            SketchDragDecline::Inconsistent
        }
        SketchAffineError::Solve(AffinePreferenceError::Cancelled) => SketchDragDecline::Cancelled,
        SketchAffineError::Solve(AffinePreferenceError::Limit(cause)) => {
            SketchDragDecline::ResourceLimit(cause)
        }
        SketchAffineError::Solve(other) => SketchDragDecline::Indeterminate {
            cause: other.to_string(),
        },
        SketchAffineError::OutsideDomain { .. } => SketchDragDecline::OutsideDomain,
        SketchAffineError::ToleranceExceeded {
            coordinate_error_upper,
            residual_upper,
            tolerance,
        } => SketchDragDecline::ToleranceExceeded {
            coordinate_error_upper,
            residual_upper,
            tolerance,
        },
        SketchAffineError::Indeterminate { .. } | SketchAffineError::Arithmetic(_) => {
            SketchDragDecline::Indeterminate {
                cause: error.to_string(),
            }
        }
        SketchAffineError::Input(cause) => SketchDragDecline::InvalidInput(cause),
    }
}
