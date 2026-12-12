// SPDX-License-Identifier: GPL-2.0-only
//! Named geometric, kernel, surfacing, and analytic tolerances for `oblikovati-part` (`ADR-0047`).

/// Angular bound tolerance for 3D spatial pipe-shell sweeps (`// tol:sweep-angular`).
pub(crate) const SWEEP_ANGULAR_TOL: f64 = 1.0e-3;

/// Default planarity, spatial sweep cap, and repair-stitch tolerance floor (`// tol:planarity-sew`).
pub(crate) const PLANARITY_SEW_TOL: f64 = 1.0e-4;

/// Coarse numerical/convergence tolerance in working length units (`// tol:solver-coarse`).
pub(crate) const COARSE_SOLVER_TOL: f64 = 1.0e-5;

/// Planar/spatial coincidence and vertex matching tolerance (`// tol:geometric`).
pub(crate) const GEOMETRIC_COINCIDENCE_TOL: f64 = 1.0e-6;

/// Kernel geometric confusion tolerance matching `Precision::confusion()` (`// tol:kernel-confusion`).
pub(crate) const CONFUSION_TOL: f64 = 1.0e-7;

/// Fine numerical convergence and curve-fitting tolerance (`// tol:fine-numeric`).
pub(crate) const FINE_NUMERIC_TOL: f64 = 1.0e-8;

/// Unit-direction, normal, and axis orthogonality tolerance (`// tol:direction-angular`).
pub(crate) const DIRECTION_TOL: f64 = 1.0e-9;

/// Sketch/surfacing nonlinear solver relative displacement target (`// tol:solver-relative`).
pub(crate) const SOLVER_RELATIVE_TOL: f64 = 1.0e-10;

/// Strict geometric equality tolerance (`// tol:strict-geometric`).
pub(crate) const STRICT_GEOMETRIC_TOL: f64 = 1.0e-11;

/// Degenerate length, knot equality, and zero-denominator guard (`// tol:parametric`).
pub(crate) const SINGULARITY_TOL: f64 = 1.0e-12;

/// Sub-parametric curve/surface knot derivative guard (`// tol:sub-parametric`).
pub(crate) const SUB_PARAMETRIC_TOL: f64 = 1.0e-13;

/// Ultra-fine floating-point pivot guard (`// tol:ultra-fine`).
pub(crate) const ULTRA_FINE_TOL: f64 = 1.0e-14;

/// Floating-point machine-near singularity guard (`// tol:machine-guard`).
pub(crate) const MACHINE_GUARD_TOL: f64 = 1.0e-15;

/// Sub-machine discriminant guard (`// tol:sub-machine`).
pub(crate) const SUB_MACHINE_TOL: f64 = 1.0e-16;

/// Squared direction length guard corresponding to `DIRECTION_TOL^2` (`// tol:squared-direction`).
pub(crate) const SQUARED_LENGTH_TOL: f64 = 1.0e-18;

/// Squared solver convergence guard corresponding to `SOLVER_RELATIVE_TOL^2` (`// tol:squared-solver`).
pub(crate) const SQUARED_SOLVER_TOL: f64 = 1.0e-20;

/// Squared strict geometric guard corresponding to `STRICT_GEOMETRIC_TOL^2` (`// tol:squared-strict`).
pub(crate) const SQUARED_STRICT_TOL: f64 = 1.0e-22;

/// Squared parametric guard corresponding to `SINGULARITY_TOL^2` (`// tol:squared-parametric`).
pub(crate) const SQUARED_PARAMETRIC_TOL: f64 = 1.0e-24;
