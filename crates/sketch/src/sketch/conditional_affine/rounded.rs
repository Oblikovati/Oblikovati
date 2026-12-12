// SPDX-License-Identifier: GPL-2.0-only
//! Accessors on [`CertifiedRoundedSketchOptimum`] for exact affine drag certificates.

use super::{CertifiedRoundedSketchOptimum, ConditionalSketchAffineOptimum};
use crate::sketch::Sketch2D;

impl CertifiedRoundedSketchOptimum {
    /// Read the verified candidate sketch.
    ///
    /// # Example
    /// ```no_run
    /// // let sketch = rounded.candidate();
    /// ```
    pub fn candidate(&self) -> &Sketch2D {
        &self.candidate
    }

    /// Take the verified candidate sketch.
    ///
    /// # Example
    /// ```no_run
    /// // let sketch = rounded.into_candidate();
    /// ```
    pub fn into_candidate(self) -> Sketch2D {
        self.candidate
    }

    /// Read the underlying exact affine certificate.
    ///
    /// # Example
    /// ```no_run
    /// // let cert = rounded.certificate();
    /// ```
    pub fn certificate(&self) -> &ConditionalSketchAffineOptimum {
        &self.certificate
    }

    /// Return the guaranteed upper bound on `max |rounded - exact|` coordinate error.
    ///
    /// # Example
    /// ```no_run
    /// // let err = rounded.coordinate_error_upper();
    /// ```
    pub fn coordinate_error_upper(&self) -> f64 {
        self.coordinate_error_upper
    }

    /// Return the guaranteed upper bound on max exact affine equation residual at rounded coordinates.
    ///
    /// # Example
    /// ```no_run
    /// // let res = rounded.residual_upper();
    /// ```
    pub fn residual_upper(&self) -> f64 {
        self.residual_upper
    }

    /// Return the outward-rounded interval upper bound on max sketch equation residual at rounded coordinates.
    ///
    /// # Example
    /// ```no_run
    /// // let res = rounded.sketch_residual_upper();
    /// ```
    pub fn sketch_residual_upper(&self) -> f64 {
        self.sketch_residual_upper
    }

    /// Return the sketch tolerance used to certify the rounded coordinates.
    ///
    /// # Example
    /// ```no_run
    /// // let tol = rounded.tolerance();
    /// ```
    pub fn tolerance(&self) -> f64 {
        self.tolerance
    }
}
