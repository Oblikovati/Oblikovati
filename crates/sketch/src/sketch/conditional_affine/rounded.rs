// SPDX-License-Identifier: GPL-2.0-only
//! Accessors on [`CertifiedRoundedSketchOptimum`] for exact affine drag certificates.

use super::{CertifiedRoundedSketchOptimum, ConditionalSketchAffineOptimum, SketchAffineError};
use crate::{
    parameter::ParameterCollection,
    sketch::{Sketch2D, SketchIntervalEquation},
};
use oblikovati_solve::affine_preference::AffinePreferenceError;

impl ConditionalSketchAffineOptimum {
    /// Verify stored binary64 rounded coordinates and sketch equation residuals against `tolerance`.
    /// Example: `optimum.verify_rounded(&sketch, &parameters, 1e-10)?`.
    pub fn verify_rounded(
        &self,
        sketch: &Sketch2D,
        parameters: &ParameterCollection<u64>,
        tolerance: f64,
    ) -> Result<CertifiedRoundedSketchOptimum, SketchAffineError> {
        let coord_err = self.certificate.coordinate_error_upper();
        let res_err = self.certificate.residual_upper();
        let rounded = self.verify_rounded_coordinates(coord_err, res_err, tolerance)?;
        let sketch_res =
            self.verify_rounded_sketch_residuals(sketch, parameters, &rounded, tolerance)?;
        let candidate = sketch
            .candidate_values(&rounded)
            .map_err(|e| SketchAffineError::Input(e.to_string()))?;
        Ok(CertifiedRoundedSketchOptimum::new(
            candidate,
            self.clone(),
            coord_err,
            res_err,
            sketch_res,
            tolerance,
        ))
    }

    fn verify_rounded_coordinates(
        &self,
        coordinate_error_upper: f64,
        residual_upper: f64,
        tolerance: f64,
    ) -> Result<Vec<f64>, SketchAffineError> {
        let rounded = self
            .certificate
            .verify_rounded_tolerance(tolerance)
            .map_err(|err| {
                map_rounded_error(err, coordinate_error_upper, residual_upper, tolerance)
            })?;
        verify_rounded_in_domain(&self.system.bounds, &rounded)?;
        verify_projected_anchors(&self.system.projected_anchors, &rounded, tolerance)?;
        Ok(rounded)
    }

    fn verify_rounded_sketch_residuals(
        &self,
        sketch: &Sketch2D,
        parameters: &ParameterCollection<u64>,
        rounded: &[f64],
        tolerance: f64,
    ) -> Result<f64, SketchAffineError> {
        let point_box: Vec<_> = rounded.iter().map(|&v| [v, v]).collect();
        let rows = sketch
            .interval_equations_with_targets(parameters, &point_box, &self.system.targets)
            .map_err(SketchAffineError::Interval)?;
        let upper = max_rounded_residual(&rows)?;
        self.check_sketch_residual_tolerance(upper, tolerance)?;
        Ok(upper)
    }

    fn check_sketch_residual_tolerance(
        &self,
        sketch_residual_upper: f64,
        tolerance: f64,
    ) -> Result<(), SketchAffineError> {
        if sketch_residual_upper > tolerance {
            return Err(SketchAffineError::ToleranceExceeded {
                coordinate_error_upper: self.certificate.coordinate_error_upper(),
                residual_upper: self.certificate.residual_upper().max(sketch_residual_upper),
                tolerance,
            });
        }
        Ok(())
    }
}

fn map_rounded_error(
    error: AffinePreferenceError,
    coordinate_error_upper: f64,
    residual_upper: f64,
    tolerance: f64,
) -> SketchAffineError {
    match error {
        AffinePreferenceError::Verification(_) => SketchAffineError::ToleranceExceeded {
            coordinate_error_upper,
            residual_upper,
            tolerance,
        },
        other => SketchAffineError::Solve(other),
    }
}

fn max_rounded_residual(rows: &[SketchIntervalEquation]) -> Result<f64, SketchAffineError> {
    let mut upper = 0.0_f64;
    for row in rows {
        let bound = row.value[0].abs().max(row.value[1].abs());
        if !bound.is_finite() {
            return Err(SketchAffineError::Arithmetic(format!(
                "rounded sketch residual {:?}/{}: expected finite interval",
                row.relation, row.equation
            )));
        }
        upper = upper.max(bound);
    }
    Ok(upper)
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

impl CertifiedRoundedSketchOptimum {
    fn new(
        candidate: Sketch2D,
        certificate: ConditionalSketchAffineOptimum,
        coordinate_error_upper: f64,
        residual_upper: f64,
        sketch_residual_upper: f64,
        tolerance: f64,
    ) -> Self {
        Self {
            candidate,
            certificate,
            coordinate_error_upper,
            residual_upper,
            sketch_residual_upper,
            tolerance,
        }
    }
    /// Read the verified candidate sketch.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.candidate(); }
    /// ```
    pub fn candidate(&self) -> &Sketch2D {
        &self.candidate
    }

    /// Take the verified candidate sketch.
    ///
    /// # Example
    /// ```ignore
    /// fn take(opt: oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.into_candidate(); }
    /// ```
    pub fn into_candidate(self) -> Sketch2D {
        self.candidate
    }

    /// Read the underlying exact affine certificate.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.certificate(); }
    /// ```
    pub fn certificate(&self) -> &ConditionalSketchAffineOptimum {
        &self.certificate
    }

    /// Return the guaranteed upper bound on `max |rounded - exact|` coordinate error.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.coordinate_error_upper(); }
    /// ```
    pub fn coordinate_error_upper(&self) -> f64 {
        self.coordinate_error_upper
    }

    /// Return the guaranteed upper bound on max exact affine equation residual at rounded coordinates.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.residual_upper(); }
    /// ```
    pub fn residual_upper(&self) -> f64 {
        self.residual_upper
    }

    /// Return the outward-rounded interval upper bound on max sketch equation residual at rounded coordinates.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.sketch_residual_upper(); }
    /// ```
    pub fn sketch_residual_upper(&self) -> f64 {
        self.sketch_residual_upper
    }

    /// Return the sketch tolerance used to certify the rounded coordinates.
    ///
    /// # Example
    /// ```ignore
    /// fn inspect(opt: &oblikovati_sketch::sketch::CertifiedRoundedSketchOptimum) { let _ = opt.tolerance(); }
    /// ```
    pub fn tolerance(&self) -> f64 {
        self.tolerance
    }
}
