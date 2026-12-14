// SPDX-License-Identifier: GPL-2.0-only
//! Modelling and display bounds shared by Drawing projection and presentation hosts.

use oblikovati_part::{PrismMeshOptions, PrismResolution, PrismResolutionPolicy};

/// Default display mesh, in database units and radians; example: `let mesh = DISPLAY_MESH`.
pub const DISPLAY_MESH: PrismMeshOptions = PrismMeshOptions {
    chord_error: 0.002,
    angular_error: 0.1,
};

/// Apply the Go ADR-0042 model-relative bounds.
///
/// # Example
/// ```
/// use oblikovati_drawing::modelling_policy;
/// assert!(modelling_policy().validate().is_ok());
/// ```
pub fn modelling_policy() -> PrismResolutionPolicy {
    let model = crate::tolerances::MODEL_EPS;
    let sew = crate::tolerances::PROJECTION_SEW_TOL;
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: model,
            sew,
            angular: model,
            display_chordal: DISPLAY_MESH.chord_error,
            display_angular: DISPLAY_MESH.angular_error,
            maximum_tolerance: sew,
        },
        reference_size: 1.0,
        minimum_size: model,
    }
}
