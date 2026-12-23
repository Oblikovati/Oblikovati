// SPDX-License-Identifier: GPL-2.0-only
//! Named numerical tolerances for the Assembly Bounded Context.

/// Minimum positive determinant / scale tolerance for rigid 4x4 occurrence transforms.
pub(crate) const TRANSFORM_DET_TOL: f64 = 1.0e-9;

/// Maximum recursion depth permitted for nested sub-assembly occurrence trees.
pub(crate) const MAX_ASSEMBLY_DEPTH: usize = 128;

/// Limit and gap comparison tolerance for assembly constraints and joints.
pub(crate) const LIMIT_TOL: f64 = 1.0e-6;

/// Near-zero cleanup and direction normalization tolerance.
pub(crate) const ZERO_NORM_TOL: f64 = 1.0e-9;

/// Largest distance in cm that a satisfied relationship can miss, for a model of unit size.
pub(crate) const POSITION_LENGTH_TOL: f64 = 1.0e-8; // tol:position-length — above the solver target of 1e-10

/// Largest direction or angle error (radians) of a satisfied relationship.
pub(crate) const POSITION_ANGLE_TOL: f64 = 1.0e-8; // tol:position-angle — above the solver target of 1e-10

/// Relative pivot below which a freedom of the solved assembly is a freedom, not noise.
pub(crate) const FREEDOM_RANK_TOL: f64 = 1.0e-6; // tol:position-rank — between solved residuals and real rows
