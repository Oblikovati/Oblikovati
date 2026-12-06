// SPDX-License-Identifier: GPL-2.0-only
//! Named geometric, kernel, surfacing, and analytic tolerances for `oblikovati-part` (`ADR-0047`).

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

/// Ultra-fine floating-point pivot guard (`// tol:ultra-fine`).
pub(crate) const ULTRA_FINE_TOL: f64 = 1.0e-14;

/// Floating-point machine-near singularity guard (`// tol:machine-guard`).
pub(crate) const MACHINE_GUARD_TOL: f64 = 1.0e-15;

/// Squared direction length guard corresponding to `DIRECTION_TOL^2` (`// tol:squared-direction`).
pub(crate) const SQUARED_LENGTH_TOL: f64 = 1.0e-18;

/// Squared parametric guard corresponding to `SINGULARITY_TOL^2` (`// tol:squared-parametric`).
pub(crate) const SQUARED_PARAMETRIC_TOL: f64 = 1.0e-24;

/// Near-zero squared determinant/norm guard (`// tol:squared-machine`).
pub(crate) const SQUARED_MACHINE_TOL: f64 = 1.0e-30;

/// Default B-Rep shell/thick-solid intersection tolerance (`// tol:kernel-offset`).
pub(crate) const SHELL_OFFSET_TOL: f64 = 1.0e-4;

/// Default B-Rep display tessellation linear deflection (`// tol:tessellation`).
pub(crate) const DEFAULT_MESH_DEFLECTION: f64 = 0.02;

/// Default B-Rep display tessellation angular deflection in radians (`// tol:tessellation-angle`).
pub(crate) const DEFAULT_MESH_ANGULAR_DEFLECTION: f64 = 0.5;

/// Default maximum permitted achieved B-Rep topology tolerance (`// tol:kernel-achieved`).
pub(crate) const MAX_ACHIEVED_TOLERANCE: f64 = 1.0e-3;
