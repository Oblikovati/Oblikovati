// SPDX-License-Identifier: GPL-2.0-only
//! Modelling and display bounds shared by Drawing projection and presentation hosts.

use oblikovati_part::{PrismMeshOptions, PrismResolution, PrismResolutionPolicy};

/// Default display mesh, in database units and radians; example: `let mesh = DISPLAY_MESH`.
pub const DISPLAY_MESH: PrismMeshOptions = PrismMeshOptions {
    chord_error: 0.002,
    angular_error: 0.1,
};

/// Apply the Go ADR-0042 model-relative bounds; example: `modelling_policy().validate()?`.
pub fn modelling_policy() -> PrismResolutionPolicy {
    const WELD: f64 = 1e-9;
    const SEW: f64 = 1e-4;
    const ANGULAR: f64 = 1e-9;
    const MINIMUM_SIZE: f64 = 1e-9;
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: WELD,
            sew: SEW,
            angular: ANGULAR,
            display_chordal: DISPLAY_MESH.chord_error,
            display_angular: DISPLAY_MESH.angular_error,
            maximum_tolerance: SEW,
        },
        reference_size: 1.0,
        minimum_size: MINIMUM_SIZE,
    }
}
