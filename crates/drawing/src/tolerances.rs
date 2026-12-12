// SPDX-License-Identifier: GPL-2.0-only
//! Named numerical tolerances for the Drawing Bounded Context (`ADR-0042`).

use oblikovati_foundation::{ANGULAR_TOLERANCE_RAD, LENGTH_TOLERANCE_CM};

/// Coincident point and segment degeneracy tolerance in sheet millimetres (`10 * LENGTH_TOLERANCE_CM`).
pub(crate) const GEOM_EPS: f64 = LENGTH_TOLERANCE_CM * 10.0; // tol:sheet-coincidence — 1e-6 mm matches canonical 1e-7 cm linear resolution

/// Direction normalization floor for 3D projection bases and 2D unit tangents.
pub(crate) const NORM_EPS: f64 = 1.0e-12; // tol:parametric — zero-denominator guard for normalizing 3D/2D direction vectors

/// Minimum finite section slab depth in centimetres (`1000 * LENGTH_TOLERANCE_CM`).
pub(crate) const MIN_SECTION_DEPTH_CM: f64 = LENGTH_TOLERANCE_CM * 1_000.0; // tol:section-slab — 1e-4 cm floor prevents zero-thickness section cuts

/// Back-face culling dot-product floor for shaded drawing triangles.
pub(crate) const SHADE_FACING_EPS: f64 = 1.0e-4; // tol:display-culling — view-ray dot-product threshold for shaded triangle culling

/// Section-plane intersection boundary epsilon (`100 * LENGTH_TOLERANCE_CM`).
pub(crate) const SLICE_BOUNDARY_EPS: f64 = LENGTH_TOLERANCE_CM * 100.0; // tol:section-boundary — 1e-5 cm slab boundary classification window

/// Annotation, dimension, and auxiliary-view validation epsilon.
pub(crate) const MODEL_EPS: f64 = ANGULAR_TOLERANCE_RAD; // tol:model-validation — 1e-9 angular/degenerate-input validation floor

/// Drawing projection sewing and maximum-tolerance floor (`1000 * LENGTH_TOLERANCE_CM`).
pub(crate) const PROJECTION_SEW_TOL: f64 = LENGTH_TOLERANCE_CM * 1_000.0; // tol:projection-sew — 1e-4 cm HLR sewing floor
