// SPDX-License-Identifier: GPL-2.0-only
//! Named geometric and angular tolerance policy constants shared across CAD contexts.

/// Canonical linear coincidence tolerance in database units (`cm`, equal to `1e-6` mm).
pub const LENGTH_TOLERANCE_CM: f64 = 1e-7;

/// Canonical angular coincidence tolerance in radians.
pub const ANGULAR_TOLERANCE_RAD: f64 = 1e-9;
