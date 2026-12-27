// SPDX-License-Identifier: GPL-2.0-only
//! Derive conditional affine rows from shared sketch interval equations.
mod drag;
mod nonlinear_drag;
mod rounded;
mod rows;
use super::{Sketch2D, SketchIntervalError, SketchIntervalTarget, SketchPoint2D, SketchRelationId};
use crate::parameter::ParameterCollection;
pub use drag::{DEFAULT_AFFINE_DRAG_LIMITS, SketchDragDecline, SketchDragOutcome};

use oblikovati_solve::affine_preference::{
    AffineLimits, AffinePreferenceCertificate, AffinePreferenceError, AffinePreferenceInput,
    CertifiedCoordinate, certify_affine_preference,
};
use std::{collections::BTreeSet, error::Error, fmt};

/// A local affine system conditional on interval arithmetic and supplied targets.
/// Projected document anchors are included only when supplied via `conditional_affine_system_with_anchors`.
/// Example: `system.bounds()`.
#[derive(Clone, Debug)]
pub struct ConditionalSketchAffineSystem {
    coefficients: Vec<Vec<f64>>,
    right_hand_side: Vec<f64>,
    relations: Vec<(SketchRelationId, usize)>,
    bounds: Vec<[f64; 2]>,
    anchor: Vec<f64>,
    targets: Vec<SketchIntervalTarget>,
    projected_anchors: Vec<(usize, f64)>,
}
impl ConditionalSketchAffineSystem {
    /// Read equation coefficients; example: `system.coefficients()`.
    pub fn coefficients(&self) -> &[Vec<f64>] {
        &self.coefficients
    }
    /// Read equation right sides; example: `system.right_hand_side()`.
    pub fn right_hand_side(&self) -> &[f64] {
        &self.right_hand_side
    }
    /// Read row identities; example: `system.relations()`.
    pub fn relations(&self) -> &[(SketchRelationId, usize)] {
        &self.relations
    }
    /// Read the finite domain for which the rows apply; example: `system.bounds()`.
    pub fn bounds(&self) -> &[[f64; 2]] {
        &self.bounds
    }
    /// Read the evaluation anchor; example: `system.anchor()`.
    pub fn anchor(&self) -> &[f64] {
        &self.anchor
    }
    /// Read caller-supplied target bounds; example: `system.targets()`.
    pub fn targets(&self) -> &[SketchIntervalTarget] {
        &self.targets
    }

    /// Certify the supplied point preferences when their optimum is inside the box.
    /// Example: `system.certify_optimum(&[(0, 1.0)], limits, || false)?`.
    /// The result remains conditional and does not include projected document anchors.
    pub fn certify_optimum(
        &self,
        preferences: &[(usize, f64)],
        limits: AffineLimits,
        cancelled: impl FnMut() -> bool,
    ) -> Result<ConditionalSketchAffineOptimum, SketchAffineError> {
        let input = AffinePreferenceInput {
            equations: &self.coefficients,
            right_hand_side: &self.right_hand_side,
            initial: &self.anchor,
            targets: preferences,
        };
        let certificate = certify_affine_preference(input, limits, cancelled)
            .map_err(SketchAffineError::Solve)?;
        check_domain(&self.bounds, certificate.coordinates())?;
        Ok(ConditionalSketchAffineOptimum {
            system: self.clone(),
            certificate,
        })
    }
}

/// An affine optimum inside the stated domain, under the system's assumptions.
/// This is a snapshot: callers must check source changes before using it.
#[derive(Clone, Debug)]
pub struct ConditionalSketchAffineOptimum {
    system: ConditionalSketchAffineSystem,
    certificate: AffinePreferenceCertificate,
}
impl ConditionalSketchAffineOptimum {
    /// Read the retained domain and source assumptions; example: `optimum.system()`.
    pub fn system(&self) -> &ConditionalSketchAffineSystem {
        &self.system
    }
    /// Read exact-optimum enclosures, not verified rounded geometry; example: `optimum.coordinates()`.
    pub fn coordinates(&self) -> &[CertifiedCoordinate] {
        self.certificate.coordinates()
    }
    /// Guaranteed binary64 upper bound on max |rounded - exact|; example: `optimum.coordinate_error_upper()`.
    pub fn coordinate_error_upper(&self) -> f64 {
        self.certificate.coordinate_error_upper()
    }
    /// Guaranteed binary64 upper bound on max affine equation residual at rounded coordinates.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::ConditionalSketchAffineOptimum) { let _ = opt.residual_upper(); }
    /// ```
    pub fn residual_upper(&self) -> f64 {
        self.certificate.residual_upper()
    }
}

/// Verified rounded binary64 sketch geometry backed by an exact affine optimum certificate.
#[derive(Clone, Debug)]
pub struct CertifiedRoundedSketchOptimum {
    candidate: Sketch2D,
    certificate: ConditionalSketchAffineOptimum,
    coordinate_error_upper: f64,
    residual_upper: f64,
    sketch_residual_upper: f64,
    tolerance: f64,
}

fn check_domain(
    bounds: &[[f64; 2]],
    coordinates: &[CertifiedCoordinate],
) -> Result<(), SketchAffineError> {
    if bounds.len() != coordinates.len() {
        return Err(domain_length_mismatch(coordinates.len(), bounds.len()));
    }
    for (index, (domain, coordinate)) in bounds.iter().zip(coordinates).enumerate() {
        let output = coordinate.bounds();
        if output[0] < domain[0] || output[1] > domain[1] {
            return Err(SketchAffineError::OutsideDomain {
                index,
                output,
                domain: *domain,
            });
        }
    }
    Ok(())
}

fn domain_length_mismatch(coords: usize, bounds: usize) -> SketchAffineError {
    SketchAffineError::Input(format!(
        "affine optimum has {coords} coordinates and {bounds} domain intervals: expected equal lengths"
    ))
}

/// Failure to derive conditional rows; example: `SketchAffineError::Input(message)`.
#[derive(Debug)]
pub enum SketchAffineError {
    Input(String),
    Interval(SketchIntervalError),
    Solve(AffinePreferenceError),
    OutsideDomain {
        index: usize,
        output: [f64; 2],
        domain: [f64; 2],
    },
    Indeterminate {
        relation: SketchRelationId,
        equation: usize,
        field: &'static str,
        bounds: [f64; 2],
    },
    ToleranceExceeded {
        coordinate_error_upper: f64,
        residual_upper: f64,
        tolerance: f64,
    },
    Arithmetic(String),
}
impl fmt::Display for SketchAffineError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(message) | Self::Arithmetic(message) => out.write_str(message),
            Self::Interval(error) => write!(out, "sketch affine interval: {error}"),
            Self::Solve(error) => write!(out, "sketch affine optimum: {error}"),
            Self::OutsideDomain { .. } | Self::Indeterminate { .. } => self.fmt_domain_error(out),
            Self::ToleranceExceeded {
                coordinate_error_upper,
                residual_upper,
                tolerance,
            } => write!(
                out,
                "affine rounded bounds (coord_err<={coordinate_error_upper:?}, residual<={residual_upper:?}): expected both <= {tolerance:?}"
            ),
        }
    }
}
impl SketchAffineError {
    fn fmt_domain_error(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideDomain {
                index,
                output,
                domain,
            } => write!(
                out,
                "affine optimum coordinate {index} {output:?}: expected enclosure inside domain {domain:?}"
            ),
            Self::Indeterminate { .. } => self.fmt_indeterminate(out),
            _ => Ok(()),
        }
    }

    fn fmt_indeterminate(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::Indeterminate {
            relation,
            equation,
            field,
            bounds,
        } = self
        {
            return write!(
                out,
                "affine row {relation:?}/{equation} {field} {bounds:?}: expected one finite binary64 value"
            );
        }
        Ok(())
    }
}
impl Error for SketchAffineError {}

type DerivedAffineRows = (Vec<Vec<f64>>, Vec<f64>, Vec<(SketchRelationId, usize)>);

impl Sketch2D {
    /// Derive local rows from interval equations over a finite box.
    /// Example: `sketch.conditional_affine_system(&parameters, &bounds, &anchor, &targets)?`.
    /// This is conditional evidence, not a sketch, target-source or drag certificate.
    pub fn conditional_affine_system(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        anchor: &[f64],
        targets: &[SketchIntervalTarget],
    ) -> Result<ConditionalSketchAffineSystem, SketchAffineError> {
        self.conditional_affine_system_with_anchors(parameters, bounds, anchor, targets, &[])
    }

    /// Derive local rows from interval equations over a finite box, pinning projected anchors.
    /// Example: `sketch.conditional_affine_system_with_anchors(&parameters, &bounds, &anchor, &targets, &anchors)?`.
    pub fn conditional_affine_system_with_anchors(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        anchor: &[f64],
        targets: &[SketchIntervalTarget],
        projected_anchors: &[SketchPoint2D],
    ) -> Result<ConditionalSketchAffineSystem, SketchAffineError> {
        let (mut coefficients, mut right_hand_side, relations) =
            self.derive_affine_rows(parameters, bounds, anchor, targets)?;
        let projected = append_projected_anchor_rows(
            self,
            projected_anchors,
            anchor.len(),
            &mut coefficients,
            &mut right_hand_side,
        )?;
        Ok(build_affine_system(
            coefficients,
            right_hand_side,
            relations,
            bounds,
            anchor,
            targets,
            projected,
        ))
    }

    fn derive_affine_rows(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        anchor: &[f64],
        targets: &[SketchIntervalTarget],
    ) -> Result<DerivedAffineRows, SketchAffineError> {
        validate_anchor(bounds, anchor)?;
        let domain = self
            .interval_equations_with_targets(parameters, bounds, targets)
            .map_err(SketchAffineError::Interval)?;
        let point: Vec<_> = anchor.iter().map(|&value| [value, value]).collect();
        let at_anchor = self
            .interval_equations_with_targets(parameters, &point, targets)
            .map_err(SketchAffineError::Interval)?;
        rows::derive(&domain, &at_anchor, anchor)
    }
}

fn build_affine_system(
    coefficients: Vec<Vec<f64>>,
    right_hand_side: Vec<f64>,
    relations: Vec<(SketchRelationId, usize)>,
    bounds: &[[f64; 2]],
    anchor: &[f64],
    targets: &[SketchIntervalTarget],
    projected_anchors: Vec<(usize, f64)>,
) -> ConditionalSketchAffineSystem {
    ConditionalSketchAffineSystem {
        coefficients,
        right_hand_side,
        relations,
        bounds: bounds.to_vec(),
        anchor: anchor.to_vec(),
        targets: targets.to_vec(),
        projected_anchors,
    }
}

fn append_projected_anchor_rows(
    sketch: &Sketch2D,
    projected_anchors: &[SketchPoint2D],
    columns: usize,
    coefficients: &mut Vec<Vec<f64>>,
    right_hand_side: &mut Vec<f64>,
) -> Result<Vec<(usize, f64)>, SketchAffineError> {
    let mut seen = BTreeSet::new();
    let mut pinned = Vec::with_capacity(projected_anchors.len() * 2);
    for anchor in projected_anchors {
        let index = validated_projected_anchor_index(sketch, anchor, &mut seen)?;
        push_pinned_anchor(
            index,
            anchor.position,
            columns,
            coefficients,
            right_hand_side,
            &mut pinned,
        );
    }
    Ok(pinned)
}

fn push_pinned_anchor(
    index: usize,
    position: [f64; 2],
    columns: usize,
    coefficients: &mut Vec<Vec<f64>>,
    right_hand_side: &mut Vec<f64>,
    pinned: &mut Vec<(usize, f64)>,
) {
    for (axis, value) in position.into_iter().enumerate() {
        let col = index * 2 + axis;
        let mut row = vec![0.0; columns];
        row[col] = 1.0;
        coefficients.push(row);
        right_hand_side.push(value);
        pinned.push((col, value));
    }
}

fn validated_projected_anchor_index(
    sketch: &Sketch2D,
    anchor: &SketchPoint2D,
    seen: &mut BTreeSet<super::SketchEntityId>,
) -> Result<usize, SketchAffineError> {
    if !seen.insert(anchor.id) || !anchor.position.iter().all(|value| value.is_finite()) {
        return Err(SketchAffineError::Input(format!(
            "projected anchor {anchor:?}: expected a unique point with finite coordinates"
        )));
    }
    sketch
        .points()
        .iter()
        .position(|p| p.id == anchor.id)
        .ok_or_else(|| {
            SketchAffineError::Input(format!(
                "projected anchor {:?}: expected an owned point",
                anchor.id
            ))
        })
}

fn validate_anchor(bounds: &[[f64; 2]], anchor: &[f64]) -> Result<(), SketchAffineError> {
    if bounds.len() != anchor.len() {
        return Err(SketchAffineError::Input(format!(
            "affine anchor has {} coordinates and box has {}: expected equal lengths",
            anchor.len(),
            bounds.len()
        )));
    }
    for (index, (&value, &[lo, hi])) in anchor.iter().zip(bounds).enumerate() {
        if !value.is_finite() || !lo.is_finite() || !hi.is_finite() || lo > value || value > hi {
            return Err(SketchAffineError::Input(format!(
                "affine anchor {index} value {value:?} and box [{lo:?}, {hi:?}]: expected finite ordered bounds containing the value"
            )));
        }
    }
    Ok(())
}

// Names that only the tests use.
#[cfg(test)]
pub(crate) use nonlinear_drag::{CertifiedDragKind, ConstrainedDragOutcome};
