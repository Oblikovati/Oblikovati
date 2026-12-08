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
