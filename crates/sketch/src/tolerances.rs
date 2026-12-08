// SPDX-License-Identifier: GPL-2.0-only
//! Named geometric, parametric, and solver tolerances for `oblikovati-sketch` (`ADR-0047`).

/// Coarse numerical/silhouette convergence tolerance in working length units (`// tol:solver`).
pub(crate) const COARSE_SOLVER_TOL: f64 = 1.0e-5;

/// Planar/spatial geometric coincidence and edit distance tolerance (`// tol:geometric`).
pub(crate) const GEOMETRIC_COINCIDENCE_TOL: f64 = 1.0e-6;

/// Kernel geometric confusion tolerance matching `Precision::confusion()` (`// tol:kernel-confusion`).
pub(crate) const CONFUSION_TOL: f64 = 1.0e-7;

/// Unit-direction, angular, and orthogonality tolerance (`// tol:direction-angular`).
pub(crate) const DIRECTION_TOL: f64 = 1.0e-9;

/// Parametric curve/domain equality and near-zero denominator guard (`// tol:parametric`).
pub(crate) const PARAMETRIC_TOL: f64 = 1.0e-12;

/// Floating-point singularity guard for division/evaluation (`// tol:numeric-singularity`).
pub(crate) const SINGULARITY_TOL: f64 = 1.0e-15;

/// Squared length guard corresponding to `DIRECTION_TOL^2` (`// tol:squared-direction`).
pub(crate) const SQUARED_LENGTH_TOL: f64 = 1.0e-18;

/// Squared parametric guard corresponding to `PARAMETRIC_TOL^2` (`// tol:squared-parametric`).
pub(crate) const SQUARED_PARAMETRIC_TOL: f64 = 1.0e-24;
