// SPDX-License-Identifier: GPL-2.0-only
//! Derive conditional affine rows from shared sketch interval equations.
mod drag;
mod nonlinear_drag;
mod rounded;
mod rows;
use super::{Sketch2D, SketchIntervalError, SketchIntervalTarget, SketchPoint2D, SketchRelationId};
use crate::parameter::ParameterCollection;
pub use drag::{DEFAULT_AFFINE_DRAG_LIMITS, SketchDragDecline, SketchDragOutcome};
pub use nonlinear_drag::{CertifiedConstrainedDrag, CertifiedDragKind, ConstrainedDragOutcome};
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
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.coefficients(/* ... */);
    /// ```
    pub fn coefficients(&self) -> &[Vec<f64>] {
        &self.coefficients
    }
    /// Read equation right sides; example: `system.right_hand_side()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.right_hand_side(/* ... */);
    /// ```
    pub fn right_hand_side(&self) -> &[f64] {
        &self.right_hand_side
    }
    /// Read row identities; example: `system.relations()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.relations(/* ... */);
    /// ```
    pub fn relations(&self) -> &[(SketchRelationId, usize)] {
        &self.relations
    }
    /// Read the finite domain for which the rows apply; example: `system.bounds()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.bounds(/* ... */);
    /// ```
    pub fn bounds(&self) -> &[[f64; 2]] {
        &self.bounds
    }
    /// Read the evaluation anchor; example: `system.anchor()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.anchor(/* ... */);
    /// ```
    pub fn anchor(&self) -> &[f64] {
        &self.anchor
    }
    /// Read caller-supplied target bounds; example: `system.targets()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.targets(/* ... */);
    /// ```
    pub fn targets(&self) -> &[SketchIntervalTarget] {
        &self.targets
    }

    /// Certify the supplied point preferences when their optimum is inside the box.
    /// Example: `system.certify_optimum(&[(0, 1.0)], limits, || false)?`.
    /// The result remains conditional and does not include projected document anchors.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.certify_optimum(/* ... */);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.system(/* ... */);
    /// ```
    pub fn system(&self) -> &ConditionalSketchAffineSystem {
        &self.system
    }
    /// Read exact-optimum enclosures, not verified rounded geometry; example: `optimum.coordinates()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.coordinates(/* ... */);
    /// ```
    pub fn coordinates(&self) -> &[CertifiedCoordinate] {
        self.certificate.coordinates()
    }
    /// Guaranteed binary64 upper bound on max |rounded - exact|; example: `optimum.coordinate_error_upper()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.coordinate_error_upper(/* ... */);
    /// ```
    pub fn coordinate_error_upper(&self) -> f64 {
        self.certificate.coordinate_error_upper()
    }
    /// Guaranteed binary64 upper bound on max affine equation residual at rounded coordinates.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.residual_upper(/* ... */);
    /// ```
    pub fn residual_upper(&self) -> f64 {
        self.certificate.residual_upper()
    }
    /// Verify stored binary64 rounded coordinates and sketch equation residuals against `tolerance`.
    /// Example: `optimum.verify_rounded(&sketch, &parameters, 1e-10)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.verify_rounded(/* ... */);
    /// ```
    pub fn verify_rounded(
        &self,
        sketch: &Sketch2D,
        parameters: &ParameterCollection<u64>,
        tolerance: f64,
    ) -> Result<CertifiedRoundedSketchOptimum, SketchAffineError> {
        let coordinate_error_upper = self.certificate.coordinate_error_upper();
        let residual_upper = self.certificate.residual_upper();
        let rounded = self
            .certificate
            .verify_rounded_tolerance(tolerance)
            .map_err(|error| match error {
                AffinePreferenceError::Verification(_) => SketchAffineError::ToleranceExceeded {
                    coordinate_error_upper,
                    residual_upper,
                    tolerance,
                },
                other => SketchAffineError::Solve(other),
            })?;
        verify_rounded_in_domain(&self.system.bounds, &rounded)?;
        verify_projected_anchors(&self.system.projected_anchors, &rounded, tolerance)?;
        let point_box: Vec<_> = rounded.iter().map(|&v| [v, v]).collect();
        let rows = sketch
            .interval_equations_with_targets(parameters, &point_box, &self.system.targets)
            .map_err(SketchAffineError::Interval)?;
        let mut sketch_residual_upper = 0.0_f64;
        for row in &rows {
            let bound = row.value[0].abs().max(row.value[1].abs());
            if !bound.is_finite() {
                return Err(SketchAffineError::Arithmetic(format!(
                    "rounded sketch residual {:?}/{}: expected finite interval",
                    row.relation, row.equation
                )));
            }
            sketch_residual_upper = sketch_residual_upper.max(bound);
        }
        if sketch_residual_upper > tolerance {
            return Err(SketchAffineError::ToleranceExceeded {
                coordinate_error_upper,
                residual_upper: residual_upper.max(sketch_residual_upper),
                tolerance,
            });
        }
        let candidate = sketch
            .candidate_values(&rounded)
            .map_err(|e| SketchAffineError::Input(e.to_string()))?;
        Ok(CertifiedRoundedSketchOptimum {
            candidate,
            certificate: self.clone(),
            coordinate_error_upper,
            residual_upper,
            sketch_residual_upper,
            tolerance,
        })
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

fn verify_rounded_in_domain(bounds: &[[f64; 2]], rounded: &[f64]) -> Result<(), SketchAffineError> {
    for (index, (domain, &value)) in bounds.iter().zip(rounded).enumerate() {
        if !value.is_finite() || value < domain[0] || value > domain[1] {
            return Err(SketchAffineError::OutsideDomain {
                index,
                output: [value, value],
                domain: *domain,
            });
        }
    }
    Ok(())
}

fn verify_projected_anchors(
    anchors: &[(usize, f64)],
    rounded: &[f64],
    tolerance: f64,
) -> Result<(), SketchAffineError> {
    for &(col, expected) in anchors {
        let error = (rounded[col] - expected).abs();
        if !error.is_finite() || error > tolerance {
            return Err(SketchAffineError::ToleranceExceeded {
                coordinate_error_upper: error,
                residual_upper: error,
                tolerance,
            });
        }
    }
    Ok(())
}

fn check_domain(
    bounds: &[[f64; 2]],
    coordinates: &[CertifiedCoordinate],
) -> Result<(), SketchAffineError> {
    if bounds.len() != coordinates.len() {
        return Err(SketchAffineError::Input(format!(
            "affine optimum has {} coordinates and {} domain intervals: expected equal lengths",
            coordinates.len(),
            bounds.len()
        )));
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
            Self::OutsideDomain {
                index,
                output,
                domain,
            } => write!(
                out,
                "affine optimum coordinate {index} {output:?}: expected enclosure inside domain {domain:?}"
            ),
            Self::Indeterminate {
                relation,
                equation,
                field,
                bounds,
            } => write!(
                out,
                "affine row {relation:?}/{equation} {field} {bounds:?}: expected one finite binary64 value"
            ),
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
impl Error for SketchAffineError {}

impl Sketch2D {
    /// Derive local rows from interval equations over a finite box.
    /// Example: `sketch.conditional_affine_system(&parameters, &bounds, &anchor, &targets)?`.
    /// This is conditional evidence, not a sketch, target-source or drag certificate.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.conditional_affine_system(/* ... */);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.conditional_affine_system_with_anchors(/* ... */);
    /// ```
    pub fn conditional_affine_system_with_anchors(
        &self,
        parameters: &ParameterCollection<u64>,
        bounds: &[[f64; 2]],
        anchor: &[f64],
        targets: &[SketchIntervalTarget],
        projected_anchors: &[SketchPoint2D],
    ) -> Result<ConditionalSketchAffineSystem, SketchAffineError> {
        validate_anchor(bounds, anchor)?;
        let domain = self
            .interval_equations_with_targets(parameters, bounds, targets)
            .map_err(SketchAffineError::Interval)?;
        let point: Vec<_> = anchor.iter().map(|&value| [value, value]).collect();
        let at_anchor = self
            .interval_equations_with_targets(parameters, &point, targets)
            .map_err(SketchAffineError::Interval)?;
        let (mut coefficients, mut right_hand_side, relations) =
            rows::derive(&domain, &at_anchor, anchor)?;
        let anchored_cols = append_projected_anchor_rows(
            self,
            projected_anchors,
            anchor.len(),
            &mut coefficients,
            &mut right_hand_side,
        )?;
        Ok(ConditionalSketchAffineSystem {
            coefficients,
            right_hand_side,
            relations,
            bounds: bounds.to_vec(),
            anchor: anchor.to_vec(),
            targets: targets.to_vec(),
            projected_anchors: anchored_cols,
        })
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
        if !seen.insert(anchor.id) || !anchor.position.iter().all(|value| value.is_finite()) {
            return Err(SketchAffineError::Input(format!(
                "projected anchor {anchor:?}: expected a unique point with finite coordinates"
            )));
        }
        let index = sketch
            .points()
            .iter()
            .position(|point| point.id == anchor.id)
            .ok_or_else(|| {
                SketchAffineError::Input(format!(
                    "projected anchor {:?}: expected an owned point",
                    anchor.id
                ))
            })?;
        for (axis, value) in anchor.position.into_iter().enumerate() {
            let col = index * 2 + axis;
            let mut row = vec![0.0; columns];
            row[col] = 1.0;
            coefficients.push(row);
            right_hand_side.push(value);
            pinned.push((col, value));
        }
    }
    Ok(pinned)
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
