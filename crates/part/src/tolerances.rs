// SPDX-License-Identifier: GPL-2.0-only
//! Named geometric, kernel, surfacing, and analytic tolerances for `oblikovati-part` (`ADR-0042`, `ADR-0047`).

use oblikovati_foundation::{ANGULAR_TOLERANCE_RAD, LENGTH_TOLERANCE_CM};

/// Angular bound tolerance for 3D spatial pipe-shell sweeps.
pub(crate) const SWEEP_ANGULAR_TOL: f64 = 1.0e-3; // tol:sweep-angular — 3D spatial pipe-shell frame twist bound (rad)

/// Relative quadrature error bound for adaptive Gauss-Legendre volume integration on high-span BSpline faces (#4366).
pub(crate) const ANALYTIC_VOLUME_EPS: f64 = 1.0e-5; // tol:quadrature — adaptive Gauss-Legendre relative volume error bound

/// Spatial ray-hit and geometric face-selection distance tolerance in centimeters.
pub(crate) const PICK_HIT_TOL_CM: f64 = 1.0e-3; // tol:pick-hit — 1e-3 cm spatial ray-hit/face selection distance bound

/// Spatial 3D curve-loop closure and seam tie-break tolerance in centimeters.
pub(crate) const SPATIAL_CLOSURE_TOL_CM: f64 = 1.0e-3; // tol:spatial-closure — 1e-3 cm 3D curve-loop closure tolerance

/// Minimum positive rational NURBS control-point weight floor (dimensionless).
pub(crate) const MIN_NURBS_WEIGHT_TOL: f64 = 1.0e-12; // tol:nurbs-weight — minimum positive rational NURBS weight

/// Parameter-space knot coincidence and p-curve UV domain boundary tolerance.
pub(crate) const CURVE_PARAM_KNOT_TOL: f64 = SINGULARITY_TOL; // tol:curve-knot — parameter-space knot and UV boundary tolerance

/// Ray-cast probe stand-off distance above a face centroid for draft selection in centimeters.
pub(crate) const DRAFT_RAY_OFFSET_CM: f64 = 5.0 * PICK_HIT_TOL_CM; // tol:draft-ray-offset — 5e-3 cm face-centroid ray-cast stand-off

/// Geometric face-centroid matching tolerance for `Draft.facesGeom` resolution in centimeters.
pub(crate) const DRAFT_CENTER_MATCH_TOL_CM: f64 = 10.0 * PICK_HIT_TOL_CM; // tol:draft-center-match — 1e-2 cm face-centroid geometric match bound

/// Minimum unit-normal cosine alignment for `Draft.facesGeom` face matching (~8.1 deg).
pub(crate) const DRAFT_NORMAL_ALIGN_DOT_MIN: f64 = 0.99; // tol:draft-normal-align — minimum unit-normal dot product for face matching

/// Minimum cosine between the outward normals of two faces that continue each other (~5.7 deg).
/// A blend that follows a spline by approximation is not exactly tangent.
pub(crate) const FACE_TANGENT_DOT_MIN: f64 = 0.995; // tol:face-tangent — minimum unit-normal dot product across a common edge

/// Upper spatial chordal fit cap for wrapped cylindrical normal extrusion in centimeters.
pub(crate) const WRAPPED_SPATIAL_ERROR_CAP_CM: f64 = 1.0e-3; // tol:wrapped-spatial-cap — 1e-3 cm wrapped extrusion spatial fit ceiling

/// Dimensionless relative volume agreement cap for wrapped cylindrical normal extrusion.
pub(crate) const WRAPPED_VOLUME_RATIO_TOL: f64 = 1.0e-3; // tol:volume-ratio — 1e-3 dimensionless relative volume agreement cap

/// Dimensionless float-to-integer closeness tolerance for discrete wire scalar parameters.
pub(crate) const INTEGER_ROUND_TOL: f64 = 1.0e-9; // tol:integer-round — dimensionless float-to-integer roundness tolerance

/// Validate that `value` is finite, integral within `INTEGER_ROUND_TOL`, and inside `min..=max`.
pub(crate) fn checked_bounded_int(value: f64, min: i64, max: i64) -> Result<i64, String> {
    if !value.is_finite() {
        return Err(format!("finite integer in {min}..={max}, got {value}"));
    }
    let rounded = value.round();
    if (value - rounded).abs() > INTEGER_ROUND_TOL {
        return Err(format!("integer in {min}..={max}, got {value}"));
    }
    let int_val = rounded as i64;
    if !(min..=max).contains(&int_val) {
        return Err(format!("integer in {min}..={max}, got {int_val}"));
    }
    Ok(int_val)
}

/// Default planarity, spatial sweep cap, and repair-stitch tolerance floor (`1000 * LENGTH_TOLERANCE_CM`).
pub(crate) const PLANARITY_SEW_TOL: f64 = LENGTH_TOLERANCE_CM * 1_000.0; // tol:planarity-sew — 1e-4 cm independent-source sew/planarity floor

/// Largest distance of a fillet from its contact line in centimeters. Trim and Stitch join the edge
/// of the fillet to the surface there, thus it must be below the sew distance (#4405).
pub(crate) const CONTACT_FIT_TOL_CM: f64 = 0.5 * PLANARITY_SEW_TOL; // tol:contact-fit — 5e-5 cm between a fillet edge and its contact line

/// Default model-relative angular tolerance for Part evaluation policies (`1e-4 rad`, matching wrapped-cylinder and assembly policies).
pub(crate) const PART_POLICY_ANGULAR_TOL: f64 = 1.0e-4; // tol:part-policy-angular — 1e-4 rad default Part evaluation angular bound

/// Default display tessellation chordal approximation tolerance for Part evaluation policies (`1e-2 cm` = 0.1 mm).
pub(crate) const DEFAULT_DISPLAY_CHORDAL_TOL_CM: f64 = 1.0e-2; // tol:display-chordal — 1e-2 cm default display tessellation chordal bound

/// Chord height of the paths that a 3D sketch takes from surfaces and edges (`1e-3 cm` = 0.01 mm).
pub(crate) const SURFACE_CURVE_CHORD_CM: f64 = 1.0e-3; // tol:surface-curve-chord — 1e-3 cm chord height of a 3D sketch curve on a surface

/// Default achieved modeling tolerance ceiling for Part evaluation policies (`1e-2 cm` = 0.1 mm).
pub(crate) const DEFAULT_MAX_TOL_CM: f64 = 1.0e-2; // tol:max-achieved — 1e-2 cm ceiling on achieved kernel modeling tolerance

/// Default minimum reference body size for model-relative Part evaluation policies (`1e-2 cm` = 0.1 mm).
pub(crate) const PART_POLICY_MIN_MODEL_SIZE_CM: f64 = 1.0e-2; // tol:model-size-floor — 1e-2 cm floor on model-relative policy reference size

/// Coarse numerical/convergence tolerance in working length units (`100 * LENGTH_TOLERANCE_CM`).
pub(crate) const COARSE_SOLVER_TOL: f64 = LENGTH_TOLERANCE_CM * 100.0; // tol:solver-coarse — 1e-5 cm coarse iterative solver bound

/// Planar/spatial coincidence and vertex matching tolerance (`10 * LENGTH_TOLERANCE_CM`).
pub(crate) const GEOMETRIC_COINCIDENCE_TOL: f64 = LENGTH_TOLERANCE_CM * 10.0; // tol:geometric — 1e-6 cm spatial coincidence window

/// Chord error of the points that a spline interpolates on an outline without a closed form. A
/// cubic through these points deviates less than 1e-5 cm at a curvature radius of 2 cm.
pub(crate) const OUTLINE_CHORD_CM: f64 = 1.0e-2; // tol:outline-chord — 1e-2 cm spacing of interpolation points

/// Kernel geometric confusion tolerance matching `Precision::confusion()`.
pub(crate) const CONFUSION_TOL: f64 = LENGTH_TOLERANCE_CM; // tol:kernel-confusion — 1e-7 cm canonical linear confusion

/// Fine numerical convergence and curve-fitting tolerance (`0.1 * LENGTH_TOLERANCE_CM`).
pub(crate) const FINE_NUMERIC_TOL: f64 = 1.0e-8; // tol:fine-numeric — curve-fitting and residual refinement bound

/// Unit-direction, normal, and axis orthogonality tolerance.
pub(crate) const DIRECTION_TOL: f64 = ANGULAR_TOLERANCE_RAD; // tol:direction-angular — 1e-9 rad canonical angular orthogonality

/// Sketch/surfacing nonlinear solver relative displacement target.
pub(crate) const SOLVER_RELATIVE_TOL: f64 = 1.0e-10; // tol:solver-relative — nonlinear Newton relative step convergence

/// Dimensionless relative residual convergence tolerance for iterative linear solvers.
pub(crate) const SOLVER_RELATIVE_RESIDUAL_TOL: f64 = 1.0e-10; // tol:solver-relative-residual — dimensionless linear-solver relative residual bound

/// Dimensionless breakdown guard for iterative Krylov solver inner products and step scalars.
pub(crate) const SOLVER_PIVOT_BREAKDOWN_TOL: f64 = 1.0e-24; // tol:solver-breakdown — dimensionless Krylov breakdown floor

/// Strict geometric equality tolerance.
pub(crate) const STRICT_GEOMETRIC_TOL: f64 = 1.0e-11; // tol:strict-geometric — tight analytic coordinate agreement

/// Degenerate length, knot equality, and zero-denominator guard.
pub(crate) const SINGULARITY_TOL: f64 = 1.0e-12; // tol:parametric — knot/denominator singularity guard

/// Sub-parametric curve/surface knot derivative guard.
pub(crate) const SUB_PARAMETRIC_TOL: f64 = 1.0e-13; // tol:sub-parametric — spline derivative interval guard

/// Ultra-fine floating-point pivot guard.
pub(crate) const ULTRA_FINE_TOL: f64 = 1.0e-14; // tol:ultra-fine — linear-system pivot guard

/// Floating-point machine-near singularity guard.
pub(crate) const MACHINE_GUARD_TOL: f64 = 1.0e-15; // tol:machine-guard — near-ULP floating-point stability guard

/// Sub-machine discriminant guard.
pub(crate) const SUB_MACHINE_TOL: f64 = 1.0e-16; // tol:sub-machine — analytic quadratic discriminant floor

/// Squared direction length guard corresponding to `DIRECTION_TOL^2`.
pub(crate) const SQUARED_LENGTH_TOL: f64 = DIRECTION_TOL * DIRECTION_TOL; // tol:squared-direction — 1e-18 squared norm floor

/// Squared solver convergence guard corresponding to `SOLVER_RELATIVE_TOL^2`.
pub(crate) const SQUARED_SOLVER_TOL: f64 = SOLVER_RELATIVE_TOL * SOLVER_RELATIVE_TOL; // tol:squared-solver — 1e-20 squared step floor

/// Squared parametric guard corresponding to `SINGULARITY_TOL^2`.
pub(crate) const SQUARED_PARAMETRIC_TOL: f64 = SINGULARITY_TOL * SINGULARITY_TOL; // tol:squared-parametric — 1e-24 squared denominator floor

/// Smallest common volume that is an interference and not a contact.
pub(crate) const MIN_OVERLAP_VOLUME_CM3: f64 = 1.0e-12; // tol:volume — cube of the 1e-4 cm sew length

/// Largest error of the axes of a placement that is a rotation, with or without a mirror image.
pub(crate) const PLACEMENT_AXES_TOL: f64 = 1.0e-9; // tol:placement-axes — noise of matrix products
