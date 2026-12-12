// SPDX-License-Identifier: GPL-2.0-only
//! Named numerical tolerances for the Drawing Bounded Context.

/// Coincident point and segment degeneracy tolerance in sheet millimetres.
pub(crate) const GEOM_EPS: f64 = 1.0e-6;

/// Direction normalization floor for 3D projection bases and 2D unit tangents.
pub(crate) const NORM_EPS: f64 = 1.0e-12;

/// Minimum finite section slab depth in centimetres.
pub(crate) const MIN_SECTION_DEPTH_CM: f64 = 1.0e-4;

/// Back-face culling dot-product floor for shaded drawing triangles.
pub(crate) const SHADE_FACING_EPS: f64 = 1.0e-4;

/// Section-plane intersection boundary epsilon.
pub(crate) const SLICE_BOUNDARY_EPS: f64 = 1.0e-5;

/// Annotation, dimension, and auxiliary-view validation epsilon.
pub(crate) const MODEL_EPS: f64 = 1.0e-9;

/// Drawing projection sewing and maximum-tolerance floor.
pub(crate) const PROJECTION_SEW_TOL: f64 = 1.0e-4;
