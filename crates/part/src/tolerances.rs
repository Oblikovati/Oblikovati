// SPDX-License-Identifier: GPL-2.0-only
//! Named geometric, kernel, and analytic tolerances for `oblikovati-part` (`ADR-0047`).

/// Kernel geometric confusion tolerance matching `Precision::confusion()` (`// tol:kernel-confusion`).
pub(crate) const CONFUSION_TOL: f64 = 1.0e-7;

/// Planar/spatial coincidence and vertex matching tolerance (`// tol:geometric`).
pub(crate) const GEOMETRIC_COINCIDENCE_TOL: f64 = 1.0e-6;

/// Unit-direction, normal, and axis orthogonality tolerance (`// tol:direction-angular`).
pub(crate) const DIRECTION_TOL: f64 = 1.0e-9;

/// Degenerate length and zero-denominator guard (`// tol:parametric`).
pub(crate) const SINGULARITY_TOL: f64 = 1.0e-12;

/// Default B-Rep shell/thick-solid intersection tolerance (`// tol:kernel-offset`).
pub(crate) const SHELL_OFFSET_TOL: f64 = 1.0e-4;

/// Default B-Rep display tessellation linear deflection (`// tol:tessellation`).
pub(crate) const DEFAULT_MESH_DEFLECTION: f64 = 0.02;

/// Default B-Rep display tessellation angular deflection in radians (`// tol:tessellation-angle`).
pub(crate) const DEFAULT_MESH_ANGULAR_DEFLECTION: f64 = 0.5;

/// Default maximum permitted achieved B-Rep topology tolerance (`// tol:kernel-achieved`).
pub(crate) const MAX_ACHIEVED_TOLERANCE: f64 = 1.0e-3;
